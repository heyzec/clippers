use std::{
    error::Error,
    fs::{self, File},
    io::{BufReader, Write},
};

use serde::{Deserialize, Serialize};

use crate::core::entry::Entry;
use crate::utils::paths;

#[derive(Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<Entry>,
    pub highest_id: u32,
}

pub fn load() -> Result<(History, bool), Box<dyn Error>> {
    let file_path = paths::get_history_file_path()?;

    if file_path.exists() {
        let file = File::open(&file_path)?;
        let reader = BufReader::new(file);
        let history = serde_json::from_reader(reader)?;
        Ok((history, false))
    } else {
        Ok((
            History {
                entries: Vec::new(),
                highest_id: 0,
            },
            true,
        ))
    }
}

pub fn save(history: History) -> Result<(), Box<dyn Error>> {
    let file_path = paths::get_history_file_path()?;
    let parent = file_path
        .parent()
        .expect("File path has no parent directory");

    // Create parent directories if they don't exist
    fs::create_dir_all(parent).unwrap();

    let file = File::create(&file_path)?;
    serde_json::to_writer_pretty(file, &history)?;

    Ok(())
}

pub fn read_blob(hash: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let blobs_dir = paths::get_blobs_dir()?;
    let blob_path = blobs_dir.join(hash);
    Ok(fs::read(blob_path)?)
}

pub fn write_blob(hash: &str, content: &[u8]) -> Result<(), Box<dyn Error>> {
    let blobs_dir = paths::get_blobs_dir()?;
    let blob_path = blobs_dir.join(hash);

    // Only write if it doesn't exist (content-addressable)
    if !blob_path.exists() {
        let mut file = File::create(blob_path)?;
        file.write_all(content)?;
    }
    Ok(())
}
