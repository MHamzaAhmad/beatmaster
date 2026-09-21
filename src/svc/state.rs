use crate::PIANO_STATE;
use crate::model::song::Song;
use crate::model::state::State;

pub fn get_piano_state(song: &Song) -> State {
    let start = song.notes.len().saturating_sub(10);

    State::new(PIANO_STATE.to_string(), song.notes[start..].to_vec())
}
