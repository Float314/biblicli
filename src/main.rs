mod cli;
use crate::{
    cli::Commands,
    downloadbible::{get_config_dir, samarites_testament_download},
    read_bible::read_render,
};
use clap::{Args, Parser};
use colorize::AnsiColor;
mod bibjson;
mod bible_enums;
mod confess_func;
mod downloadbible;
mod info_license;
mod read_bible;
mod setup;
use serde::Deserialize;
mod prayergen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse();

    match args.command {
        Commands::Setup => {
            let _ = setup::ask_details();
        }
        Commands::DownloadTestament { testament_name } => match testament_name {
            cli::Testaments::OldTestament => {
                let _ = downloadbible::old_testament_download();
            }
            cli::Testaments::NewTestament => {
                let _ = downloadbible::new_testament_download();
            }
            cli::Testaments::SamaritesBible => {
                let _ = downloadbible::samarites_testament_download();
            }
        },
        Commands::DownloadBible => {
            downloadbible::download_entire().unwrap();
        }
        Commands::Confess => {
            let _ = confess_func::confess();
        }
        Commands::Read { book_name, chapter } => {
            // read_bible::example_rtti();
            let book = read_bible::match_contents_bible(book_name).unwrap();
            let contents = read_bible::fetch_bible_text(book.clone(), chapter.unwrap()).unwrap();
            read_bible::read_render(contents, book.name.into(), chapter.unwrap()).unwrap();
        }
        Commands::License => {
            info_license::license_show();
        }
        Commands::DownloadDatabase => {
            println!("Cloning remote repository of Data gh:Float314/biblicli-data.git");
            let _repo = git2::Repository::clone(
                "https://github.com/Float314/biblicli-data.git",
                downloadbible::get_config_dir().unwrap(),
            )
            .unwrap();
            println!("Downloading Database of prayers");

            println!("Database downloaded!");
            // std::fs::rename(get_config_dir().unwrap().join("bible_txt"), get_config_dir().unwrap().join("bible"));
        }
        Commands::PrintPlainVerse {
            book,
            chapter,
            verse,
        } => {
            let book = read_bible::match_contents_bible(book)?;
            let verse_text = bibjson::get_verse(book, chapter, verse)?;
            println!("{}", verse_text);
        }
        Commands::PrintChapter { book, chapter } => {
            let bookc = read_bible::match_contents_bible(book).unwrap();
            let contents = read_bible::fetch_bible_text(bookc.clone(), chapter).unwrap();
            println!("{}", contents);
        }
        Commands::GenerateVerse => {
            let _b = bibjson::random_verse().unwrap();
            println!("{}", _b);
        }, 
        Commands::GeneratePrayer => {
            let _p = prayergen::generate_prayer()?;
            println!("Prayer Title: {}\n", _p.title);
            println!("{}", _p.prayer_text);
        }
        _ => eprintln!("{} Not implemented!", "error".red()),
    }

    Ok(())
}
