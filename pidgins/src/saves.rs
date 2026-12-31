//! Two independent generations of local progress. Write through a temporary
//! file before replacing the older generation, keeping the last good save.
use super::*;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub struct Book {
    pub data: V,
    path: PathBuf,
    generation: u64,
    pub failed: bool,
}
fn empty() -> V {
    json!({"buzz":true,"sound":true,"hints":true,"motion":true,"bold":false,"birds":513,"score":0,
    "chain":0,"level":1,"records":[0,0,0,0,0,0],"campaign":null})
}
fn read(path: &Path) -> Option<(u64, V)> {
    let bytes = fs::read(path).ok()?;
    let record: V = serde_json::from_slice(&bytes).ok()?;
    let data = &record["data"];
    let encoded = serde_json::to_vec(data).ok()?;
    if record["format"] != 1
        || record["crc"] != crc32fast::hash(&encoded)
        || arr(&data["records"]).len() != 6
    {
        return None;
    }
    let state = &data["campaign"];
    if !state.is_null()
        && (state["sim"]["mode"] != "CAMPAIGN"
            || !state["actors"].is_array()
            || !(1..=29).contains(&n(&state["circuit"]["levelCursor"])))
    {
        return None;
    }
    Some((record["generation"].as_u64()?, data.clone()))
}
impl Book {
    pub fn load(path: PathBuf) -> Self {
        let (generation, data) = [0, 1]
            .into_iter()
            .filter_map(|i| read(&path.join(format!("flight{i}.json"))))
            .max_by_key(|(g, _)| *g)
            .unwrap_or_else(|| (0, empty()));
        Self {
            data,
            path,
            generation,
            failed: false,
        }
    }
    fn write(&mut self) -> io::Result<()> {
        fs::create_dir_all(&self.path)?;
        let generation = self.generation + 1;
        let crc = crc32fast::hash(&serde_json::to_vec(&self.data)?);
        let record = json!({"format":1,"generation":generation,"crc":crc,"data":self.data});
        let tmp = self.path.join("flight.tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec(&record)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(
            tmp,
            self.path.join(format!("flight{}.json", generation % 2)),
        )?;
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
    #[test]
    fn previous_generation_survives_interruption() {
        let path = std::env::temp_dir().join(format!("pidgins-{}-save-test", std::process::id()));
        let mut book = Book::load(path.clone());
        book.record(1, 900);
        book.commit();
        book.record(1, 810);
        book.commit();
        assert_eq!(Book::load(path.clone()).data["records"][1], 810);
        fs::write(path.join("flight0.json"), b"{").unwrap();
        assert_eq!(Book::load(path.clone()).data["records"][1], 900);
        fs::remove_dir_all(path).unwrap()
    }
}
