//! Sound demo: synthesize a sine-wave WAV in pure Rust, schedule it with
//! `Scene::add_sound` and render a video with audio. Run:
//! `cargo run -p rnim --example sound_demo -- -pql`
//!
//! The mixed audio appears in the output MP4 (ffprobe shows an audio stream).

use rnim::prelude::*;
use rnim_core::error::{Result, RnimError};
use std::path::PathBuf;

/// Write a mono 16-bit PCM WAV with a `freq` Hz sine at 44100 Hz.
fn synth_sine_wav(path: &PathBuf, freq: f64, seconds: f64, volume: f64) -> Result<()> {
    let rate: u32 = 44100;
    let n = (rate as f64 * seconds) as usize;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / rate as f64;
        let v = (2.0 * std::f64::consts::PI * freq * t).sin() * volume;
        samples.push((v.clamp(-1.0, 1.0) * i16::MAX as f64) as i16);
    }
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in &samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, wav).map_err(RnimError::Io)
}

struct SoundDemo;

impl Construct for SoundDemo {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        let wav = PathBuf::from("media").join("sound_demo").join("tone.wav");
        synth_sine_wav(&wav, 440.0, 1.0, 0.4)?;
        let label = scene.add(
            Text::new("ding!", &TextOptions { font_size: 48.0, ..Default::default() }),
        );
        scene.play(Create::new(label))?;
        scene.add_sound(Sound::new(&wav.to_string_lossy())?, 0.5);
        scene.wait(1.5)?;
        scene.play(FadeOut::new(label))?;
        Ok(())
    }
}

rnim::main!(SoundDemo);
