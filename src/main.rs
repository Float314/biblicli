mod cli;
use clap::{Parser, Args};
use colorize::AnsiColor;
use crate::{cli::Commands, downloadbible::samarites_testament_download};
mod setup;
mod downloadbible;
mod confess_func;
mod read_bible;
mod info_license;
mod bible_enums;

fn main() {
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
       }
       Commands::License => {
           info_license::license_show();
       }
       _ => eprintln!("{} Not implemented!", "error".red()),
    }
}
