use crate::utils::find_in_path;
use gtk::glib;
use std::f64::consts::TAU;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
const DURATION_SECONDS: f64 = 2.65;
const TOTAL_FRAMES: usize = (SAMPLE_RATE as f64 * DURATION_SECONDS) as usize;
const CHIME_FILE_NAME: &str = "startup_chime_v2.wav";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct ArpNote {
    start_sec: f64,
    freq_hz: f64,
    mod_ratio: f64,
    fm_index: f64,
    decay_rate: f64,
    gain: f64,
    pan: f64,
}

const ARPEGGIO: [ArpNote; 9] = [
    ArpNote {
        start_sec: 0.05,
        freq_hz: 174.614,
        mod_ratio: 2.0,
        fm_index: 1.5,
        decay_rate: 2.0,
        gain: 0.34,
        pan: -0.50,
    },
    ArpNote {
        start_sec: 0.15,
        freq_hz: 261.626,
        mod_ratio: 2.0,
        fm_index: 1.7,
        decay_rate: 2.2,
        gain: 0.30,
        pan: -0.34,
    },
    ArpNote {
        start_sec: 0.25,
        freq_hz: 329.628,
        mod_ratio: 3.0,
        fm_index: 1.6,
        decay_rate: 2.3,
        gain: 0.28,
        pan: -0.18,
    },
    ArpNote {
        start_sec: 0.35,
        freq_hz: 391.995,
        mod_ratio: 2.0,
        fm_index: 1.8,
        decay_rate: 2.4,
        gain: 0.27,
        pan: 0.0,
    },
    ArpNote {
        start_sec: 0.47,
        freq_hz: 440.000,
        mod_ratio: 2.0,
        fm_index: 2.0,
        decay_rate: 2.2,
        gain: 0.29,
        pan: 0.14,
    },
    ArpNote {
        start_sec: 0.62,
        freq_hz: 587.330,
        mod_ratio: 2.0,
        fm_index: 2.2,
        decay_rate: 1.85,
        gain: 0.32,
        pan: 0.28,
    },
    ArpNote {
        start_sec: 0.76,
        freq_hz: 739.989,
        mod_ratio: 2.0,
        fm_index: 2.1,
        decay_rate: 1.75,
        gain: 0.28,
        pan: 0.42,
    },
    ArpNote {
        start_sec: 0.90,
        freq_hz: 880.000,
        mod_ratio: 3.0,
        fm_index: 1.9,
        decay_rate: 1.6,
        gain: 0.26,
        pan: 0.54,
    },
    ArpNote {
        start_sec: 1.06,
        freq_hz: 1318.510,
        mod_ratio: 2.0,
        fm_index: 1.5,
        decay_rate: 1.4,
        gain: 0.20,
        pan: 0.28,
    },
];

struct ChimeFile {
    path: PathBuf,
    remove_on_drop: bool,
}

impl Drop for ChimeFile {
    fn drop(&mut self) {
        if self.remove_on_drop {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[derive(Clone, Default)]
pub struct ChimeHandle {
    cancelled: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

impl ChimeHandle {
    pub fn stop(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = self.child.lock()
            && let Some(mut child) = guard.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn play() -> ChimeHandle {
    let handle = ChimeHandle::default();
    let cancelled = Arc::clone(&handle.cancelled);
    let child_slot = Arc::clone(&handle.child);
    std::thread::spawn(move || {
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        let chime_file = match prepare_chime_wav() {
            Ok(file) => file,
            Err(error) => {
                eprintln!("Onca startup chime: couldn't prepare audio buffer: {error:#}");
                return;
            }
        };
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        play_with_fallback(&chime_file.path, &cancelled, &child_slot);
    });
    handle
}

fn play_with_fallback(
    wav_path: &Path,
    cancelled: &Arc<AtomicBool>,
    child_slot: &Arc<Mutex<Option<Child>>>,
) {
    let players: [(&str, &[&str]); 3] = [
        (
            "pw-play",
            &[
                "--latency",
                "30ms",
                "--media-type",
                "Audio",
                "--media-category",
                "Playback",
                "--media-role",
                "Music",
            ],
        ),
        (
            "paplay",
            &[
                "--client-name=Onca",
                "--stream-name=OncaStartupChime",
                "--volume=65536",
            ],
        ),
        ("aplay", &["-q"]),
    ];

    let mut attempted = 0usize;
    for (program, args) in players {
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        let Some(binary) = find_in_path(program) else {
            continue;
        };
        attempted += 1;
        let child = match Command::new(&binary)
            .args(args)
            .arg(wav_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                eprintln!(
                    "Onca startup chime: failed to launch {}: {error}",
                    binary.display()
                );
                continue;
            }
        };

        if let Ok(mut guard) = child_slot.lock() {
            if cancelled.load(Ordering::SeqCst) {
                let mut child = child;
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            *guard = Some(child);
        } else {
            let mut child = child;
            let _ = child.kill();
            let _ = child.wait();
            return;
        }

        let succeeded = wait_for_player(program, cancelled, child_slot);
        if succeeded || cancelled.load(Ordering::SeqCst) {
            return;
        }
    }

    if !cancelled.load(Ordering::SeqCst) {
        if attempted == 0 {
            eprintln!(
                "Onca startup chime: no audio playback utility found in PATH (tried pw-play, paplay, aplay)"
            );
        } else {
            eprintln!("Onca startup chime: all available audio playback utilities failed");
        }
    }
}

fn wait_for_player(
    program: &str,
    cancelled: &Arc<AtomicBool>,
    child_slot: &Arc<Mutex<Option<Child>>>,
) -> bool {
    loop {
        if cancelled.load(Ordering::SeqCst) {
            if let Ok(mut guard) = child_slot.lock()
                && let Some(mut child) = guard.take()
            {
                let _ = child.kill();
                let _ = child.wait();
            }
            return false;
        }

        let finished = match child_slot.lock() {
            Ok(mut guard) => match guard.as_mut() {
                Some(running) => match running.try_wait() {
                    Ok(Some(status)) => Some((status, guard.take())),
                    Ok(None) => None,
                    Err(error) => {
                        eprintln!("Onca startup chime: wait error for {program}: {error}");
                        guard.take();
                        return false;
                    }
                },
                None => return false,
            },
            Err(_) => return false,
        };

        if let Some((status, child)) = finished {
            if status.success() {
                return true;
            }
            if !cancelled.load(Ordering::SeqCst) {
                let mut stderr_text = String::new();
                if let Some(mut child) = child
                    && let Some(mut stderr) = child.stderr.take()
                {
                    let _ = stderr.read_to_string(&mut stderr_text);
                }
                let detail = stderr_text.trim();
                if detail.is_empty() {
                    eprintln!("Onca startup chime: {program} exited with {status}");
                } else {
                    eprintln!("Onca startup chime: {program} exited with {status}: {detail}");
                }
            }
            return false;
        }

        std::thread::sleep(Duration::from_millis(20));
    }
}

pub fn chime_cache_path() -> PathBuf {
    glib::user_cache_dir().join("onca").join(CHIME_FILE_NAME)
}

fn prepare_chime_wav() -> anyhow::Result<ChimeFile> {
    match ensure_cached_wav() {
        Ok(path) => Ok(ChimeFile {
            path,
            remove_on_drop: false,
        }),
        Err(cache_error) => {
            eprintln!(
                "Onca startup chime: cache write failed ({cache_error:#}), using temporary file"
            );
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "onca-startup-chime-{}-{id}.wav",
                std::process::id()
            ));
            fs::write(&path, render_wav())?;
            Ok(ChimeFile {
                path,
                remove_on_drop: true,
            })
        }
    }
}

pub fn ensure_cached_wav() -> anyhow::Result<PathBuf> {
    let path = chime_cache_path();
    let expected_bytes = (44 + TOTAL_FRAMES * usize::from(CHANNELS) * 2) as u64;
    if fs::metadata(&path).is_ok_and(|meta| meta.len() == expected_bytes) {
        return Ok(path);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let wav = render_wav();
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!("{CHIME_FILE_NAME}.{}.{id}.tmp", std::process::id()));
    let written = fs::write(&tmp, wav).and_then(|()| fs::rename(&tmp, &path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written?;
    Ok(path)
}

pub fn render_stereo_samples() -> Vec<(f32, f32)> {
    let sr = f64::from(SAMPLE_RATE);
    let mut dry_l = vec![0.0_f64; TOTAL_FRAMES];
    let mut dry_r = vec![0.0_f64; TOTAL_FRAMES];
    let mut shimmer_l = vec![0.0_f64; TOTAL_FRAMES];
    let mut shimmer_r = vec![0.0_f64; TOTAL_FRAMES];

    let mut sub_phase = 0.0_f64;
    for i in 0..TOTAL_FRAMES {
        let t = i as f64 / sr;
        let sub_freq = 55.0 + 92.0 * (-t * 5.0).exp();
        sub_phase += TAU * sub_freq / sr;
        let sub_attack = (t / 0.016).min(1.0);
        let sub_env = sub_attack * (-t * 2.25).exp();
        let sub =
            (sub_phase.sin() + 0.36 * (2.0 * sub_phase).sin() + 0.16 * (3.0 * sub_phase).sin())
                * sub_env
                * 0.42;
        dry_l[i] += sub;
        dry_r[i] += sub;

        let pad_attack = ((t - 0.45) / 0.30).clamp(0.0, 1.0);
        let pad_env = pad_attack * (-(t - 0.45).max(0.0) * 1.05).exp();
        let pad_l =
            ((TAU * 293.665 * t).sin() * 0.55 + (TAU * 440.0 * t).sin() * 0.45) * pad_env * 0.16;
        let pad_r =
            ((TAU * 369.994 * t).sin() * 0.55 + (TAU * 659.255 * t).sin() * 0.45) * pad_env * 0.16;
        dry_l[i] += pad_l;
        dry_r[i] += pad_r;
    }

    for note in ARPEGGIO {
        let start_idx = (note.start_sec * sr) as usize;
        let pan_angle = (note.pan + 1.0) * 0.25 * std::f64::consts::PI;
        let gain_l = pan_angle.cos();
        let gain_r = pan_angle.sin();
        for i in start_idx..TOTAL_FRAMES {
            let dt = (i - start_idx) as f64 / sr;
            let attack = (dt / 0.007).min(1.0);
            let env = attack * (-dt * note.decay_rate).exp();
            let mod_env = (-dt * (note.decay_rate * 2.6)).exp();
            let mod_wave = (TAU * note.freq_hz * note.mod_ratio * dt).sin();
            let carrier = (TAU * note.freq_hz * dt + note.fm_index * mod_env * mod_wave).sin();
            let body = (TAU * note.freq_hz * dt).sin() * 0.35;
            let sample = (carrier + body) * env * note.gain;
            dry_l[i] += sample * gain_l;
            dry_r[i] += sample * gain_r;

            let octave = (TAU * note.freq_hz * 2.0 * dt).sin() * env * note.gain * 0.38;
            shimmer_l[i] += octave * gain_r;
            shimmer_r[i] += octave * gain_l;
        }
    }

    let tap_delays_l = [1391usize, 1811, 2347, 3023];
    let tap_delays_r = [1487usize, 1933, 2503, 3187];
    let mut rev_l = vec![0.0_f64; TOTAL_FRAMES];
    let mut rev_r = vec![0.0_f64; TOTAL_FRAMES];

    for i in 0..TOTAL_FRAMES {
        let mut wet_l = 0.0;
        let mut wet_r = 0.0;
        for (tap_idx, (&dl, &dr)) in tap_delays_l.iter().zip(&tap_delays_r).enumerate() {
            let fb = 0.48 - tap_idx as f64 * 0.05;
            if i >= dl {
                wet_l += (dry_l[i - dl] + shimmer_l[i - dl] * 0.70 + rev_r[i - dl] * fb) * 0.25;
            }
            if i >= dr {
                wet_r += (dry_r[i - dr] + shimmer_r[i - dr] * 0.70 + rev_l[i - dr] * fb) * 0.25;
            }
        }
        rev_l[i] = wet_l;
        rev_r[i] = wet_r;
    }

    let mut out = Vec::with_capacity(TOTAL_FRAMES);
    let fade_in_samples = (0.004 * sr) as usize;
    let fade_out_samples = (0.18 * sr) as usize;
    let fade_out_start = TOTAL_FRAMES.saturating_sub(fade_out_samples);
    for i in 0..TOTAL_FRAMES {
        let head_fade = if i < fade_in_samples {
            i as f64 / fade_in_samples.max(1) as f64
        } else {
            1.0
        };
        let tail_fade = if i >= fade_out_start {
            let u = (i - fade_out_start) as f64 / fade_out_samples.max(1) as f64;
            (1.0 - u).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let env_trim = head_fade * tail_fade;
        let mixed_l = (dry_l[i] + rev_l[i] * 0.50) * env_trim;
        let mixed_r = (dry_r[i] + rev_r[i] * 0.50) * env_trim;
        let limited_l = ((mixed_l * 1.45).tanh() * 0.94) as f32;
        let limited_r = ((mixed_r * 1.45).tanh() * 0.94) as f32;
        out.push((limited_l, limited_r));
    }
    out
}

pub fn render_wav() -> Vec<u8> {
    let samples = render_stereo_samples();
    let data_bytes = (samples.len() * usize::from(CHANNELS) * 2) as u32;
    let byte_rate = SAMPLE_RATE * u32::from(CHANNELS) * 2;
    let block_align = CHANNELS * 2;

    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&CHANNELS.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    for (left, right) in samples {
        let l = (left.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let r = (right.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        wav.extend_from_slice(&l.to_le_bytes());
        wav.extend_from_slice(&r.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesizes_valid_bounded_audible_stereo_wav() {
        let samples = render_stereo_samples();
        assert_eq!(samples.len(), TOTAL_FRAMES);
        let peak = samples
            .iter()
            .fold(0.0_f32, |acc, &(l, r)| acc.max(l.abs()).max(r.abs()));
        let mean_sq = samples
            .iter()
            .map(|&(l, r)| f64::from(l) * f64::from(l) + f64::from(r) * f64::from(r))
            .sum::<f64>()
            / (samples.len() as f64 * 2.0);
        let rms = mean_sq.sqrt();
        assert!(peak > 0.75 && peak <= 0.98, "peak was {peak}");
        assert!(rms > 0.18 && rms < 0.55, "rms was {rms}");
        assert!(samples.iter().all(|&(l, r)| l.is_finite() && r.is_finite()));

        let wav = render_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + TOTAL_FRAMES * 4);
    }
}
