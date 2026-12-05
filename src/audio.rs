use crate::model::MechanicalSoundEvent;
use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, OutputStreamHandle};
use std::f32::consts::TAU;
use std::sync::Arc;

const SAMPLE_RATE: u32 = 44_100;

/// Procedural mechanical typewriter sound synthesizer backed by pre-rendered PCM buffers.
pub struct MechanicalAudio {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    pub enabled: bool,
    pub volume: f32,
    clack_variants: Vec<Arc<Vec<f32>>>,
    space_thud: Arc<Vec<f32>>,
    backspace_click: Arc<Vec<f32>>,
    carriage_return: Arc<Vec<f32>>,
    margin_bell: Arc<Vec<f32>>,
    variant_cursor: usize,
}

impl MechanicalAudio {
    /// Initializes audio output and synthesizes all typewriter mechanical samples once.
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };

        let clack_variants = (0..4)
            .map(|i| Arc::new(synthesize_key_clack(i)))
            .collect();

        Self {
            _stream: stream,
            handle,
            enabled: true,
            volume: 0.72,
            clack_variants,
            space_thud: Arc::new(synthesize_space_thud()),
            backspace_click: Arc::new(synthesize_backspace()),
            carriage_return: Arc::new(synthesize_carriage_return()),
            margin_bell: Arc::new(synthesize_margin_bell()),
            variant_cursor: 0,
        }
    }

    pub fn play(&mut self, event: MechanicalSoundEvent) {
        if !self.enabled {
            return;
        }
        let Some(handle) = &self.handle else {
            return;
        };

        let samples: Arc<Vec<f32>> = match event {
            MechanicalSoundEvent::KeyClack => {
                let idx = self.variant_cursor % self.clack_variants.len();
                self.variant_cursor = self.variant_cursor.wrapping_add(1);
                Arc::clone(&self.clack_variants[idx])
            }
            MechanicalSoundEvent::SpaceThud => Arc::clone(&self.space_thud),
            MechanicalSoundEvent::BackspaceClick => Arc::clone(&self.backspace_click),
            MechanicalSoundEvent::CarriageReturn => Arc::clone(&self.carriage_return),
            MechanicalSoundEvent::MarginBell => Arc::clone(&self.margin_bell),
        };

        let vol = self.volume.clamp(0.0, 1.0);
        let scaled: Vec<f32> = samples.iter().map(|s| s * vol).collect();
        let buffer = SamplesBuffer::new(1, SAMPLE_RATE, scaled);
        let _ = handle.play_raw(buffer);
    }
}

fn lcg_noise(state: &mut u64) -> f32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let bits = ((*state >> 32) as u32) as f32 / (u32::MAX as f32);
    bits * 2.0 - 1.0
}

/// Crisp typebar-on-rubber-platen impact + metallic linkage tick (~52 ms).
fn synthesize_key_clack(variant: usize) -> Vec<f32> {
    let duration_sec = 0.055;
    let len = (SAMPLE_RATE as f32 * duration_sec) as usize;
    let mut out = Vec::with_capacity(len);
    let mut seed = 0x9E37_79B9_7F4A_7C15u64 ^ ((variant as u64 + 1) * 0xBF58_476D_1CE4_E5B9);

    let body_freq = 210.0 + (variant as f32) * 28.0;
    let metal_freq = 2550.0 + (variant as f32) * 190.0;
    let mut lp = 0.0f32;

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE as f32;
        let noise = lcg_noise(&mut seed);
        lp += (noise - lp) * 0.42;

        // Sharp platen strike impulse at t=0 + subtle secondary rebound at t=14ms.
        let strike_env = (-t * 165.0).exp();
        let rebound_t = (t - 0.013).max(0.0);
        let rebound_env = if t >= 0.013 {
            (-rebound_t * 210.0).exp() * 0.35
        } else {
            0.0
        };

        let body_tone = (TAU * body_freq * t).sin() * (-t * 115.0).exp() * 0.55;
        let steel_ping = (TAU * metal_freq * t).sin() * (-t * 190.0).exp() * 0.16;
        let transient = lp * (strike_env * 0.85 + rebound_env);

        out.push((transient + body_tone + steel_ping).clamp(-0.95, 0.95) * 0.58);
    }
    out
}

/// Deeper hollow chassis thud of the wide spacebar (~68 ms).
fn synthesize_space_thud() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.070) as usize;
    let mut out = Vec::with_capacity(len);
    let mut seed = 0xD1B5_4A32_D192_ED03u64;
    let mut lp = 0.0f32;

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE as f32;
        let noise = lcg_noise(&mut seed);
        lp += (noise - lp) * 0.24;

        let thud = (TAU * 138.0 * t).sin() * (-t * 78.0).exp() * 0.72;
        let ratchet = (TAU * 1420.0 * t).sin() * (-t * 185.0).exp() * 0.12;
        let air = lp * (-t * 110.0).exp() * 0.45;
        out.push((thud + ratchet + air).clamp(-0.95, 0.95) * 0.62);
    }
    out
}

/// Short dry escapement ratchet click for Backspace (~40 ms).
fn synthesize_backspace() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.042) as usize;
    let mut out = Vec::with_capacity(len);
    let mut seed = 0x517C_C1B7_2722_0A95u64;

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE as f32;
        let noise = lcg_noise(&mut seed) * (-t * 230.0).exp() * 0.45;
        let click = (TAU * 1850.0 * t).sin() * (-t * 220.0).exp() * 0.35;
        let sub = (TAU * 320.0 * t).sin() * (-t * 140.0).exp() * 0.25;
        out.push((noise + click + sub).clamp(-0.9, 0.9) * 0.5);
    }
    out
}

/// Carriage return zip + line-feed ratchet clicks + left-stop thump (~230 ms).
fn synthesize_carriage_return() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.235) as usize;
    let mut out = Vec::with_capacity(len);
    let mut seed = 0xA076_1D64_78BD_642Fu64;
    let mut lp = 0.0f32;

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE as f32;
        let noise = lcg_noise(&mut seed);
        lp += (noise - lp) * 0.35;

        // Ratchet gear bursts in the first 160ms.
        let mut ratchet = 0.0f32;
        if t < 0.165 {
            let phase = (t * 68.0) % 1.0;
            let pulse = (-phase * 9.0).exp();
            ratchet = (lp * 0.35 + (TAU * 980.0 * t).sin() * 0.22) * pulse;
        }

        // Solid cast-iron carriage left-stop thump around t=175ms.
        let stop = if t >= 0.172 {
            let st = t - 0.172;
            ((TAU * 115.0 * st).sin() * 0.78 + lp * 0.42) * (-st * 82.0).exp()
        } else {
            0.0
        };

        out.push((ratchet * 0.65 + stop * 0.85).clamp(-0.95, 0.95) * 0.6);
    }
    out
}

/// Vintage brass margin bell chime (~460 ms).
fn synthesize_margin_bell() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.46) as usize;
    let mut out = Vec::with_capacity(len);

    for i in 0..len {
        let t = i as f32 / SAMPLE_RATE as f32;
        let strike = (-t * 180.0).exp() * 0.22;
        let p1 = (TAU * 1980.0 * t).sin() * (-t * 9.2).exp() * 0.52;
        let p2 = (TAU * 3972.0 * t).sin() * (-t * 14.5).exp() * 0.24;
        let p3 = (TAU * 5940.0 * t).sin() * (-t * 24.0).exp() * 0.11;
        out.push((strike + p1 + p2 + p3).clamp(-0.95, 0.95) * 0.52);
    }
    out
}
