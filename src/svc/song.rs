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

        // println!("{}", serde_json::to_string_pretty(&response.answers)?);

        let note = note_from_response(
            &response,
            &pitch_options,
            &duration_options,
            &velocity_options,
        )?;
        covered_duration += note.duration;
        song.notes.push(note);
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn response() -> ChoiceResponse {
        serde_json::from_value(json!({
            "model": "jev-latest",
            "answers": {
                "pitch": {"type": "choice", "choice": "67", "confidence": 0.8, "probabilities": {}},
                "duration": {"type": "choice", "choice": "180", "confidence": 0.8, "probabilities": {}},
                "velocity": {"type": "choice", "choice": "83", "confidence": 0.8, "probabilities": {}}
            },
            "usage": {"input_tokens": 0, "output_tokens": 0}
        })).unwrap()
    }

    fn parse(response: &ChoiceResponse) -> Result<Note> {
        note_from_response(
            response,
            &get_pitch_options(),
            &get_duration_options(),
            &get_velocity_options(),
        )
    }

    #[test]
    fn generated_note_and_history_preserve_all_three_choices() {
        let note = parse(&response()).unwrap();
        let expected = json!({"pitch": 67, "duration": 180, "velocity": 83});
        assert_eq!(serde_json::to_value(&note).unwrap(), expected);
        let state = get_piano_state(&Song { notes: vec![note] });
        let state = serde_json::to_value(state).unwrap();
        assert_eq!(state["relevant_notes"][0], expected);
        assert!(state["representation"].get("pitch").is_some());
        assert!(state["representation"].get("velocity").is_some());
        assert!(state["representation"].get("midi").is_none());
    }

    #[test]
    fn every_choice_is_required_without_a_fallback() {
        for field in ["pitch", "duration", "velocity"] {
            let mut response = response();
            response.answers.remove(field);
            assert!(
                parse(&response)
                    .unwrap_err()
                    .to_string()
                    .contains(&format!("missing the {field} answer"))
            );
        }
    }

    #[test]
    fn choices_outside_the_offered_ranges_are_rejected() {
        for (field, value) in [
            ("pitch", "128"),
            ("duration", "0"),
            ("duration", "256"),
            ("velocity", "0"),
            ("velocity", "128"),
        ] {
            let mut response = response();
            response.answers.get_mut(field).unwrap().choice = value.into();
            assert!(
                parse(&response)
                    .unwrap_err()
                    .to_string()
                    .contains(&format!("{field} outside the provided options"))
            );
        }
    }
}
