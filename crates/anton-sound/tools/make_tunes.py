"""Makes tunes/*.pcm, the recorded start-up tune of every AntonSuite app.

    python tools/make_tunes.py [path/to/sound-font.sf2]

Each tune is written as a small MIDI file, played by FluidSynth through a sound font (default: MuseScore
General, MIT licence, see tunes/SOUND-FONT-LICENSE.md), then trimmed to 2.8 s, faded out and stored as raw
16-bit stereo at 24 kHz with its loudest moment at full scale. Needs: mido, numpy, fluidsynth, ffmpeg.
To use another sound font, pass its path and run again; nothing else changes.
"""
import mido, numpy as np, subprocess, sys, os, tempfile, wave
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, "..", "tunes")
FONT = sys.argv[1] if len(sys.argv) > 1 else "D:/RetroVisualizer-build/soundfonts/MuseScore_General.sf2"
PLAYER = "D:/RetroVisualizer-build/tools/fluidsynth/fluidsynth-v2.6.2-win10-x64-cpp11/bin/fluidsynth.exe"
SECONDS, RATE, TPB, BPM = 2.8, 24000, 480, 120
# the app's own closing note (MIDI number); the first three notes are shared: B flat 4, E flat 5, G5
APPS = {"cut": 82, "record": 86, "photo": 84, "docs": 77, "slides": 80, "audio": 89, "music": 72, "sheets": 74, "clean": 91, "other": 87}

def midi(path, last):
    ev = []
    for ch, vel in ((0, 0), (1, -26)):                      # vibraphone, with a glockenspiel on top
        ev += [(0.00, ch, 70, 3.0, 96 + vel), (0.26, ch, 75, 3.0, 100 + vel), (0.52, ch, 79, 3.0, 104 + vel), (0.88, ch, last, 4.0, 112 + vel)]
    ev += [(0.3, 2, n, 4.6, 62) for n in (51, 58, 63, 67, 70)]  # strings: E flat chord
    mf = mido.MidiFile(ticks_per_beat=TPB); tr = mido.MidiTrack(); mf.tracks.append(tr)
    tr.append(mido.MetaMessage("set_tempo", tempo=mido.bpm2tempo(BPM), time=0))
    raw = []
    for ch, (prog, vol, rev) in {0: (11, 118, 70), 1: (9, 84, 80), 2: (48, 92, 60)}.items():
        raw += [(0, 0, mido.Message("program_change", channel=ch, program=prog)), (0, 0, mido.Message("control_change", channel=ch, control=7, value=vol)),
                (0, 0, mido.Message("control_change", channel=ch, control=91, value=rev))]
    for b, ch, n, ln, v in ev:
        raw.append((int(b * TPB), 2, mido.Message("note_on", channel=ch, note=n, velocity=v)))
        raw.append((int((b + ln) * TPB) - 1, 1, mido.Message("note_off", channel=ch, note=n, velocity=0)))
    raw.sort(key=lambda x: (x[0], x[1])); last_t = 0
    for t, _, m in raw:
        m.time = t - last_t; last_t = t; tr.append(m)
    tr.append(mido.MetaMessage("end_of_track", time=TPB * 2)); mf.save(path)

with tempfile.TemporaryDirectory() as tmp:
    for name, last in APPS.items(): midi(os.path.join(tmp, name + ".mid"), last)
    for name in APPS:
        subprocess.run([PLAYER, "-ni", "-q", "-g", "0.7", "-r", "48000", "-F", os.path.join(tmp, name + ".wav"), FONT, os.path.join(tmp, name + ".mid")],
                       check=True, stdout=subprocess.DEVNULL)
    for name in APPS:
        small = os.path.join(tmp, name + "_24.wav")
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", os.path.join(tmp, name + ".wav"), "-ar", str(RATE), "-ac", "2", "-t", str(SECONDS), small], check=True)
        with wave.open(small) as w: a = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float64).reshape(-1, 2)
        n = int(RATE * SECONDS); a = np.vstack([a, np.zeros((max(0, n - len(a)), 2))])[:n]
        t = np.arange(n) / RATE
        a *= np.where(t > SECONDS - 0.5, np.clip(1 - (t - (SECONDS - 0.5)) / 0.5, 0, 1) ** 2, 1.0)[:, None]
        a[-64:] = 0
        a *= 32767 / np.abs(a).max()
        np.round(a).astype("<i2").tofile(os.path.join(OUT, name + ".pcm"))
        print(name, os.path.getsize(os.path.join(OUT, name + ".pcm")))
