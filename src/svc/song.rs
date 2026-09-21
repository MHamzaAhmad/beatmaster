use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::client::jev::{ChoiceQuestion, ChoiceRequest, JevClient};
use crate::model::note::Note;
use crate::model::song::Song;
use crate::svc::options::{get_duration_options, get_note_options};
use crate::svc::state::get_piano_state;

pub async fn generate_song(client: &JevClient, total_duration: u32) -> Result<Song> {
    let mut song = Song::default();
    let mut covered_duration = 0;

    let options = get_note_options();

    let duration_options = get_duration_options();

    while covered_duration < total_duration {
        println!("covered duration: {}", covered_duration);

        let state = get_piano_state(&song);

        let questions = BTreeMap::from([
            (
                "note".to_string(),
                ChoiceQuestion::new(
                    "Choose the MIDI pitch for the next single note, paired with the duration choice. \
                     Use the piano brain and relevant_notes (at most the last 10 notes, oldest first). \
                     Develop a melodic phrase through related motion, repetition, and variation; \
                     do not choose a pitch merely because it dominates the history. \
                     If at least two recent notes all have the same pitch, choose a different pitch \
                     that provides a musically related next step or harmonic destination. \
                     Otherwise develop the current figure without random leaps or mechanical alternation. \
                     Decide how to begin if history is empty. \
                     Each option describes possible musical uses, not a required key or default choice."
                        .to_string(),
                    options.clone(),
                ),
            ),
            (
                "duration".to_string(),
                ChoiceQuestion::new(
                    "Choose the duration for the same next single note, from 1 to 255 milliseconds. \
                     Notes are sequential; this duration advances song time before the following note. \
                     Use the piano brain and relevant_notes to develop a recognizable rhythm \
                     with meaningful shorter and longer units, not simply copy the last duration. \
                     If at least two recent notes all have equal durations, choose a different available \
                     duration related by subdivision or grouping to the established unit. \
                     Do not substitute tiny timing jitter or mechanical alternation for rhythmic development. \
                     Otherwise preserve and develop the rhythmic figure; decide the opening rhythm if history is empty. \
                     Each option describes timing relationships; tempo examples are conditional, not defaults."
                        .to_string(),
                    duration_options.clone(),
                ),
            ),
        ]);

        let request = ChoiceRequest::new(state, questions);

        let response = client.choice(&request).await?;

        // println!("{}", serde_json::to_string_pretty(&response.answers)?);

        let answer = response
            .answers
            .get("note")
            .context("Jev response is missing the note answer")?;

        ensure!(
            options.contains_key(&answer.choice),
            "Jev returned a pitch outside the provided options"
        );

        let midi = answer.choice.parse::<u8>().context("Invalid MIDI pitch")?;

        let duration_answer = response
            .answers
            .get("duration")
            .context("Jev response is missing the duration answer")?;
        ensure!(
            duration_options.contains_key(&duration_answer.choice),
            "Jev returned a duration outside the provided options"
        );
        let duration = duration_answer
            .choice
            .parse::<u32>()
            .context("Invalid note duration")?;

        song.notes.push(Note { midi, duration });
        covered_duration += duration;
    }

    Ok(song)
}
