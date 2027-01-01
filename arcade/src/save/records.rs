//! The best runs. The old game kept one, the best score, under its records
//! key; that is still read and still written in the old form, so the old game
//! and this one agree on the record. New beside it is a table of the ten
//! best, which starts out holding whatever record the old game left.
use super::json::{Json, LARGEST_NUMBER};
use crate::sim::State;

/// One finished run, as the table shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub score: i64,
    /// The round it ended in, from 1.
    pub round: i64,
    /// Rivals unseated.
    pub rivals: i64,
    pub deaths: i64,
    /// The day it was flown, as the host writes it.
    pub date: String,
    /// It was flown on a daily tower.
    pub daily: bool,
}

/// A date is kept to this many characters: "2026-12-25" is ten.
const DATE_LIMIT_CHARACTERS: usize = 16;

impl Entry {
    /// The run a state has come to.
    pub fn of(state: &State, date: &str, daily: bool) -> Entry {
        Entry {
            score: state.score,
            round: state.climb.round,
            rivals: state.climb.kills,
            deaths: state.deaths,
            date: date.to_string(),
            daily,
        }
    }

    /// The entry a stored object holds. Only a score is asked of it; the old
    /// game called the rivals unseated `kills`, and the table calls them
    /// `rivals`.
    fn read(json: &Json, rivals_key: &str) -> Option<Entry> {
        let number = |key: &str| json.field(key).and_then(Json::number);
        let date = json.field("date").and_then(Json::text);
        let entry = Entry {
            score: number("score").filter(|score| *score > 0)?,
            round: number("round").unwrap_or(1),
            rivals: number(rivals_key).unwrap_or(0),
            deaths: number("deaths").unwrap_or(0),
            date: date.unwrap_or_default().to_string(),
            daily: json.field("daily").and_then(Json::bool).unwrap_or(false),
        };
        Some(entry.tidied())
    }

    /// The same with every number in the range a record may hold, and its date
    /// cut to one short line.
    fn tidied(self) -> Entry {
        let date = self.date.chars().filter(|letter| !letter.is_control());
        Entry {
            score: self.score.clamp(0, LARGEST_NUMBER),
            round: self.round.clamp(1, LARGEST_NUMBER),
            rivals: self.rivals.clamp(0, LARGEST_NUMBER),
            deaths: self.deaths.clamp(0, LARGEST_NUMBER),
            date: date.take(DATE_LIMIT_CHARACTERS).collect(),
            daily: self.daily,
        }
    }

    /// As a row of the table.
    fn row(&self) -> Json {
        Json::object([
            ("score", Json::Number(self.score)),
            ("round", Json::Number(self.round)),
            ("rivals", Json::Number(self.rivals)),
            ("deaths", Json::Number(self.deaths)),
            ("date", Json::Text(self.date.clone())),
            ("daily", Json::Bool(self.daily)),
        ])
    }

    /// As the old game wrote its best run.
    fn old_best(&self) -> Json {
        Json::object([
            ("score", Json::Number(self.score)),
            ("round", Json::Number(self.round)),
            ("kills", Json::Number(self.rivals)),
            ("deaths", Json::Number(self.deaths)),
            ("build", Json::Text(BUILD.to_string())),
            ("date", Json::Text(self.date.clone())),
        ])
    }
}

/// Who wrote a record: the game, and which version of it.
const BUILD: &str = concat!("STRUTHIO-ARCADE-", env!("CARGO_PKG_VERSION"));

/// Where a finished run came in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placing {
    /// Its place in the table, 0 for the top, if it made the table.
    pub place: Option<usize>,
    /// It beat the best score there was. As in the old game, a run that scored
    /// nothing is no record, and neither is one that only equals the best.
    pub best: bool,
}

/// The table of the best runs, best first.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Records {
    table: Vec<Entry>,
    /// Whatever else the old game's records held beside its best run. It is
    /// written back untouched, as the old game wrote it back.
    others: Vec<(String, Json)>,
}

/// The table holds this many runs.
const TABLE_LENGTH: usize = 10;
/// What a stored table calls itself.
const TABLE_FORMAT: &str = "struthio-arcade-table";
const TABLE_VERSION: i64 = 1;

impl Records {
    /// The records two stored texts hold: the old game's, and the table.
    /// Either may be missing or unreadable; what can be read is kept.
    pub(super) fn read(
        old_records: Option<&str>,
        table: Option<&str>,
    ) -> Records {
        let (old, table) = (Json::stored(old_records), Json::stored(table));
        let mut others = old.object_fields().unwrap_or_default().to_vec();
        others.retain(|(key, _)| key != "best");
        let mut records = Records { table: Vec::new(), others };

        let rows = if table.is_of(TABLE_FORMAT, TABLE_VERSION) {
            table.field("runs").and_then(Json::list).unwrap_or_default()
        } else {
            &[]
        };
        for entry in rows.iter().filter_map(|row| Entry::read(row, "rivals")) {
            records.place(entry);
        }
        // The old game may have set a record since the table was last written.
        if let Some(best) = old.field("best")
            && let Some(best) = Entry::read(best, "kills")
            && !records.holds(&best)
        {
            records.place(best);
        }
        records
    }

    /// The best run there has been.
    pub fn best(&self) -> Option<&Entry> {
        self.table.first()
    }

    /// The ten best runs, or as many as there have been, best first.
    pub fn table(&self) -> &[Entry] {
        &self.table
    }

    /// Enters a finished run and says where it came in.
    pub(super) fn enter(&mut self, entry: Entry) -> Placing {
        let entry = entry.tidied();
        if entry.score == 0 {
            return Placing { place: None, best: false };
        }
        let place = self.place(entry);
        Placing { place, best: place == Some(0) }
    }

    /// The best run in the old game's form, to store under its records key.
    pub(super) fn old_records_text(&self) -> String {
        let mut fields = self.others.clone();
        if let Some(best) = self.best() {
            fields.insert(0, ("best".to_string(), best.old_best()));
        }
        Json::Object(fields).written()
    }

    /// The table as text to store.
    pub(super) fn table_text(&self) -> String {
        let runs = self.table.iter().map(Entry::row).collect();
        Json::object([
            ("format", Json::Text(TABLE_FORMAT.to_string())),
            ("version", Json::Number(TABLE_VERSION)),
            ("runs", Json::List(runs)),
        ])
        .written()
    }

    /// Whether the table has this run of the old game's record already. That
    /// record does not say whether a run was daily, so score and round must do.
    fn holds(&self, entry: &Entry) -> bool {
        self.table
            .iter()
            .any(|held| (held.score, held.round) == (entry.score, entry.round))
    }

    /// Puts a run below every run that scored as much or more, if that is
    /// still in the table.
    fn place(&mut self, entry: Entry) -> Option<usize> {
        let place =
            self.table.partition_point(|held| held.score >= entry.score);
        self.table.insert(place, entry);
        self.table.truncate(TABLE_LENGTH);
        (place < TABLE_LENGTH).then_some(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scoring(score: i64) -> Entry {
        Entry {
            score,
            round: 1 + score / 10_000,
            rivals: score / 500,
            deaths: 2,
            date: "2026-12-25".into(),
            daily: false,
        }
    }

    const OLD_RECORDS: &str = r#"{"best":{"score":48250,"round":3,"kills":31,"deaths":4,"build":"STRUTHIO-ARCADE-1.9.0","date":"2026-11-02"}}"#;

    #[test]
    fn with_nothing_stored_there_is_no_record() {
        let records = Records::read(None, None);
        assert_eq!(records.best(), None);
        assert!(records.table().is_empty());
    }

    #[test]
    fn the_old_games_best_is_the_record_and_heads_the_table() {
        let records = Records::read(Some(OLD_RECORDS), None);
        let best = Entry {
            score: 48250,
            round: 3,
            rivals: 31,
            deaths: 4,
            date: "2026-11-02".into(),
            daily: false,
        };
        assert_eq!(records.best(), Some(&best));
        assert_eq!(records.table(), [best]);
    }

    #[test]
    fn the_table_keeps_the_ten_best_in_order_and_says_where_each_came_in() {
        let mut records = Records::default();
        assert_eq!(
            records.enter(scoring(5000)),
            Placing { place: Some(0), best: true }
        );
        assert_eq!(
            records.enter(scoring(9000)),
            Placing { place: Some(0), best: true }
        );
        assert_eq!(
            records.enter(scoring(7000)),
            Placing { place: Some(1), best: false }
        );
        for score in 1..=8 {
            records.enter(scoring(score * 1000));
        }
        let scores: Vec<i64> =
            records.table().iter().map(|run| run.score).collect();
        assert_eq!(
            scores,
            [9000, 8000, 7000, 7000, 6000, 5000, 5000, 4000, 3000, 2000]
        );
        assert_eq!(
            records.enter(scoring(1500)),
            Placing { place: None, best: false }
        );
        assert_eq!(
            records.enter(scoring(2000)),
            Placing { place: None, best: false },
            "level with the last is too late"
        );
        assert_eq!(records.table().len(), TABLE_LENGTH);
    }

    #[test]
    fn a_run_that_scored_nothing_or_only_equals_the_best_is_no_record() {
        let mut records = Records::default();
        assert_eq!(
            records.enter(scoring(0)),
            Placing { place: None, best: false }
        );
        assert!(records.table().is_empty());
        records.enter(scoring(4000));
        assert_eq!(
            records.enter(scoring(4000)),
            Placing { place: Some(1), best: false }
        );
    }

    #[test]
    fn what_is_written_is_read_back() {
        let mut records = Records::read(Some(OLD_RECORDS), None);
        records.enter(Entry { daily: true, ..scoring(60_000) });
        records.enter(scoring(12_000));
        let again = Records::read(
            Some(&records.old_records_text()),
            Some(&records.table_text()),
        );
        assert_eq!(again, records);
        assert_eq!(again.table().len(), 3);
        assert!(again.table()[0].daily);
    }

    #[test]
    fn the_best_is_written_as_the_old_game_wrote_it() {
        let mut records =
            Records::read(Some(r#"{"best":null,"theirs":[1,2]}"#), None);
        records.enter(Entry {
            score: 4250,
            round: 2,
            rivals: 9,
            deaths: 3,
            date: "2026-12-25".into(),
            daily: true,
        });
        let expected = format!(
            r#"{{"best":{{"score":4250,"round":2,"kills":9,"deaths":3,"build":"{BUILD}","date":"2026-12-25"}},"theirs":[1,2]}}"#
        );
        assert_eq!(records.old_records_text(), expected);
    }

    #[test]
    fn a_record_the_old_game_set_since_the_table_was_written_joins_the_table() {
        let mut records = Records::default();
        records.enter(scoring(60_000));
        records.enter(scoring(20_000));
        let table = records.table_text();
        let merged = Records::read(Some(OLD_RECORDS), Some(&table));
        let scores: Vec<i64> =
            merged.table().iter().map(|run| run.score).collect();
        assert_eq!(scores, [60_000, 48_250, 20_000]);
        let unchanged = Records::read(
            Some(&merged.old_records_text()),
            Some(&merged.table_text()),
        );
        assert_eq!(
            unchanged.table().len(),
            3,
            "the same record is not entered twice"
        );
    }

    #[test]
    fn unreadable_records_cost_only_what_cannot_be_read() {
        let mut records = Records::default();
        records.enter(scoring(20_000));
        let table = records.table_text();
        for junk in [
            "",
            "not json",
            "[]",
            "{\"best\":7}",
            "{\"best\":{\"score\":\"high\"}}",
            "{\"best\":{\"score\":-5}}",
        ] {
            assert_eq!(
                Records::read(Some(junk), Some(&table)).table(),
                records.table(),
                "{junk}"
            );
            assert_eq!(
                Records::read(Some(OLD_RECORDS), Some(junk))
                    .best()
                    .map(|run| run.score),
                Some(48_250),
                "{junk}"
            );
        }
        let another_version = table.replace("\"version\":1", "\"version\":2");
        assert!(Records::read(None, Some(&another_version)).table().is_empty());
        let one_bad_row = table.replace(
            "\"runs\":[",
            "\"runs\":[{\"score\":true},7,{\"score\":30000,\"date\":5},",
        );
        let scores: Vec<i64> = Records::read(None, Some(&one_bad_row))
            .table()
            .iter()
            .map(|run| run.score)
            .collect();
        assert_eq!(scores, [30_000, 20_000]);
    }

    #[test]
    fn a_stored_table_of_any_length_and_any_dates_is_cut_to_size() {
        let rows: Vec<String> = (1..=40)
            .map(|i| format!(r#"{{"score":{i},"date":"{}"}}"#, "9".repeat(i)))
            .collect();
        let text = format!(
            r#"{{"format":"struthio-arcade-table","version":1,"runs":[{}]}}"#,
            rows.join(",")
        );
        let records = Records::read(None, Some(&text));
        assert_eq!(records.table().len(), TABLE_LENGTH);
        assert_eq!(records.best().map(|run| run.score), Some(40));
        assert!(
            records
                .table()
                .iter()
                .all(|run| run.date.chars().count() <= DATE_LIMIT_CHARACTERS)
        );
        let mut records = Records::default();
        records
            .enter(Entry { date: "25 DEC\n2026\u{7}".into(), ..scoring(500) });
        assert_eq!(records.table()[0].date, "25 DEC2026", "one line");
    }
}
