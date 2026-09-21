use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub midi: u8,
    #[serde(rename = "duration_ms")]
    pub duration: u32,
}
