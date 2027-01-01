//! The Flight Book as it is kept between flights: the player's switches, what
//! they have done, and the flight to carry on with. Two generations lie side
//! by side. A save goes through a temporary file and then over the older of
//! the two, so the last good save always remains.
use crate::sim::{Rules, State};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    io,
    ops::Not,
    path::{Path, PathBuf},
};

/// The format of a save that this game reads and writes.
const FORMAT: u32 = 1;
/// The roles of the five bosses, as bits of the birds met.
const BOSSES: u16 = 0b1_1111_0000;

/// A switch on the settings page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound,
    Hints,
    Motion,
    Bold,
    Buzz,
}

/// The player's switches. A save that leaves one out has it as a new book does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Music and effects.
    pub sound: bool,
    /// Flying tips on the first trip.
    pub hints: bool,
    /// Camera and bird motion.
    pub motion: bool,
    /// Larger, bolder captions.
    pub bold: bool,
    /// Vibration, where there is any.
    pub buzz: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            hints: true,
            motion: true,
            bold: false,
            buzz: true,
        }
    }
}
impl Settings {
    fn switch(&mut self, setting: Setting) -> &mut bool {
        match setting {
            Setting::Sound => &mut self.sound,
            Setting::Hints => &mut self.hints,
            Setting::Motion => &mut self.motion,
            Setting::Bold => &mut self.bold,
            Setting::Buzz => &mut self.buzz,
        }
    }
    pub fn is_on(mut self, setting: Setting) -> bool {
        *self.switch(setting)
    }
    pub fn toggle(&mut self, setting: Setting) {
        let switch = self.switch(setting);
        *switch = !*switch;
    }
}

/// What the player has done, over every flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feats {
    /// The birds met, a bit to each role.
    birds: u16,
    /// The best score of a climb.
    pub score: i64,
    /// The longest chain of moves.
    pub chain: i64,
    /// The furthest room reached, counted from one.
    pub level: usize,
    /// The best time for each leg of Rival Rush and then for all five, in
    /// ticks. A time not yet set is 0.
    pub records: [i64; 6],
    /// A Spark taken, an egg caught in the air, and the climb won. A save
    /// names each only once it is so.
    #[serde(skip_serializing_if = "Not::not")]
    pub spark: bool,
    #[serde(skip_serializing_if = "Not::not")]
    pub egg: bool,
    #[serde(skip_serializing_if = "Not::not")]
    pub won: bool,
}
impl Default for Feats {
    fn default() -> Self {
        Self {
            // Pidgin and the Messenger are known from the start.
            birds: 1 | 1 << 9,
            score: 0,
            chain: 0,
            level: 1,
            records: [0; 6],
            spark: false,
            egg: false,
            won: false,
        }
    }
}
impl Feats {
    pub fn knows(&self, role: usize) -> bool {
        self.birds & 1 << role != 0
    }
    pub fn meet(&mut self, role: usize) {
        self.birds |= 1 << role
    }
    /// How many of the ten birds are met.
    pub fn flock(&self) -> u32 {
        self.birds.count_ones()
    }
    /// How many of the five bosses are beaten.
    pub fn bosses(&self) -> u32 {
        (self.birds & BOSSES).count_ones()
    }
    /// Keep a time, if it is the best yet.
    pub fn record(&mut self, at: usize, ticks: i64) {
        let best = &mut self.records[at];
        if *best == 0 || *best > ticks {
            *best = ticks
        }
    }
}

/// What a save holds, as its file words it: the switches and the feats side
/// by side, and the flight as the campaign.
#[derive(Serialize, Deserialize)]
struct Page {
    #[serde(flatten)]
    settings: Settings,
    #[serde(flatten)]
    feats: Feats,
    #[serde(default)]
    campaign: Option<State>,
}

/// One generation as its file holds it, in a save's own order.
#[derive(Serialize, Deserialize)]
struct Record {
    crc: u32,
    data: Value,
    format: u32,
    generation: u64,
}

pub struct Book {
    pub settings: Settings,
    pub feats: Feats,
    /// The flight to carry on with, if one is kept.
    pub flight: Option<State>,
    path: PathBuf,
    generation: u64,
    pub failed: bool,
}

/// Where one generation of the save is kept: a file beside its sibling, or
/// in a browser the page's own storage.
#[cfg(not(target_arch = "wasm32"))]
mod shelf {
    use super::*;
    use std::{fs, io::Write};
    pub fn kept(folder: &Path, generation: u64) -> Option<Vec<u8>> {
        fs::read(folder.join(format!("flight{generation}.json"))).ok()
    }
    pub fn keep(folder: &Path, generation: u64, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        let tmp = folder.join("flight.tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(tmp, folder.join(format!("flight{generation}.json")))
    }
}
#[cfg(target_arch = "wasm32")]
mod shelf {
    use super::*;
    pub fn kept(_: &Path, generation: u64) -> Option<Vec<u8>> {
        crate::platform::kept(generation as u32)
    }
    pub fn keep(_: &Path, generation: u64, bytes: &[u8]) -> io::Result<()> {
        if crate::platform::keep(generation as u32, bytes) {
            Ok(())
        } else {
            Err(io::Error::other("the page keeps no saves"))
        }
    }
}

/// The checksum of a save's contents: of the words this game would put them
/// in, whatever order a file has them in.
fn checksum(data: &Value) -> serde_json::Result<u32> {
    Ok(crc32fast::hash(&serde_json::to_vec(data)?))
}

/// One generation, if it is whole and the flight in it is one these rules
/// can fly on.
fn read(folder: &Path, generation: u64, rules: &Rules) -> Option<(u64, Page)> {
    let record: Record = serde_json::from_slice(&shelf::kept(folder, generation)?).ok()?;
    if record.format != FORMAT || record.crc != checksum(&record.data).ok()? {
        return None;
    }
    let page: Page = serde_json::from_value(record.data).ok()?;
    let flies = page.campaign.iter().all(|flight| rules.accepts(flight));
    flies.then_some((record.generation, page))
}

impl Book {
    pub fn load(path: PathBuf, rules: &Rules) -> Self {
        let newest = [0, 1]
            .into_iter()
            .filter_map(|i| read(&path, i, rules))
            .max_by_key(|(generation, _)| *generation);
        let (generation, page) = newest.unwrap_or_else(|| {
            let (settings, feats) = Default::default();
            let new = Page {
                settings,
                feats,
                campaign: None,
            };
            (0, new)
        });
        Self {
            settings: page.settings,
            feats: page.feats,
            flight: page.campaign,
            path,
            generation,
            failed: false,
        }
    }
    fn write(&mut self) -> io::Result<()> {
        let generation = self.generation + 1;
        let data = serde_json::to_value(Page {
            settings: self.settings,
            feats: self.feats,
            campaign: self.flight.clone(),
        })?;
        let record = Record {
            crc: checksum(&data)?,
            data,
            format: FORMAT,
            generation,
        };
        shelf::keep(&self.path, generation % 2, &serde_json::to_vec(&record)?)?;
        self.generation = generation;
        Ok(())
    }
    pub fn commit(&mut self) {
        self.failed = self.write().is_err();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder of its own for one test's saves.
    fn folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("pidgins-{}-{name}", std::process::id()))
    }

    #[test]
    fn previous_generation_survives_interruption() {
        let path = folder("save-test");
        let rules = Rules::authored();
        let mut book = Book::load(path.clone(), &rules);
        book.feats.record(1, 900);
        book.commit();
        book.feats.record(1, 810);
        book.commit();
        assert_eq!(Book::load(path.clone(), &rules).feats.records[1], 810);
        fs::write(path.join("flight0.json"), b"{").unwrap();
        assert_eq!(Book::load(path.clone(), &rules).feats.records[1], 900);
        fs::remove_dir_all(path).unwrap()
    }

    /// A kept flight comes back as it was, and a save that puts the pilot
    /// somewhere the game has not is passed over for the one before.
    #[test]
    fn a_kept_flight_comes_back_and_a_lost_one_is_passed_over() {
        let path = folder("kept-test");
        let rules = Rules::authored();
        let mut book = Book::load(path.clone(), &rules);
        assert!(book.flight.is_none());
        let mut flight = rules.begin();
        flight.sim.score = 1250;
        book.flight = Some(flight.clone());
        book.commit();
        let written: Value =
            serde_json::from_slice(&fs::read(path.join("flight1.json")).unwrap()).unwrap();
        assert_eq!(written["data"]["campaign"], serde_json::json!(flight));
        assert_eq!(
            Book::load(path.clone(), &rules).flight,
            Some(flight.clone())
        );
        // Level 30 is past the end of the climb.
        flight.circuit.level_cursor = 30;
        flight.circuit.wave_cursor = 30;
        book.flight = Some(flight);
        book.commit();
        let kept = Book::load(path.clone(), &rules)
            .flight
            .expect("the save before");
        assert_eq!((kept.level(), kept.sim.score), (1, 1250));
        fs::remove_dir_all(path).unwrap()
    }

    /// A new book's first save is worded as 6.0 worded it.
    #[test]
    fn a_new_book_is_written_as_it_always_was() {
        let path = folder("new-test");
        let mut book = Book::load(path.clone(), &Rules::authored());
        book.commit();
        let data = concat!(
            r#"{"birds":513,"bold":false,"buzz":true,"campaign":null,"chain":0,"hints":true,"#,
            r#""level":1,"motion":true,"records":[0,0,0,0,0,0],"score":0,"sound":true}"#
        );
        let crc = crc32fast::hash(data.as_bytes());
        assert_eq!(
            fs::read_to_string(path.join("flight1.json")).unwrap(),
            format!(r#"{{"crc":{crc},"data":{data},"format":1,"generation":1}}"#)
        );
        fs::remove_dir_all(path).unwrap()
    }

    /// A save that 6.0 wrote, at the end of a whole climb with a new one
    /// begun, is read whole and written back byte for byte.
    #[test]
    fn a_save_from_6_0_is_read_and_written_as_it_was() {
        let kept = include_str!("../tests/flight-6.0.json");
        let path = folder("old-test");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("flight0.json"), kept).unwrap();
        let mut book = Book::load(path.clone(), &Rules::authored());
        let feats = book.feats;
        assert_eq!((feats.score, feats.chain, feats.level), (189500, 18, 15));
        assert_eq!(
            (feats.flock(), feats.bosses(), feats.records[0]),
            (10, 5, 840)
        );
        assert!(feats.spark && feats.egg && feats.won && book.settings == Settings::default());
        assert_eq!(book.flight.as_ref().map(State::level), Some(1));
        book.commit();
        assert_eq!(
            fs::read_to_string(path.join("flight1.json")).unwrap(),
            kept.replace(r#""generation":74"#, r#""generation":75"#)
        );
        fs::remove_dir_all(path).unwrap()
    }

    /// Two saves that 6.1 wrote in the middle of a room, when the rivals and
    /// their habits still went by other names: all three kinds, all four
    /// habits, eggs, riders and hatchlings. Each is read as the very flight
    /// that the recording reaches at that tick.
    #[test]
    fn saves_from_6_1_with_rivals_in_the_room_are_read_as_those_flights() {
        use crate::{replay::input, sim::proof::CAMPAIGN};
        let mut rules = Rules::authored();
        let kept = [
            (17585, include_str!("../tests/flight-6.1-tick-17585.json")),
            (18939, include_str!("../tests/flight-6.1-tick-18939.json")),
        ];
        let mut flown = rules.begin();
        let mut tape = CAMPAIGN.iter();
        for (tick, save) in kept {
            let path = folder(&format!("kept-at-{tick}"));
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("flight0.json"), save).unwrap();
            let read = Book::load(path.clone(), &rules).flight.expect("a flight");
            while flown.sim.tick < tick {
                rules.tick(
                    &mut flown,
                    &input(*tape.next().expect("a longer recording")),
                );
            }
            assert!(
                read == flown,
                "the save at tick {tick} reads as another flight"
            );
            assert_eq!(read.actors.len(), 5);
            fs::remove_dir_all(path).unwrap()
        }
    }

    /// A save that leaves out what a later game added has it as a new book
    /// does, and keeps the rest.
    #[test]
    fn a_save_that_leaves_something_out_has_it_as_a_new_book_does() {
        let data = serde_json::json!({"sound": false, "score": 70, "records": [0, 0, 9, 0, 0, 0]});
        let record = Record {
            crc: checksum(&data).unwrap(),
            data,
            format: FORMAT,
            generation: 4,
        };
        let path = folder("spare-test");
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("flight0.json"),
            serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
        let book = Book::load(path.clone(), &Rules::authored());
        let expected = Settings {
            sound: false,
            ..Settings::default()
        };
        assert_eq!(book.settings, expected);
        assert_eq!((book.feats.score, book.feats.records[2]), (70, 9));
        assert!(book.feats.knows(0) && book.feats.level == 1 && book.flight.is_none());
        fs::remove_dir_all(path).unwrap()
    }
}
