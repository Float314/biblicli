mod cli;
use clap::{Parser, Args};
use colorize::AnsiColor;
use crate::{cli::Commands, downloadbible::{get_config_dir, samarites_testament_download}, read_bible::read_render};
mod setup;
mod downloadbible;
mod confess_func;
mod read_bible;
mod info_license;
mod bible_enums;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse();
    
    match args.command {
       Commands::Setup => {
           let _ = setup::ask_details();
       },
       Commands::DownloadTestament { testament_name } => {
           match testament_name {
               cli::Testaments::OldTestament => {
                    let _ = downloadbible::old_testament_download();
               }
               cli::Testaments::NewTestament => {
                    let _ = downloadbible::new_testament_download();
               },
               cli::Testaments::SamaritesBible => {
                    let _ = downloadbible::samarites_testament_download(); 
               }
           }
       }
       Commands::DownloadBible => {
           downloadbible::download_entire().unwrap();
       }
       Commands::Confess => {
           let _ = confess_func::confess();
       }
       Commands::Read { book_name, chapter } => {
           // read_bible::example_rtti();
           let book = read_bible::matchContents_bible(book_name).unwrap();
           let contents = read_bible::fetch_bible_text(book, chapter.unwrap()).unwrap();
           read_bible::read_render(contents).unwrap();
           
       }
       Commands::License => {
           info_license::license_show();
       }, 
       Commands::DownloadDatabase => {
           println!("Cloning remote repository of Data gh:Float314/biblicli-data.git");
           let repo = git2::Repository::clone(
               "https://github.com/Float314/biblicli-data.git",
               downloadbible::get_config_dir().unwrap()
            ).unwrap();
           println!("Database downloaded!");
           // std::fs::rename(get_config_dir().unwrap().join("bible_txt"), get_config_dir().unwrap().join("bible"));
       }
       _ => eprintln!("{} Not implemented!", "error".red()),
    }

    Ok(())
}
