//! The AntonSuite start-up tune, made from nothing but maths so it needs no
//! sound files and no other crates.
//!
//! Every app plays the same three rising bell notes over a warm chord, so the
//! suite is recognisable by ear. The fourth note is the app's own: it is the
//! only thing that differs from one app to the next.

/// Which app is starting. It picks the tune's last note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Cut,
    Record,
    Photo,
    Docs,
    Slides,
    Audio,
    Music,
    Sheets,
    Clean,
    /// Any other app: ends on the home note.
    Other,
}

/// How long the tune lasts, in seconds, including its fading tail.
pub const SECONDS: f32 = 2.8;

const TAU: f32 = std::f32::consts::TAU;

// The key is E flat major.
const BB4: f32 = 466.16;
const EB5: f32 = 622.25;
const G5: f32 = 783.99;

impl App {
    /// The app's own closing note.
    fn last_note(self) -> f32 {
        match self {
            App::Cut => 932.33,     // B flat 5: bright and open
            App::Record => 1174.66, // D6
            App::Photo => 1046.50,  // C6
            App::Docs => 698.46,    // F5
            App::Slides => 830.61,  // A flat 5
            App::Audio => 1396.91,  // F6
            App::Music => 523.25,   // C5: low and warm
            App::Sheets => 587.33,  // D5
            App::Clean => 1567.98,  // G6
            App::Other => 1244.51,  // E flat 6: home
        }
    }
}

/// One soft glass-bell note, `dt` seconds after it was struck.
fn bell(freq: f32, dt: f32) -> f32 {
    if dt < 0.0 {
        return 0.0;
    }
    let attack = (dt / 0.006).min(1.0);
    let body = (-dt * 3.2).exp();
    // A little frequency modulation gives the glassy strike, and dies away
    // fast so the note rings on as a pure tone.
    let strike = (TAU * freq * 2.0 * dt).sin() * 0.9 * (-dt * 9.0).exp();
    let tone = (TAU * freq * dt + strike).sin();
    let warmth = 0.22 * (TAU * freq * 0.5 * dt).sin() * (-dt * 4.0).exp();
    let air = 0.10 * (TAU * freq * 3.0 * dt).sin() * (-dt * 7.0).exp();
    (tone + warmth + air) * attack * body
}

/// A simple echo line that feeds back into itself, the building block of the
/// room sound.
struct Comb {
    buf: Vec<f32>,
    at: usize,
    feedback: f32,
    damp: f32,
    last: f32,
}

impl Comb {
    fn new(seconds: f32, rate: f32, feedback: f32) -> Self {
        Comb { buf: vec![0.0; ((seconds * rate) as usize).max(1)], at: 0, feedback, damp: 0.32, last: 0.0 }
    }
    fn step(&mut self, x: f32) -> f32 {
        let out = self.buf[self.at];
        // Each trip round loses a little treble, like a real room.
        self.last = out * (1.0 - self.damp) + self.last * self.damp;
        self.buf[self.at] = x + self.last * self.feedback;
        self.at = (self.at + 1) % self.buf.len();
        out
    }
}

/// A soft room around the dry sound, different on each side so it is wide.
fn room(dry: &[f32], rate: f32, side: usize) -> Vec<f32> {
    let spread = side as f32 * 0.0013;
    let mut combs: Vec<Comb> = [0.0297, 0.0371, 0.0411, 0.0437].iter().map(|s| Comb::new(s + spread, rate, 0.80)).collect();
    dry.iter().map(|&x| combs.iter_mut().map(|c| c.step(x)).sum::<f32>() * 0.25).collect()
}

/// The start-up tune for `app` at `rate` samples per second, as interleaved
/// stereo (`[left, right, left, right, ...]`), never louder than 0.8.
pub fn startup_jingle(rate: u32, app: App) -> Vec<f32> {
    let sr = rate.max(8000) as f32;
    let frames = (sr * SECONDS) as usize;
    // (when struck, pitch, loudness, left-right position)
    let notes = [(0.00, BB4, 0.30, -0.30), (0.13, EB5, 0.30, 0.10), (0.26, G5, 0.30, 0.30), (0.44, app.last_note(), 0.34, 0.0)];
    // The chord underneath: E flat with an added ninth.
    let pad = [(155.56, 0.15), (233.08, 0.12), (349.23, 0.08), (392.00, 0.10), (77.78, 0.16)];

    let (mut left, mut right) = (vec![0.0_f32; frames], vec![0.0_f32; frames]);
    for i in 0..frames {
        let t = i as f32 / sr;
        let (mut l, mut r) = (0.0_f32, 0.0_f32);
        for &(start, freq, amp, pan) in &notes {
            let v = bell(freq, t - start) * amp;
            l += v * ((1.0 - pan) * 0.5_f32).sqrt();
            r += v * ((1.0 + pan) * 0.5_f32).sqrt();
        }
        // The chord swells in under the notes and is at its fullest as the
        // app's own note lands.
        let swell = (t / 0.55).min(1.0).powi(2) * (-(t - 0.55).max(0.0) * 1.5).exp();
        for (k, &(freq, amp)) in pad.iter().enumerate() {
            let drift = 1.0 + 0.002 * (t * 1.3 + k as f32).sin();
            l += (TAU * freq * drift * t).sin() * amp * swell;
            r += (TAU * freq / drift * t + 0.5).sin() * amp * swell;
        }
        left[i] = l;
        right[i] = r;
    }

    let (wet_l, wet_r) = (room(&left, sr, 0), room(&right, sr, 1));
    let mut out = Vec::with_capacity(frames * 2);
    let fade_from = SECONDS - 0.45;
    for i in 0..frames {
        let t = i as f32 / sr;
        let fade = if t > fade_from { (1.0 - (t - fade_from) / 0.45).max(0.0).powi(2) } else { 1.0 };
        out.push((left[i] + wet_l[i] * 0.45) * fade);
        out.push((right[i] + wet_r[i] * 0.45) * fade);
    }
    // Bring the loudest moment to 0.8 so it is the same level in every app.
    let peak = out.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    if peak > 0.0 {
        let gain = 0.8 / peak;
        out.iter_mut().for_each(|v| *v *= gain);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [App; 10] = [App::Cut, App::Record, App::Photo, App::Docs, App::Slides, App::Audio, App::Music, App::Sheets, App::Clean, App::Other];

    #[test]
    fn right_length_and_level_for_every_app() {
        for app in ALL {
            let s = startup_jingle(48_000, app);
            assert_eq!(s.len(), (48_000.0 * SECONDS) as usize * 2);
            assert!(s.iter().all(|v| v.is_finite()));
            let peak = s.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            assert!((peak - 0.8).abs() < 1e-3, "{app:?} peak {peak}");
        }
    }

    #[test]
    fn ends_in_silence() {
        let s = startup_jingle(44_100, App::Cut);
        assert!(s[s.len() - 200..].iter().all(|v| v.abs() < 0.002));
    }

    #[test]
    fn apps_share_the_opening_and_differ_at_the_end() {
        let (a, b) = (startup_jingle(48_000, App::Cut), startup_jingle(48_000, App::Docs));
        // Normalising scales each tune a little differently, so compare shape.
        let early = |s: &[f32]| s[..(0.2 * 48_000.0) as usize * 2].iter().map(|v| v.signum()).collect::<Vec<_>>();
        assert_eq!(early(&a), early(&b));
        assert_ne!(a, b);
    }
}
