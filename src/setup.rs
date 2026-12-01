use colorize::AnsiColor;
use inquire::{Select, Text};
use inquire_derive::Selectable;

#[derive(Debug)]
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
