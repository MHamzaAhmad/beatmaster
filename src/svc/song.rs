use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::client::jev::{ChoiceQuestion, ChoiceRequest, ChoiceResponse, JevClient};
use crate::model::note::Note;
use crate::model::options::duration::get_duration_options;
use crate::model::options::pitch::get_pitch_options;
use crate::model::options::velocity::get_velocity_options;
use crate::model::song::Song;
use crate::svc::state::get_piano_state;

pub async fn generate_song(client: &JevClient, total_duration: u32) -> Result<Song> {
    let mut song = Song::default();
    let mut covered_duration = 0;

    let pitch_options = get_pitch_options();
    let duration_options = get_duration_options();
    let velocity_options = get_velocity_options();

    while covered_duration < total_duration {
        println!("covered duration: {}", covered_duration);

        let state = get_piano_state(&song);

        let questions = BTreeMap::from([
            (
                "pitch".to_string(),
                ChoiceQuestion::new(
                    "Choose the MIDI pitch for the next single note, alongside its duration and velocity. \
                     Use the piano brain and relevant_notes (at most the last 10 notes, oldest first). \
                     Develop a melodic phrase through related motion, repetition, and variation; \
                     do not choose a pitch merely because it dominates the history. \
                     If at least two recent notes all have the same pitch, choose a different pitch \
                     that provides a musically related next step or harmonic destination. \
                     Otherwise develop the current figure without random leaps or mechanical alternation. \
                     Decide how to begin if history is empty. \
                     Each option describes possible musical uses, not a required key or default choice."
                        .to_string(),
                    pitch_options.clone(),
                ),
            ),
            (
                "velocity".to_string(),
                ChoiceQuestion::new(
                    "Choose the MIDI attack velocity for the same next note, from 1 to 127. \
                     Use the piano brain and recent notes to shape emphasis and the dynamic contour. \
                     Strengthen a musical target or accent, ease a release, or maintain an established dynamic \
                     when appropriate. Do not change strength randomly or equate higher pitch with greater velocity. \
                     With empty history, decide the opening strength yourself. \
                     Option descriptions are relative guidance, not fixed loudness markings or defaults."
                        .to_string(),
                    velocity_options.clone(),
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

        let note = note_from_response(
            &response,
            &pitch_options,
            &duration_options,
            &velocity_options,
        )?;

        println!("{}", serde_json::to_string_pretty(&note)?);

        covered_duration += note.duration;
        song.notes.push(note);
        song.tokens += response.usage.input_tokens;
    }

    Ok(song)
}

fn note_from_response(
    response: &ChoiceResponse,
    pitch_options: &BTreeMap<String, String>,
    duration_options: &BTreeMap<String, String>,
    velocity_options: &BTreeMap<String, String>,
) -> Result<Note> {
    fn choice<'a>(
        response: &'a ChoiceResponse,
        field: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<&'a str> {
        let answer = response
            .answers
            .get(field)
            .with_context(|| format!("Jev response is missing the {field} answer"))?;
        ensure!(
            options.contains_key(&answer.choice),
            "Jev returned a {field} outside the provided options"
        );
        Ok(&answer.choice)
    }

    Ok(Note {
        pitch: choice(response, "pitch", pitch_options)?
            .parse()
            .context("Invalid MIDI pitch")?,
        duration: choice(response, "duration", duration_options)?
            .parse()
            .context("Invalid note duration")?,
        velocity: choice(response, "velocity", velocity_options)?
            .parse()
            .context("Invalid MIDI velocity")?,
    })
}
