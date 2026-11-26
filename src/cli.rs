// cli.rs - Structs for CLI. 

use clap::{Parser, Args, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "biblicli")]
#[command(about = "Bible + more in the terminal screen!", long_about=None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Setup CLI (First step. Run this if you havent!)
    Setup,
    /// License for this Product (CLI)
    License, 
    /// Info about this product (CLI)
    Info,
    /// Download entire bible in AppData or simmilar folders
    DownloadBible,
    /// Download specific Book in AppData (Use it only specifically)
    DownloadSpecific {
        #[arg(value_name = "book")]
        book_name: String,
        #[arg(short, long)]
        req_alias: Option<String>, 
        #[arg(short, long)]
        number_of_books: Option<u8>,
    },
    /// Download Entire Testament.
    DownloadTestament {
        #[arg(short, long)]
        testament_name: Testaments
    },
    /// Confess To your sin 
    Confess,
    /// Read a particular book.
    Read {
        #[arg(value_name = "book", short, long)]
        book_name: String, 
        #[arg(short, long)]
        chapter: Option<u8>,
    },
    /// generate a prayer 
    GeneratePrayer {
        #[arg(value_name = "type")]
        prayer_type: PrayerType, 
    },
    /// Download a particular Database of Prayers. 
    DownloadDatabase {
        database: Databases
    }, 
    /// Generate a random verse and prints on terminal. 
    GenerateVerse {
        #[arg(short, long)]
        book: Option<String>
    },
    /// Prints specified Verse on the Terminal.
    PrintPlainVerse { 
        #[arg(short, long)]
        book: String, 
        chapter: u8, 
        verse: u8,
    }, 
    /// Prints a chapter from the text file into the terminal
    PrintChapter {
        #[arg(short, long)]
        book: String, 
        #[arg(short, long)]
        chapter: u8,
    },
}

#[derive(Debug, ValueEnum, Clone)]
pub enum Testaments {
    OldTestament, 
    NewTestament,
    SamaritesBible,
}

#[derive(Debug, ValueEnum, Clone)]
pub enum PrayerType {
    Regular, 
    DidSin, 
    Thankful,
}

#[derive(Debug, ValueEnum, Clone)]
pub enum Databases {
    BibleJSON, 
    PrayersJSON, 
    All
}
