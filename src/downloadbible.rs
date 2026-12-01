// file to download the entire bible or testaments
use colorize::AnsiColor;
use dirs;
use indicatif::{ProgressBar, ProgressIterator, ProgressStyle};
use std::io;
use std::path::{Path, PathBuf};
use std::{fs, fs::File};
use ureq::get;

pub fn download_file(url: &str, dest_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Ensure the parent directory exists
    let path = Path::new(dest_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut response = ureq::get(url).call()?;
    let mut reader = response.body_mut().as_reader();
    let mut out_file = File::create(dest_path)?;

    io::copy(&mut reader, &mut out_file)?;
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct BibleBook {
    pub name: &'static str,
    pub chapter: u32,
    pub req_str: &'static str,
}

pub fn old_testament_contents() -> Vec<BibleBook> {
    vec![
        BibleBook {
            name: "Genesis",
            chapter: 50,
            req_str: "genesis",
        },
        BibleBook {
            name: "Exodus",
            chapter: 40,
            req_str: "exodus",
        },
        BibleBook {
            name: "Leviticus",
            chapter: 27,
            req_str: "leviticus",
        },
        BibleBook {
            name: "Numbers",
            chapter: 36,
            req_str: "numbers",
        },
        BibleBook {
            name: "Deuteronomy",
            chapter: 34,
            req_str: "deuteronomy",
        },
        BibleBook {
            name: "Joshua",
            chapter: 24,
            req_str: "joshua",
        },
        BibleBook {
            name: "Judges",
            chapter: 21,
            req_str: "judges",
        },
        BibleBook {
            name: "Ruth",
            chapter: 4,
            req_str: "ruth",
        },
        BibleBook {
            name: "1 Samuel",
            chapter: 31,
            req_str: "1-samuel",
        },
        BibleBook {
            name: "2 Samuel",
            chapter: 24,
            req_str: "2-samuel",
        },
        BibleBook {
            name: "1 Kings",
            chapter: 22,
            req_str: "1-kings",
        },
        BibleBook {
            name: "2 Kings",
            chapter: 25,
            req_str: "2-kings",
        },
        BibleBook {
            name: "1 Chronicles",
            chapter: 29,
            req_str: "1-chronicles",
        },
        BibleBook {
            name: "2 Chronicles",
            chapter: 36,
            req_str: "2-chronicles",
        },
        BibleBook {
            name: "Ezra",
            chapter: 10,
            req_str: "ezra",
        },
        BibleBook {
            name: "Nehemiah",
            chapter: 13,
            req_str: "nehemiah",
        },
        BibleBook {
            name: "Esther",
            chapter: 10,
            req_str: "esther",
        },
        BibleBook {
            name: "Job",
            chapter: 42,
            req_str: "job",
        },
        /* BibleBook { name: "Psalms", chapter: 150, req_str: "psalms" }, */  // book of psalms isnt
        // available for now
        BibleBook {
            name: "Proverbs",
            chapter: 31,
            req_str: "proverbs",
        },
        BibleBook {
            name: "Ecclesiastes",
            chapter: 12,
            req_str: "ecclesiastes",
        },
        BibleBook {
            name: "Song of Solomon",
            chapter: 8,
            req_str: "song-of-solomon",
        },
        BibleBook {
            name: "Isaiah",
            chapter: 66,
            req_str: "isaiah",
        },
        BibleBook {
            name: "Jeremiah",
            chapter: 52,
            req_str: "jeremiah",
        },
        BibleBook {
            name: "Lamentations",
            chapter: 5,
            req_str: "lamentations",
        },
        BibleBook {
            name: "Ezekiel",
            chapter: 48,
            req_str: "ezekiel",
        },
        BibleBook {
            name: "Daniel",
            chapter: 12,
            req_str: "daniel",
        },
        BibleBook {
            name: "Hosea",
            chapter: 14,
            req_str: "hosea",
        },
        BibleBook {
            name: "Joel",
            chapter: 3,
            req_str: "joel",
        },
        BibleBook {
            name: "Amos",
            chapter: 9,
            req_str: "amos",
        },
        BibleBook {
            name: "Obadiah",
            chapter: 1,
            req_str: "obadiah",
        },
        BibleBook {
            name: "Jonah",
            chapter: 4,
            req_str: "jonah",
        },
        BibleBook {
            name: "Micah",
            chapter: 7,
            req_str: "micah",
        },
        BibleBook {
            name: "Nahum",
            chapter: 3,
            req_str: "nahum",
        },
        BibleBook {
            name: "Habakkuk",
            chapter: 3,
            req_str: "habakkuk",
        },
        BibleBook {
            name: "Zephaniah",
            chapter: 3,
            req_str: "zephaniah",
        },
        BibleBook {
            name: "Haggai",
            chapter: 2,
            req_str: "haggai",
        },
        BibleBook {
            name: "Zechariah",
            chapter: 14,
            req_str: "zechariah",
        },
        BibleBook {
            name: "Malachi",
            chapter: 4,
            req_str: "malachi",
        },
    ]
}

pub fn new_testament_contents() -> Vec<BibleBook> {
    vec![
        BibleBook {
            name: "Matthew",
            chapter: 28,
            req_str: "matthew",
        },
        BibleBook {
            name: "Mark",
            chapter: 16,
            req_str: "mark",
        },
        BibleBook {
            name: "Luke",
            chapter: 24,
            req_str: "luke",
        },
        BibleBook {
            name: "John",
            chapter: 21,
            req_str: "john",
        },
        BibleBook {
            name: "Acts",
            chapter: 28,
            req_str: "acts",
        },
        BibleBook {
            name: "Romans",
            chapter: 16,
            req_str: "romans",
        },
        BibleBook {
            name: "1 Corinthians",
            chapter: 16,
            req_str: "1-corinthians",
        },
        BibleBook {
            name: "2 Corinthians",
            chapter: 13,
            req_str: "2-corinthians",
        },
        BibleBook {
            name: "Galatians",
            chapter: 6,
            req_str: "galatians",
        },
        BibleBook {
            name: "Ephesians",
            chapter: 6,
            req_str: "ephesians",
        },
        BibleBook {
            name: "Philippians",
            chapter: 4,
            req_str: "philippians",
        },
        BibleBook {
            name: "Colossians",
            chapter: 4,
            req_str: "colossians",
        },
        BibleBook {
            name: "1 Thessalonians",
            chapter: 5,
            req_str: "1-thessalonians",
        },
        BibleBook {
            name: "2 Thessalonians",
            chapter: 3,
            req_str: "2-thessalonians",
        },
        BibleBook {
            name: "1 Timothy",
            chapter: 6,
            req_str: "1-timothy",
        },
        BibleBook {
            name: "2 Timothy",
            chapter: 4,
            req_str: "2-timothy",
        },
        BibleBook {
            name: "Titus",
            chapter: 3,
            req_str: "titus",
        },
        BibleBook {
            name: "Philemon",
            chapter: 1,
            req_str: "philemon",
        },
        BibleBook {
            name: "Hebrews",
            chapter: 13,
            req_str: "hebrews",
        },
        BibleBook {
            name: "James",
            chapter: 5,
            req_str: "james",
        },
        BibleBook {
            name: "1 Peter",
            chapter: 5,
            req_str: "1-peter",
        },
        BibleBook {
            name: "2 Peter",
            chapter: 3,
            req_str: "2-peter",
        },
        BibleBook {
            name: "1 John",
            chapter: 5,
            req_str: "1-john",
        },
        BibleBook {
            name: "2 John",
            chapter: 1,
            req_str: "2-john",
        },
        BibleBook {
            name: "3 John",
            chapter: 1,
            req_str: "3-john",
        },
        BibleBook {
            name: "Jude",
            chapter: 1,
            req_str: "jude",
        },
        BibleBook {
            name: "Revelation",
            chapter: 22,
            req_str: "revelation",
        },
    ]
}

pub fn samarites_bible_contents() -> Vec<BibleBook> {
    vec![
        BibleBook {
            name: "Genesis",
            chapter: 50,
            req_str: "genesis",
        },
        BibleBook {
            name: "Exodus",
            chapter: 40,
            req_str: "exodus",
        },
        BibleBook {
            name: "Leviticus",
            chapter: 27,
            req_str: "leviticus",
        },
        BibleBook {
            name: "Numbers",
            chapter: 36,
            req_str: "numbers",
        },
        BibleBook {
            name: "Deuteronomy",
            chapter: 34,
            req_str: "deuteronomy",
        },
    ] /* the 20 samaritians devs gonna love this */
}

/// get config dir (string:Std::error::error)
pub fn get_config_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cfgdir = dirs::config_dir().ok_or("Could not determine config directory")?;
    Ok(cfgdir.join("biblicli"))
}

pub fn get_bible_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cfgdir = get_config_dir()?;
    Ok(cfgdir.join("bible"))
}

pub fn old_testament_download() -> Result<(), Box<dyn std::error::Error>> {
    let bible_cont = old_testament_contents();

    // Calculate total chapters across all books for an accurate progress bar length
    let total_chapters: u64 = bible_cont.iter().map(|b| b.chapter as u64).sum();

    let pb = ProgressBar::new(total_chapters);
    pb.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=>-"),
    );

    println!("Starting to download Old Testament!");
    for book in &bible_cont {
        let storage_dir = get_bible_dir()?;

        for i in 1..=book.chapter {
            pb.set_message(format!("Downloading {} ch. {}", book.name, i));

            let fil = format!(
                "{}/old_testament/{}/{}.txt",
                storage_dir.display(),
                book.req_str,
                i
            );
            let url = format!(
                "https://blessedtxts.com/downloads/web/{}/{}.txt",
                book.req_str, i
            );

            match download_file(&url, &fil) {
                Ok(()) => {}
                Err(err) => {
                    eprintln!(
                        "{} Unable to download {} {}. Please try again. Handled Error: {}",
                        "Error!".red(),
                        book.name,
                        i,
                        dbg!(err)
                    )
                }
            };
            pb.inc(1); // Increments instantly per chapter so you see immediate movement!
        }
    }

    pb.finish_with_message("Old Testament download complete!");
    Ok(())
}

pub fn new_testament_download() -> Result<(), Box<dyn std::error::Error>> {
    let bible_cont = new_testament_contents();

    // Calculate total chapters across all books for an accurate progress bar length
    let total_chapters: u64 = bible_cont.iter().map(|b| b.chapter as u64).sum();

    let pb = ProgressBar::new(total_chapters);
    pb.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=>-"),
    );

    println!("Starting to download new testament!");
    for book in &bible_cont {
        let storage_dir = get_bible_dir()?;

        for i in 1..=book.chapter {
            pb.set_message(format!("Downloading {} ch. {}", book.name, i));

            let fil = format!(
                "{}/new_testament/{}/{}.txt",
                storage_dir.display(),
                book.req_str,
                i
            );
            let url = format!(
                "https://blessedtxts.com/downloads/web/{}/{}.txt",
                book.req_str, i
            );

            match download_file(&url, &fil) {
                Ok(()) => {}
                Err(err) => {
                    eprintln!(
                        "{} Unable to download {} {}. Please try again. Handled Error: {}",
                        "Error!".red(),
                        book.name,
                        i,
                        dbg!(err)
                    )
                }
            };
            pb.inc(1); // Increments instantly per chapter so you see immediate movement!
        }
    }

    pb.finish_with_message("New Testament download complete!");
    println!("Loop exited!");
    Ok(())
}

pub fn samarites_testament_download() -> Result<(), Box<dyn std::error::Error>> {
    let bible_cont = samarites_bible_contents();

    // Calculate total chapters across all books for an accurate progress bar length
    let total_chapters: u64 = bible_cont.iter().map(|b| b.chapter as u64).sum();

    let pb = ProgressBar::new(total_chapters);
    pb.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=>-"),
    );

    println!("Starting to download samarites bible!");
    for book in &bible_cont {
        let storage_dir = get_bible_dir()?;

        for i in 1..=book.chapter {
            pb.set_message(format!("Downloading {} ch. {}", book.name, i));

            let fil = format!(
                "{}/samaritians_bible/{}/{}.txt",
                storage_dir.display(),
                book.req_str,
                i
            );
            let url = format!(
                "https://blessedtxts.com/downloads/web/{}/{}.txt",
                book.req_str, i
            );

            match download_file(&url, &fil) {
                Ok(()) => {}
                Err(err) => {
                    eprintln!(
                        "{} Unable to download {} {}. Please try again. Handled Error: {}",
                        "Error!".red(),
                        book.name,
                        i,
                        dbg!(err)
                    )
                }
            };
            pb.inc(1); // Increments instantly per chapter so you see immediate movement!
        }
    }

    pb.finish_with_message("Samarites Bible download complete!");
    println!("Loop exited!");
    Ok(())
}

pub fn prayer_database_get() -> Result<String, Box<dyn std::error::Error>> {
    let requesst =
        ureq::get("https://the-collection-of-catholic-prayers-api.vercel.app/v1/basic_prayers")
            .call()?
            .body_mut()
            .read_to_string()?;
    let json_parsed: serde_json::Value = serde_json::from_str(&requesst.to_string())?;
    let json_preety = serde_json::to_string_pretty(&json_parsed)?;

    Ok(json_preety)
}

pub fn download_entire() -> Result<(), Box<dyn std::error::Error>> {
    old_testament_download()?;
    new_testament_download()?;

    let dbprayer = prayer_database_get()?;
    let json_path = get_config_dir().unwrap().join("prayer_db.json");

    fs::write(json_path, dbprayer)?;
    Ok(())
}
