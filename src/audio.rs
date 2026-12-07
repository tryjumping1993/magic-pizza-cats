use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};

const MASTER_GAIN_SCALE: f32 = 0.16;
const ATTACK_SECS: f32 = 0.01;
const MIN_EXP_GAIN: f32 = 0.001;
const TAIL_SECS: f32 = 0.02;
const MAX_ACTIVE_TONES: usize = 64;

/// Procedural sound effects ported directly from `kds_cards.js` (`playTones`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Play,
    Hit,
    Coin,
    Win,
    Lose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Triangle,
    Sawtooth,
}

#[derive(Debug, Clone, Copy)]
struct NoteSpec {
    waveform: Waveform,
    /// Starting frequency in Hz.
    f: f32,
    /// Optional linear pitch ramp target frequency in Hz over duration `d`.
    f2: Option<f32>,
    /// Start delay in seconds relative to trigger time.
    t: f32,
    /// Note duration in seconds.
    d: f32,
    /// Per-note gain multiplier (default 1.0).
    v: f32,
}

impl Sfx {
    const fn notes(self) -> &'static [NoteSpec] {
        match self {
            Sfx::Play => &[NoteSpec {
                waveform: Waveform::Triangle,
                f: 440.0,
                f2: Some(660.0),
                t: 0.0,
                d: 0.08,
                v: 1.0,
            }],
            Sfx::Hit => &[NoteSpec {
                waveform: Waveform::Sawtooth,
                f: 220.0,
                f2: Some(85.0),
                t: 0.0,
                d: 0.12,
                v: 1.15,
            }],
            Sfx::Coin => &[
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 988.0,
                    f2: None,
                    t: 0.0,
                    d: 0.06,
                    v: 1.0,
                },
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 1319.0,
                    f2: None,
                    t: 0.06,
                    d: 0.13,
                    v: 1.0,
                },
            ],
            Sfx::Win => &[
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 523.0,
                    f2: None,
                    t: 0.0,
                    d: 0.1,
                    v: 1.0,
                },
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 659.0,
                    f2: None,
                    t: 0.1,
                    d: 0.1,
                    v: 1.0,
                },
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 784.0,
                    f2: None,
                    t: 0.2,
                    d: 0.12,
                    v: 1.0,
                },
                NoteSpec {
                    waveform: Waveform::Triangle,
                    f: 1047.0,
                    f2: None,
                    t: 0.32,
                    d: 0.35,
                    v: 1.3,
                },
            ],
            Sfx::Lose => &[
                NoteSpec {
                    waveform: Waveform::Sawtooth,
                    f: 280.0,
                    f2: None,
                    t: 0.0,
                    d: 0.18,
                    v: 1.0,
                },
                NoteSpec {
                    waveform: Waveform::Sawtooth,
                    f: 210.0,
                    f2: None,
                    t: 0.2,
                    d: 0.3,
                    v: 1.0,
                },
            ],
        }
    }
}

#[derive(Debug, Clone)]
struct ActiveTone {
    waveform: Waveform,
    start_freq: f32,
    end_freq: Option<f32>,
    /// Seconds elapsed since trigger; negative while waiting for note start delay `t`.
    elapsed: f32,
    duration: f32,
    peak_gain: f32,
    phase: f32,
}

impl ActiveTone {
    fn from_spec(spec: NoteSpec, master_vol: f32) -> Self {
        Self {
            waveform: spec.waveform,
            start_freq: spec.f,
            end_freq: spec.f2,
            elapsed: -spec.t.max(0.0),
            duration: spec.d.max(0.001),
            peak_gain: (master_vol * spec.v).max(0.0),
            phase: 0.0,
        }
    }

    /// Advance by one frame (`dt = 1.0 / sample_rate`) and return the sample value.
    /// Returns `None` once the note (including its short tail) has finished.
    fn next_sample(&mut self, dt: f32) -> Option<f32> {
        let t = self.elapsed;
        self.elapsed += dt;

        if t < 0.0 {
            return Some(0.0);
        }

        let total_end = self.duration + TAIL_SECS;
        if t >= total_end {
            return None;
        }

        let freq = match self.end_freq {
            Some(f2) => {
                let frac = (t / self.duration).clamp(0.0, 1.0);
                self.start_freq + (f2 - self.start_freq) * frac
            }
            None => self.start_freq,
        };

        let osc = sample_waveform(self.waveform, self.phase);
        self.phase = (self.phase + freq * dt).rem_euclid(1.0);

        let gain = self.envelope_gain(t);
        Some(osc * gain)
    }

    fn envelope_gain(&self, t: f32) -> f32 {
        if self.peak_gain <= 0.0 {
            return 0.0;
        }

        let attack_end = ATTACK_SECS.min(self.duration);
        if t < attack_end {
            // 10ms linear attack from 0 to vol * v.
            let frac = if attack_end > 0.0 { t / attack_end } else { 1.0 };
            self.peak_gain * frac
        } else if t <= self.duration {
            // Exponential decay from peak down to 0.001 at t + d.
            let decay_len = (self.duration - attack_end).max(f32::EPSILON);
            let frac = ((t - attack_end) / decay_len).clamp(0.0, 1.0);
            if self.peak_gain <= MIN_EXP_GAIN {
                self.peak_gain * (1.0 - frac)
            } else {
                self.peak_gain * (MIN_EXP_GAIN / self.peak_gain).powf(frac)
            }
        } else {
            // Short 20ms tail matching WebAudio stop(start + t + d + 0.02), ramped to 0 to avoid clicks.
            let tail_frac = ((t - self.duration) / TAIL_SECS).clamp(0.0, 1.0);
            let tail_start = self.peak_gain.min(MIN_EXP_GAIN);
            tail_start * (1.0 - tail_frac)
        }
    }
}

#[inline]
fn sample_waveform(waveform: Waveform, phase: f32) -> f32 {
    match waveform {
        // WebAudio-equivalent triangle wave: 0 -> +1 at 0.25 -> -1 at 0.75 -> 0 at 1.0.
        Waveform::Triangle => {
            if phase < 0.25 {
                4.0 * phase
            } else if phase < 0.75 {
                2.0 - 4.0 * phase
            } else {
                4.0 * phase - 4.0
            }
        }
        // WebAudio-equivalent sawtooth wave: 0 -> +1 at 0.5, wraps to -1 -> 0 at 1.0.
        Waveform::Sawtooth => 2.0 * (phase + 0.5).fract() - 1.0,
    }
}

struct StreamSlot {
    attempted: bool,
    _stream: Option<Stream>,
}

/// Pure Rust procedural SFX synthesizer backed by `cpal`.
///
/// Lazily opens the default audio output device on first playback and falls back
/// silently if no audio output device is available (for example, in headless CI/tests).
pub struct AudioEngine {
    tones: Arc<Mutex<Vec<ActiveTone>>>,
    stream: Mutex<StreamSlot>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            tones: Arc::new(Mutex::new(Vec::new())),
            stream: Mutex::new(StreamSlot {
                attempted: false,
                _stream: None,
            }),
        }
    }

    /// Play a procedural sound effect if `enabled` is true.
    /// `volume` is clamped to `[0.0, 1.0]` and scaled by `0.16` to match WebAudio.
    pub fn play(&self, sfx: Sfx, enabled: bool, volume: f32) {
        if !enabled {
            return;
        }
        let clamped = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if clamped <= 0.0 {
            return;
        }

        if !self.ensure_stream() {
            return;
        }

        let master_vol = clamped * MASTER_GAIN_SCALE;
        if let Ok(mut guard) = self.tones.lock() {
            for &spec in sfx.notes() {
                if guard.len() >= MAX_ACTIVE_TONES {
                    guard.remove(0);
                }
                guard.push(ActiveTone::from_spec(spec, master_vol));
            }
        }
    }

    fn ensure_stream(&self) -> bool {
        let Ok(mut slot) = self.stream.lock() else {
            return false;
        };
        if !slot.attempted {
            slot.attempted = true;
            slot._stream = open_output_stream(Arc::clone(&self.tones));
        }
        slot._stream.is_some()
    }
}

fn open_output_stream(tones: Arc<Mutex<Vec<ActiveTone>>>) -> Option<Stream> {
    let host = cpal::default_host();
    let device = match host.default_output_device() {
        Some(dev) => dev,
        None => {
            log::warn!("AudioEngine: no default output audio device available");
            return None;
        }
    };

    let supported_config = match device.default_output_config() {
        Ok(cfg) => cfg,
        Err(err) => {
            log::warn!("AudioEngine: failed to query default output config: {err}");
            return None;
        }
    };

    let sample_format = supported_config.sample_format();
    let config: StreamConfig = supported_config.into();
    let sample_rate = config.sample_rate.max(1) as f32;
    let channels = usize::from(config.channels.max(1));

    let stream_res = match sample_format {
        SampleFormat::F32 => build_stream::<f32>(&device, config, tones, sample_rate, channels),
        SampleFormat::I16 => build_stream::<i16>(&device, config, tones, sample_rate, channels),
        SampleFormat::U16 => build_stream::<u16>(&device, config, tones, sample_rate, channels),
        SampleFormat::I32 => build_stream::<i32>(&device, config, tones, sample_rate, channels),
        SampleFormat::F64 => build_stream::<f64>(&device, config, tones, sample_rate, channels),
        other => {
            log::warn!("AudioEngine: unsupported output sample format {other:?}");
            return None;
        }
    };

    let stream = match stream_res {
        Ok(stream) => stream,
        Err(err) => {
            log::warn!("AudioEngine: failed to build output stream: {err}");
            return None;
        }
    };

    if let Err(err) = stream.play() {
        log::warn!("AudioEngine: failed to start output stream: {err}");
        return None;
    }

    Some(stream)
}

fn build_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    tones: Arc<Mutex<Vec<ActiveTone>>>,
    sample_rate: f32,
    channels: usize,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let dt = 1.0 / sample_rate;
    let err_fn = |err| {
        log::warn!("AudioEngine output stream error: {err}");
    };

    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            mix_buffer(data, channels, dt, &tones);
        },
        err_fn,
        None,
    )
}

fn mix_buffer<T>(data: &mut [T], channels: usize, dt: f32, tones: &Mutex<Vec<ActiveTone>>)
where
    T: Sample + FromSample<f32>,
{
    let Ok(mut active) = tones.lock() else {
        for sample in data.iter_mut() {
            *sample = T::EQUILIBRIUM;
        }
        return;
    };

    if active.is_empty() {
        for sample in data.iter_mut() {
            *sample = T::EQUILIBRIUM;
        }
        return;
    }

    for frame in data.chunks_mut(channels) {
        let mut mixed = 0.0_f32;
        let mut i = 0;
        while i < active.len() {
            match active[i].next_sample(dt) {
                Some(sample) => {
                    mixed += sample;
                    i += 1;
                }
                None => {
                    active.swap_remove(i);
                }
            }
        }
        let clamped = mixed.clamp(-1.0, 1.0);
        let converted = T::from_sample(clamped);
        for ch in frame.iter_mut() {
            *ch = converted;
        }
    }
}
