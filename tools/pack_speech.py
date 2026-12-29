"""Speak every line of assets/script.txt offline, and pack the result for the game.

    nix-shell -p sherpa-onnx ffmpeg --run 'python3 -B tools/pack_speech.py MODEL_DIR'
    nix-shell -p ffmpeg --run 'python3 -B tools/pack_speech.py'      # nothing new to say

The voices are Kokoro (Apache 2.0), run on this computer by sherpa-onnx. MODEL_DIR
is the unpacked kokoro-multi-lang-v1_0 folder, see "kokoro" in assets/voices.json.

A take is the plain voice without any effect. Takes are kept in
assets/source/speech under a name made from the voice, the speed and the words, so
only lines that changed are spoken again. The effects (helmet radio, earpiece,
memory) are added when packing and can be adjusted without the voice model.

Writes assets/sfx/speech.bin in the format described in pack_sounds.py. A clip is
called after its section and the number of the line: talk_gate_0, talk_gate_1.
"""
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import pack_sounds as sounds

ROOT = Path(__file__).resolve().parents[1] / "assets"
TAKES = ROOT / "source" / "speech"

# Kokoro's speakers by number, in the order of its voices.bin.
SPEAKERS = """af_alloy af_aoede af_bella af_heart af_jessica af_kore af_nicole af_nova
af_river af_sarah af_sky am_adam am_echo am_eric am_fenrir am_liam am_michael am_onyx
am_puck am_santa bf_alice bf_emma bf_isabella bf_lily bm_daniel bm_fable bm_george
bm_lewis""".split()

# Treatment -> (stored rate, FFmpeg filters). "radio" is done by pack_sounds.py.
TREATMENTS = {
    # Somebody in the same room. Only rumble is removed, and loud words tamed.
    "room": (22050, "highpass=f=90,acompressor=threshold=0.12:ratio=3:attack=6:release=120"),
    # An earpiece: small and close.
    "ear": (22050, "highpass=f=260,lowpass=f=6500,"
                   "acompressor=threshold=0.06:ratio=5:attack=4:release=90,asoftclip=type=tanh:threshold=0.7"),
    # A memory. The echo is laid under the voice twice, once running backwards, so
    # that every word is preceded by its own shadow.
    "ghost": (22050, "asetrate=24000*0.965,aresample=24000,highpass=f=150,lowpass=f=7500,apad=pad_dur=1.1,"
                     "areverse,aecho=1:0.7:150|290:0.13|0.07,areverse,"
                     "aecho=1:0.75:190|370|560:0.2|0.13|0.08,tremolo=f=4.5:d=0.1"),
    # Loudspeakers in a hall.
    "hall": (22050, "highpass=f=330,lowpass=f=5200,apad=pad_dur=0.6,aecho=0.85:0.6:120|210:0.28|0.18"),
}


def read_script():
    """Yield (clip name, voice name, text) for every spoken line, and the voices."""
    voices, lines = {}, []
    section, cast, count = None, {}, 0
    for raw in (ROOT / "script.txt").read_text().splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or line.startswith("shows "):
            continue
        if line.startswith("voice "):
            name, setting = line[6:].split("=")
            speaker, speed, treatment = setting.split()
            voices[name.strip()] = speaker, float(speed), treatment
        elif line.startswith("["):
            section, cast, count = line[1:line.index("]")].replace(".", "_"), {}, 0
        elif line[1:4] == " = ":
            cast[line[0]] = line.split()[3]
        else:
            assert line[1:3] == ": ", raw
            lines.append((f"{section}_{count}", cast[line[0]], line[3:]))
            count += 1
    return voices, lines


def take(voices, voice, text):
    """File that holds the plain recording of a line."""
    speaker, speed, _ = voices[voice]
    return TAKES / (hashlib.sha256(f"{speaker} {speed} {text}".encode()).hexdigest()[:20] + ".flac")


def speak(model, speaker, speed, text, path):
    """Have Kokoro say one line and store it without loss."""
    with tempfile.TemporaryDirectory() as folder:
        wav = Path(folder) / "take.wav"
        done = subprocess.run(
            ["sherpa-onnx-offline-tts", f"--kokoro-model={model}/model.onnx", f"--kokoro-voices={model}/voices.bin",
             f"--kokoro-tokens={model}/tokens.txt", f"--kokoro-data-dir={model}/espeak-ng-data",
             f"--kokoro-lexicon={model}/lexicon-{'gb' if speaker[0] == 'b' else 'us'}-en.txt", "--num-threads=2",
             f"--sid={SPEAKERS.index(speaker)}", f"--speed={speed}", f"--output-filename={wav}", text],
            capture_output=True, text=True)
        if not wav.is_file():
            raise SystemExit(f"could not speak {text!r}:\n{done.stderr[-600:]}")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-map_metadata", "-1", "-fflags", "+bitexact",
                        str(path)], check=True)


def treat(path, treatment):
    """Apply an effect. Returns the stored rate and 16-bit samples."""
    if treatment == "radio":
        # pack_sounds looks files up by name, and accepts any folder it knows.
        sounds.find = lambda source: Path(source)
        return sounds.RADIO_RATE, sounds.quantize(sounds.radio(str(path)), sounds.RADIO_RATE)
    rate, chain = TREATMENTS[treatment]
    data = sounds.ffmpeg(["-i", str(path), "-af", chain, "-ar", str(rate)])
    if treatment != "ghost":
        data = data[sounds.onset(data, rate):]
    # Begin and end in silence. A voice cut off in the middle of a wave clicks.
    ramp = rate // 200
    data = [x * min(1., i / ramp, (len(data) - 1 - i) / (ramp * 6)) for i, x in enumerate(data)]
    return rate, sounds.quantize(data, rate)


def check_model(model):
    """The licence was looked up for exactly this file, so accept no other."""
    info = json.loads((ROOT / "voices.json").read_text())["kokoro"]
    if hashlib.sha256((model / "model.onnx").read_bytes()).hexdigest() != info["sha256"]:
        raise SystemExit("unexpected voice model")


def main(model):
    voices, lines = read_script()
    TAKES.mkdir(parents=True, exist_ok=True)
    files = {take(voices, voice, text): (voice, text) for _, voice, text in lines}
    new = [(path, *said) for path, said in files.items() if not path.is_file()]
    if new and model is None:
        raise SystemExit(f"{len(new)} new lines need MODEL_DIR, see the top of this file")
    if new:
        check_model(model)
    with ThreadPoolExecutor(8) as pool:
        jobs = [pool.submit(speak, model, *voices[voice][:2], text, path) for path, voice, text in new]
        for job in jobs:
            job.result()
    for old in set(TAKES.glob("*.flac")) - set(files):
        old.unlink()
    # Every clip is independent of the others.
    with ProcessPoolExecutor(12) as pool:
        packed = pool.map(treat, [take(voices, voice, text) for _, voice, text in lines],
                          [voices[voice][2] for _, voice, _ in lines])
        clips = dict(zip((name for name, _, _ in lines), packed))
    print(f"{len(new)} lines spoken, {sum(len(s) / r for r, s in clips.values()):.0f} seconds in all")
    sounds.write_bank(clips, ROOT / "sfx" / "speech.bin")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else None)
