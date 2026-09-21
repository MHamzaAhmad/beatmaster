use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AppConfig {
    pub jev_key: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        Ok(envy::prefixed("BM_").from_env()?)
    }
}
