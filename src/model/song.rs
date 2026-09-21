use crate::model::note::Note;

#[derive(Default)]
pub struct Song {
    pub notes: Vec<Note>,
    pub tokens: u64,
}
