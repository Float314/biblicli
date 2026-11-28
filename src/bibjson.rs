use crate::downloadbible::get_config_dir;
// bible json
use crate::read_bible;
use crate::downloadbible;
use serde_json::{Value};
use rand::rng;

pub fn get_verse(book: downloadbible::BibleBook, chapter: u8, verse: u8) 
    -> Result<String, Box<dyn std::error::Error>> {
    let mut bible_dir = get_config_dir()?.join("json_dat");
    
    bible_dir = if read_bible::is_old_testament(book.clone()) {
        bible_dir.join("old_testament")
    } else {
        bible_dir.join("new_testament")
    };

    let filepat = bible_dir.join(format!("{}/{}.json", book.req_str, chapter));

    let filecont = std::fs::read_to_string(&filepat)
        .map_err(|e| format!("Could not read {}: {}", filepat.display(), e))?;
    let json_parsed: Value = serde_json::from_str(&filecont)?;

    let line = json_parsed["contents"]
        .as_array()
        .ok_or("Contents is not an array")?
        .iter()
        .find(|v| v["verse"].as_u64() == Some(verse as u64))
        .and_then(|v| v["line"].as_str())
        .ok_or_else(|| format!("Verse {} not found in {} chapter {}", verse, book.name, chapter))?;

    Ok(line.to_string())
}


