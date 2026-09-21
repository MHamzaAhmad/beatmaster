use std::fs::{File, create_dir_all};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

use crate::model::song::Song;

pub fn export(song: &Song) -> Result<()> {
    // Load the SoundFont.
    let mut sf2 = File::open("soundfonts/GeneralUser-GS.sf2")?;
    let sound_font = Arc::new(SoundFont::new(&mut sf2)?);

    // Create the synthesizer.
    let settings = SynthesizerSettings::new(44100);
    let mut synthesizer = Synthesizer::new(&sound_font, &settings)?;

    create_dir_all("outputs")?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: settings.sample_rate as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(format!("outputs/song_{timestamp}.wav"), spec)?;

    for note in &song.notes {
        synthesizer.note_on(0, note.pitch, note.velocity);

        let frames = (note.duration as u64 * settings.sample_rate as u64 / 1000) as usize;
        let mut left = vec![0.0_f32; frames];
        let mut right = vec![0.0_f32; frames];
        synthesizer.render(&mut left, &mut right);

        for i in 0..frames {
            writer.write_sample((left[i].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
            writer.write_sample((right[i].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        }

        synthesizer.note_off(0, note.pitch);
    }

    // Let the final note fade out.
    let mut left = vec![0.0_f32; settings.sample_rate as usize * 2];
    let mut right = vec![0.0_f32; settings.sample_rate as usize * 2];
    synthesizer.render(&mut left, &mut right);

    for i in 0..left.len() {
        writer.write_sample((left[i].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        writer.write_sample((right[i].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
    }

    writer.finalize()?;
    Ok(())
}
