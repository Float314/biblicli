// generate a prayer 
use std::fs; 
use dirs;
use colorize::AnsiColor;
use serde::{Serialize, Deserialize, Deserializer};
use rand::seq::{IndexedRandom, SliceRandom};
use crate::downloadbible;

#[derive(Serialize, Deserialize, Debug, Clone)] 
pub struct prayer_info {
    pub id: String, 
    #[serde(alias = "tilte", alias = "title")]
    pub title: String,
    #[serde(alias = "prayerText")]
    pub prayer_text: String,
    #[serde(alias = "prayerHTML")]
    pub prayer_html: String,
}

pub fn generate_prayer() 
    -> Result<prayer_info, Box<dyn std::error::Error>> 
{
   let prayer_json_path = dirs::config_dir().unwrap().join("prayer_db.json");
   match fs::exists(&prayer_json_path) {
       Ok(true) => {},
       Ok(false) => {
           println!("{} Prayer Database DNE on designated path. Downloading PrayerDB...", 
               "Warning!".yellow());
           let prayerdb_get = downloadbible::prayer_database_get()?;

           fs::write(&prayer_json_path, prayerdb_get)?;
       },
       Err(_) => {
           return Err("Prayer Database cant be accessed. Make sure you have correct permissions!".into());
       }
   };

   let prayers: Vec<prayer_info> = serde_json::from_str(fs::read_to_string(&prayer_json_path)?.as_str())?;
   let mut rng = rand::rng();
    let random_prayer = prayers.choose(&mut rng).ok_or("Failed to pick Prayer!")?;

    Ok(random_prayer.clone())
}
