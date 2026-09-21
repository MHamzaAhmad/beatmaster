use serde::{Deserialize, Serialize};

use crate::model::note::Note;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct State {
    pub brain: String,
    pub representation: Representation,
    pub relevant_notes: Vec<Note>,
}

impl State {
    pub fn new(brain: String, relevant_notes: Vec<Note>) -> Self {
        Self {
            brain,
            representation: Representation::default(),
            relevant_notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Representation {
    pub midi: String,
    pub duration_ms: String,
}

impl Default for Representation {
    fn default() -> Self {
        Self {
            midi: "MIDI pitch number (0–127); middle C is 60; each +1 is semitone.".into(),
            duration_ms: "Duration of this note in milliseconds.".into(),
        }
    }
}
