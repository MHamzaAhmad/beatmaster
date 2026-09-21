use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub pitch: i32,
    pub duration: u32,
    pub velocity: i32,
}
