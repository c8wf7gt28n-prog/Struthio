//! What the game remembers, each thing in a file of its own in the folder the
//! phone gives the app.
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// A file on its way to replace another has this at the end of its name. No key
/// of the game ends like that.
const UNFINISHED: &str = ".unfinished";

pub struct Shelf {
    folder: PathBuf,
}

impl Shelf {
    /// The shelf in this folder, made if it is not there yet. An error if
    /// nothing can be kept in it.
    pub fn open(folder: &Path) -> io::Result<Shelf> {
        fs::create_dir_all(folder)?;
        let shelf = Shelf { folder: folder.to_path_buf() };
        shelf.store("probe", "")?;
        shelf.forget("probe")?;
        Ok(shelf)
    }

    /// All there is on it: keys, and what each holds.
    pub fn everything(&self) -> Vec<(String, String)> {
        let Ok(files) = fs::read_dir(&self.folder) else { return Vec::new() };
        let mut kept: Vec<(String, String)> = files
            .filter_map(|file| {
                let path = file.ok()?.path();
                let key = path.file_name()?.to_str()?.to_string();
                Some((
                    self.place(&key).ok().map(|_| key)?,
                    fs::read_to_string(path).ok()?,
                ))
            })
            .collect();
        kept.sort();
        kept
    }

    /// Keeps `value` under `key`. Whatever happens on the way, there is always
    /// either the old value or the new one.
    pub fn store(&self, key: &str, value: &str) -> io::Result<()> {
        let place = self.place(key)?;
        let unfinished = self.folder.join(format!("{key}{UNFINISHED}"));
        fs::write(&unfinished, value)?;
        fs::rename(unfinished, place)
    }

    /// Empties the place of `key`, if there is anything in it.
    pub fn forget(&self, key: &str) -> io::Result<()> {
        match fs::remove_file(self.place(key)?) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// The file for a key. Keys are the game's own, plain words with dots
    /// between them, and so good names for files.
    fn place(&self, key: &str) -> io::Result<PathBuf> {
        let plain = key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte));
        if plain
            && !key.is_empty()
            && !key.starts_with('.')
            && !key.ends_with(UNFINISHED)
        {
            Ok(self.folder.join(key))
        } else {
            Err(io::Error::new(
                ErrorKind::InvalidInput,
                format!("{key:?} is no key"),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of this test's own that is not there yet.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir()
            .join(format!("struthio-shelf-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
        all.iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn what_is_stored_is_there_the_next_time() {
        let folder = folder("next-time");
        let shelf = Shelf::open(&folder).unwrap();
        assert_eq!(shelf.everything(), []);
        shelf.store("struthio.arcade.v1.records", "12250").unwrap();
        shelf.store("struthio.arcade.v1.run.A", "über den Wolken").unwrap();
        shelf.store("struthio.arcade.v1.records", "20000").unwrap();
        let again = Shelf::open(&folder).unwrap();
        let both = [
            ("struthio.arcade.v1.records", "20000"),
            ("struthio.arcade.v1.run.A", "über den Wolken"),
        ];
        assert_eq!(again.everything(), pairs(&both));
        again.forget("struthio.arcade.v1.records").unwrap();
        again.forget("struthio.arcade.v1.records").unwrap();
        assert_eq!(again.everything(), pairs(&both[1..]));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_that_was_never_finished_is_not_read() {
        let folder = folder("unfinished");
        let shelf = Shelf::open(&folder).unwrap();
        shelf.store("run", "whole").unwrap();
        fs::write(folder.join("run.unfinished"), "ha").unwrap();
        fs::write(folder.join("flight"), [0xFF, 0xFE]).unwrap();
        assert_eq!(
            shelf.everything(),
            pairs(&[("run", "whole")]),
            "nor one that is not text"
        );
        shelf.store("run", "whole again").unwrap();
        assert!(!folder.join("run.unfinished").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_key_never_leads_out_of_the_folder() {
        let folder = folder("keys");
        let shelf = Shelf::open(&folder).unwrap();
        for key in [
            "",
            "..",
            "../records",
            "a/b",
            ".hidden",
            "with space",
            "x.unfinished",
        ] {
            assert_eq!(
                shelf.store(key, "").unwrap_err().kind(),
                ErrorKind::InvalidInput,
                "{key}"
            );
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_no_shelf() {
        let file = folder("a-file");
        fs::write(&file, "").unwrap();
        assert!(Shelf::open(&file.join("inside")).is_err());
        fs::remove_file(file).unwrap();
    }
}
