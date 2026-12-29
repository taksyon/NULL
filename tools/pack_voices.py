"""Generate the spoken lines offline with Piper, a local text-to-speech program.

    nix-shell -p piper-tts ffmpeg --run 'python3 -B tools/pack_voices.py MODEL_DIR'

Where this fits in the sound pipeline:

    pack_voices.py   text        -> assets/source/voices/*.flac  (this file, rarely run)
    fetch_assets.py  URLs        -> assets/source/...            (CC0 recordings)
    pack_sounds.py   both above  -> assets/sfx/bank.bin          (what the game embeds)

The takes saved here are clean studio speech. The helmet-radio treatment is
added later by pack_sounds.py, so the filter can be retuned without needing the
voice models again. MODEL_DIR holds the Piper models named in assets/voices.json.
"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1] / "assets"

# clip name -> (Piper voice, length scale, line).
# The length scale stretches phonemes: 1.0 is the voice's natural pace and
# smaller is faster, so shouted lines sit near 0.75 and calm reports near 0.95.
# Names end in a variant number because the mixer picks between variants, and
# each variant uses a different speaker so a squad doesn't sound like one man.
LINES = {
    "curious_0": ("norman", 0.92, "Hm? What was that?"),
    "curious_1": ("john", 0.88, "Did you hear something?"),
    "curious_2": ("joe", 0.9, "Thought I saw movement."),
    "investigate_0": ("norman", 0.9, "Checking it out."),
    "investigate_1": ("john", 0.86, "Moving to investigate."),
    "investigate_2": ("joe", 0.88, "Something's off. Taking a look."),
    "spotted_0": ("norman", 0.78, "Contact front! Engaging!"),
    "spotted_1": ("john", 0.76, "There! Open fire!"),
    "spotted_2": ("joe", 0.76, "Intruder! Weapons free!"),
    "lost_0": ("norman", 0.86, "Lost visual."),
    "lost_1": ("john", 0.86, "Where did they go?"),
    "lost_2": ("joe", 0.86, "Target's gone. They just vanished."),
    "search_0": ("norman", 0.84, "Fan out. Check the ledges."),
    "search_1": ("john", 0.84, "Search the area. Look up."),
    "search_2": ("joe", 0.84, "They can't have gone far."),
    "allclear_0": ("norman", 0.94, "All clear. Resuming patrol."),
    "allclear_1": ("john", 0.94, "Nothing here. Back to post."),
    "allclear_2": ("joe", 0.94, "False alarm. Stand down."),
    "bodyfound_0": ("norman", 0.84, "We have a man down. Get over here!"),
    "bodyfound_1": ("john", 0.8, "We have a body here! Raise the alarm!"),
    "bodyfound_2": ("joe", 0.82, "Somebody got to him. Stay sharp."),
    "missing_0": ("norman", 0.92, "Unit four, respond. Unit four?"),
    "missing_1": ("john", 0.9, "This post is empty. That's not right."),
    "missing_2": ("joe", 0.9, "Where's my relief? He should be here."),
    "powerout_0": ("norman", 0.86, "Power's out. Check the breakers."),
    "powerout_1": ("john", 0.86, "Lights are down. Get a technician."),
    "powerout_2": ("joe", 0.86, "We just lost the lights. Stay close."),
    "report_0": ("norman", 0.96, "Sector nine. Nothing to report."),
    "report_1": ("john", 0.96, "Control, north side. All quiet."),
    "report_2": ("joe", 0.96, "Checking in. No change here."),
    # A civilian cry for help. The other scream variants are recordings.
    "scream_1": ("kristin", 0.72, "Somebody help! Security!"),
    # Corporate public address, played now and then as indoor ambience.
    "pa_0": ("kristin", 1.12, "Voss Neural Systems. Your memories are safe with us."),
    "pa_1": ("kristin", 1.12, "Reminder. Unlicensed recollection is theft."),
    "pa_2": ("kristin", 1.12, "All consciousness transfers are final."),
    "pa_3": ("kristin", 1.12, "Curfew is in effect in sector nine. Please remain indoors."),
}


def check_models(models):
    """Stop early if a voice model isn't the exact file whose licence we recorded."""
    voices = json.loads((ROOT / "voices.json").read_text())
    for name in {voice for voice, _, _ in LINES.values()}:
        info = voices[name]
        data = (models / f"en_US-{name}-medium.onnx").read_bytes()
        if hashlib.sha256(data).hexdigest() != info["sha256"]:
            raise SystemExit(f"{name}: unexpected voice model")


def speak(voice, pace, line, wav, models):
    """Run Piper once. It reads the line from stdin and writes a 22 kHz WAV."""
    subprocess.run(
        ["piper", "-m", str(models / f"en_US-{voice}-medium.onnx"),
         "--length-scale", str(pace), "-f", str(wav)],
        input=line, text=True, check=True, stderr=subprocess.DEVNULL)


def main(models):
    """Speak every line in LINES and store each take under assets/source/voices."""
    check_models(models)
    dest = ROOT / "source" / "voices"
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for name, (voice, pace, line) in LINES.items():
            wav = Path(tmp) / (name + ".wav")
            speak(voice, pace, line, wav, models)
            # FLAC is lossless and half the size. Metadata is stripped so that
            # an identical take always produces an identical file.
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-map_metadata", "-1",
                            "-fflags", "+bitexact", str(dest / (name + ".flac"))], check=True)
            print(name)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
