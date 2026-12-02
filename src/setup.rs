use std::io::BufWriter;

use inquire::{Select, Text};
use serde::{Serialize, Deserialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct UserDetails {
    first_name: String,
    last_name: String,
    religion: String,
}

pub fn ask_details() -> Result<UserDetails, Box<dyn std::error::Error>> {
    let first_nam = Text::new("What is your *First* name?").prompt()?;
    let last_nam = Text::new("What is your Last name?").prompt()?;
    let religion_lis = vec!["Christianity", "Judaism", "Samarite"];
    let mcq_rel = Select::new("What is your religion?", religion_lis).prompt()?;

    Ok(UserDetails {
        first_name: first_nam,
        last_name: last_nam,
        religion: mcq_rel.into(),
    })
}

pub fn store_details_in_file(udet: UserDetails) -> Result<(), Box<dyn std::error::Error>> {
    let fil = std::fs::File::create(dirs::config_dir().unwrap().join("user.json"))?;
    let writer = BufWriter::new(fil);

    serde_json::to_writer_pretty(writer, &udet)?;

    Ok(())
}
