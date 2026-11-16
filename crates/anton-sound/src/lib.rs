//! The AntonSuite start-up tune.
//!
//! Every app plays the same three rising bell notes over a warm chord, so the
//! suite is recognisable by ear. The fourth note is the app's own: it is the
//! only thing that differs from one app to the next.
//!
//! The tunes are short recordings kept inside this crate (`tunes/*.pcm`), one
//! per app, played through the MuseScore General sound font (MIT licence,
//! `tunes/SOUND-FONT-LICENSE.md`): vibraphone and
//! glockenspiel over strings. `tools/make_tunes.py` makes them, and is where to
//! change the notes, the instruments or the sound font. The crate still needs
//! no other crates.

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

/// The sample rate of the stored recordings.
const STORED_RATE: f32 = 24_000.0;

impl App {
    /// This app's recording: 16-bit stereo, little-endian, at `STORED_RATE`,
    /// with its loudest moment at full scale.
    fn recording(self) -> &'static [u8] {
        match self {
            App::Cut => include_bytes!("../tunes/cut.pcm"),         // ends on B flat 5
            App::Record => include_bytes!("../tunes/record.pcm"),   // D6
            App::Photo => include_bytes!("../tunes/photo.pcm"),     // C6
            App::Docs => include_bytes!("../tunes/docs.pcm"),       // F5
            App::Slides => include_bytes!("../tunes/slides.pcm"),   // A flat 5
            App::Audio => include_bytes!("../tunes/audio.pcm"),     // F6
            App::Music => include_bytes!("../tunes/music.pcm"),     // C5
            App::Sheets => include_bytes!("../tunes/sheets.pcm"),   // D5
            App::Clean => include_bytes!("../tunes/clean.pcm"),     // G6
            App::Other => include_bytes!("../tunes/other.pcm"),     // E flat 6: home
        }
    }
}

/// The start-up tune for `app` at `rate` samples per second, as interleaved
/// stereo (`[left, right, left, right, ...]`), never louder than 0.8.
pub fn startup_jingle(rate: u32, app: App) -> Vec<f32> {
    let sr = rate.max(8000) as f32;
    let frames = (sr * SECONDS) as usize;
    let pcm = app.recording();
    let stored = pcm.len() / 4;
    // One stored sample, as -1.0..=1.0; silence outside the recording.
    let at = |frame: isize, side: usize| -> f32 {
        if frame < 0 || frame as usize >= stored {
            return 0.0;
        }
        let i = frame as usize * 4 + side * 2;
        i16::from_le_bytes([pcm[i], pcm[i + 1]]) as f32 / 32_767.0
    };

    let step = STORED_RATE / sr;
    let mut out = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let pos = i as f32 * step;
        let (base, f) = (pos.floor() as isize, pos.fract());
        for side in 0..2 {
            // A smooth curve through the four nearest stored samples
            // (Catmull-Rom), so playing at another rate does not dull the bells.
            let (a, b, c, d) = (at(base - 1, side), at(base, side), at(base + 1, side), at(base + 2, side));
            out.push(b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a))));
        }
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
            assert_eq!(app.recording().len(), (STORED_RATE * SECONDS) as usize * 4, "{app:?} recording length");
            for rate in [44_100, 48_000] {
                let s = startup_jingle(rate, app);
                assert_eq!(s.len(), (rate as f32 * SECONDS) as usize * 2);
                assert!(s.iter().all(|v| v.is_finite()));
                let peak = s.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
                assert!((peak - 0.8).abs() < 1e-3, "{app:?} peak {peak}");
            }
        }
    }

    #[test]
    fn ends_in_silence() {
        for app in ALL {
            let s = startup_jingle(44_100, app);
            assert!(s[s.len() - 200..].iter().all(|v| v.abs() < 0.002), "{app:?}");
        }
    }

    #[test]
    fn starts_at_once_and_is_not_quiet() {
        for app in ALL {
            let s = startup_jingle(48_000, app);
            let loud = |from: f32, to: f32| {
                let part = &s[(from * 48_000.0) as usize * 2..(to * 48_000.0) as usize * 2];
                (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt()
            };
            assert!(loud(0.0, 0.1) > 0.01, "{app:?} starts late");
            assert!(loud(0.4, 1.2) > 0.08, "{app:?} is quiet in the middle");
        }
    }

    #[test]
    fn apps_share_the_opening_and_differ_at_the_end() {
        // Each recording is brought to full scale on its own, so compare shape:
        // before the last note is struck (0.44 s) two tunes should match almost
        // exactly once scaled to each other; after it they should not.
        let (a, b) = (startup_jingle(48_000, App::Cut), startup_jingle(48_000, App::Docs));
        let alike = |from: f32, to: f32| {
            let (x, y) = (&a[(from * 48_000.0) as usize * 2..(to * 48_000.0) as usize * 2], &b[(from * 48_000.0) as usize * 2..(to * 48_000.0) as usize * 2]);
            let dot = |p: &[f32], q: &[f32]| p.iter().zip(q).map(|(u, v)| u * v).sum::<f32>();
            dot(x, y) / (dot(x, x) * dot(y, y)).sqrt()
        };
        assert!(alike(0.0, 0.4) > 0.995, "openings differ: {}", alike(0.0, 0.4));
        assert!(alike(0.6, 1.6) < 0.95, "endings match: {}", alike(0.6, 1.6));
    }
}
