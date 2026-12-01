use crate::downloadbible::BibleBook;
use crate::downloadbible::get_config_dir;
// bible json
use crate::downloadbible;
use crate::read_bible;
use rand::{rng, seq::IndexedRandom};
use serde_json::Value;

pub fn fetch_number_of_verses(jsontext: String) -> Option<usize> {
    let v: serde_json::Value = serde_json::from_str(jsontext.as_str()).ok()?;

    v["contents"].as_array().map(|arr| arr.len())
}

pub fn get_filecont_json_biblebook(
    book: downloadbible::BibleBook,
    chapter: u32,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut bible_dir = get_config_dir()?.join("json_dat");

    bible_dir = if read_bible::is_old_testament(book.clone()) {
        bible_dir.join("old_testament")
    } else {
        bible_dir.join("new_testament")
    };

    let filepat = bible_dir.join(format!("{}/{}.json", book.req_str, chapter));

    let filecont = std::fs::read_to_string(&filepat);

    Ok(filecont?)
}

pub fn get_verse(
    book: downloadbible::BibleBook,
    chapter: u8,
    verse: u8,
) -> Result<String, Box<dyn std::error::Error>> {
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
        .ok_or_else(|| {
            format!(
                "Verse {} not found in {} chapter {}",
                verse, book.name, chapter
            )
        })?;

    Ok(line.to_string())
}

pub fn random_verse() -> Result<String, Box<dyn std::error::Error>> {
    let mut books_choose = downloadbible::old_testament_contents();
    books_choose.extend(downloadbible::new_testament_contents());

    let mut rng = rand::rng();

    match books_choose.choose(&mut rng) {
        Some(book) => {
            let chapter_chose = rand::random_range(1..=book.chapter);
            let verses =
                fetch_number_of_verses(get_filecont_json_biblebook(book.clone(), chapter_chose)?);

            let verse = rand::random_range(1..=verses.expect("what"));

            println!(
                "From {} {} verse {}\n",
                book.name,
                chapter_chose.clone(),
                verse.clone()
            );

            return Ok(get_verse(
                *book,
                chapter_chose.try_into().unwrap(),
                verse.try_into().unwrap(),
            )?);
        }
        None => {
            return Err("vectors empty!?".into());
        }
    }
}
