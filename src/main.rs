use anyhow::Result;

use crate::client::jev::JevClient;
use crate::config::app_config::AppConfig;
use crate::svc::export::export;
use crate::svc::song::generate_song;

pub mod client;
pub mod config;
pub mod model;
pub mod svc;

pub const PIANO_STATE: &str = include_str!("states/piano.md");
pub const TOTAL_DURATION: u32 = 10 * 1000;

#[tokio::main]
async fn main() -> Result<()> {
    let config = AppConfig::from_env()?;
    let client = JevClient::new(config.jev_key);

    let song = generate_song(&client, TOTAL_DURATION).await?;

    export(&song)?;

    println!("New song generated in {} tokens", song.tokens);

    Ok(())
}
