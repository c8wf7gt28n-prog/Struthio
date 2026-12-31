//! Two independent generations of local progress. Write through a temporary
//! file before replacing the older generation, keeping the last good save.
use super::*;
use crate::sim::{Rules, State};
use std::{
    io,
    path::{Path, PathBuf},
};
pub struct Book {
    pub data: V,
    /// The flight to carry on with, if one is kept. A save holds it with
    /// the rest, as its campaign.
    pub flight: Option<State>,
    path: PathBuf,
    generation: u64,
    pub failed: bool,
}
fn empty() -> V {
    json!({"buzz":true,"sound":true,"hints":true,"motion":true,"bold":false,"birds":513,"score":0,
    "chain":0,"level":1,"records":[0,0,0,0,0,0]})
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
/// One generation, if it is whole and the flight in it is one these rules
/// can fly on.
fn read(folder: &Path, generation: u64, rules: &Rules) -> Option<(u64, V, Option<State>)> {
    let bytes = shelf::kept(folder, generation)?;
    let mut record: V = serde_json::from_slice(&bytes).ok()?;
    let mut data = record["data"].take();
    let encoded = serde_json::to_vec(&data).ok()?;
    if record["format"] != 1
        || record["crc"] != crc32fast::hash(&encoded)
        || arr(&data["records"]).len() != 6
    {
        return None;
    }
    let flight = match data.as_object_mut()?.remove("campaign") {
        None | Some(V::Null) => None,
        Some(kept) => {
            let flight: State = serde_json::from_value(kept).ok()?;
            if !rules.accepts(&flight) {
                return None;
            }
            Some(flight)
        }
    };
    Some((record["generation"].as_u64()?, data, flight))
}
impl Book {
    pub fn load(path: PathBuf, rules: &Rules) -> Self {
        let (generation, data, flight) = [0, 1]
            .into_iter()
            .filter_map(|i| read(&path, i, rules))
            .max_by_key(|(generation, ..)| *generation)
            .unwrap_or_else(|| (0, empty(), None));
        Self {
            data,
            flight,
            path,
            generation,
            failed: false,
        }
    }
    fn write(&mut self) -> io::Result<()> {
        let generation = self.generation + 1;
        let mut data = self.data.clone();
        data["campaign"] = json!(self.flight);
        let crc = crc32fast::hash(&serde_json::to_vec(&data)?);
        let record = json!({"format":1,"generation":generation,"crc":crc,"data":data});
        shelf::keep(&self.path, generation % 2, &serde_json::to_vec(&record)?)?;
        self.generation = generation;
        Ok(())
    }
    pub fn commit(&mut self) {
        self.failed = self.write().is_err();
    }
    pub fn record(&mut self, at: usize, ticks: i64) {
        let old = n(&self.data["records"][at]);
        if old == 0 || old > ticks {
            self.data["records"][at] = json!(ticks)
        }
    }
    pub fn meet(&mut self, role: usize) {
        self.data["birds"] = json!(n(&self.data["birds"]) | (1 << role))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn previous_generation_survives_interruption() {
        let path = std::env::temp_dir().join(format!("pidgins-{}-save-test", std::process::id()));
        let rules = Rules::authored();
        let mut book = Book::load(path.clone(), &rules);
        book.record(1, 900);
        book.commit();
        book.record(1, 810);
        book.commit();
        assert_eq!(Book::load(path.clone(), &rules).data["records"][1], 810);
        fs::write(path.join("flight0.json"), b"{").unwrap();
        assert_eq!(Book::load(path.clone(), &rules).data["records"][1], 900);
        fs::remove_dir_all(path).unwrap()
    }
    /// A kept flight comes back as it was, and a save that puts the pilot
    /// somewhere the game has not is passed over for the one before.
    #[test]
    fn a_kept_flight_comes_back_and_a_lost_one_is_passed_over() {
        let path = std::env::temp_dir().join(format!("pidgins-{}-kept-test", std::process::id()));
        let rules = Rules::authored();
        let mut book = Book::load(path.clone(), &rules);
        assert!(book.flight.is_none());
        let mut flight = rules.begin();
        flight.sim.score = 1250;
        book.flight = Some(flight.clone());
        book.commit();
        let written: V =
            serde_json::from_slice(&fs::read(path.join("flight1.json")).unwrap()).unwrap();
        assert_eq!(written["data"]["campaign"], json!(flight));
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
}
