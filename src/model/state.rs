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
    pub pitch: String,
    pub duration: String,
    pub velocity: String,
}

impl Default for Representation {
    fn default() -> Self {
        Self {
            pitch: "MIDI pitch number (0–127); middle C is 60; each +1 is semitone.".into(),
            duration: "Duration of this note in milliseconds.".into(),
            velocity: "MIDI attack velocity (1–127): how strongly the note is played. Higher means a stronger attack; perceived loudness depends on the instrument. Zero is excluded because MIDI note-on velocity 0 means note-off.".into(),
        }
    }
}
