"""Generate the spoken lines offline with Piper, a local text-to-speech program.

    nix-shell -p piper-tts ffmpeg --run 'python3 -B tools/pack_voices.py MODEL_DIR'

With `--new` behind it only lines without a take are spoken and nothing is overwritten.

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
    # What they call to each other when they fight and search as a team (src/teamwork.rs).
    # "Left" and "right" are those of whoever shouts, and he looks at the player. Three have a
    # higher number because the voice stumbled over their first wording.
    "left_0": ("norman", 0.8, "Go left! I've got this side!"),
    "left_1": ("john", 0.78, "Round the left! I'll keep them busy!"),
    "left_2": ("joe", 0.78, "Take the left! I'm holding here!"),
    "right_3": ("norman", 0.8, "Take the right side! I'm staying here!"),
    "right_1": ("john", 0.78, "Round the right! I'll keep them busy!"),
    "right_2": ("joe", 0.78, "Take the right! I'm holding here!"),
    "stairs_0": ("norman", 0.8, "Take the stairs! Come in from behind!"),
    "stairs_1": ("john", 0.78, "Use the stairs! I'm holding here!"),
    "stairs_2": ("joe", 0.78, "Go round by the stairs!"),
    "exit_0": ("norman", 0.84, "Covering the door."),
    "exit_1": ("john", 0.82, "I'm on the way out. Nobody gets past."),
    "exit_2": ("joe", 0.82, "Watching the exit!"),
    "push_0": ("norman", 0.82, "Moving up."),
    "push_1": ("john", 0.8, "Going in. Cover me!"),
    "push_2": ("joe", 0.8, "I'm moving up! Watch my side!"),
    "hold_0": ("norman", 0.92, "Hold. Hold."),
    "hold_1": ("john", 0.9, "In position. Wait for it."),
    "hold_2": ("joe", 0.9, "I'm there. On your word."),
    "go_3": ("norman", 0.76, "Move in, now!"),
    "go_1": ("john", 0.74, "Now! Move in!"),
    "go_2": ("joe", 0.74, "Go, go, go!"),
    "shifts_0": ("norman", 0.78, "They're moving!"),
    "shifts_1": ("john", 0.76, "On the move! Watch it!"),
    "shifts_2": ("joe", 0.76, "They're shifting! Stay with them!"),
    "alone_0": ("norman", 0.76, "I'm alone here! I need people!"),
    "alone_1": ("john", 0.74, "It's just me! Send somebody!"),
    "alone_2": ("joe", 0.74, "They got the others! I need help!"),
    "room_0": ("norman", 0.9, "You go in. I'll watch the door."),
    "room_1": ("john", 0.88, "I've got the door. Go ahead."),
    "room_2": ("joe", 0.88, "Check in there. I'll stay here."),
    "call_0": ("norman", 0.9, "Talk to me. You still there?"),
    "call_1": ("john", 0.88, "Everybody still with me?"),
    "call_2": ("joe", 0.88, "Hey. Say something."),
    "here_0": ("norman", 0.92, "Still here."),
    "here_1": ("john", 0.9, "Right here. Nothing yet."),
    "here_2": ("joe", 0.9, "Yeah. I'm here."),
    "silent_0": ("norman", 0.86, "No answer. Something's wrong."),
    "silent_1": ("john", 0.84, "He's not answering. I'm going over there."),
    "silent_2": ("joe", 0.84, "Hey! Answer me!"),
    "wake_5": ("norman", 0.86, "Come on, get back on your feet!"),
    "wake_1": ("john", 0.84, "He's breathing. Cover me."),
    "wake_2": ("joe", 0.84, "Come on. On your feet."),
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


def main(models, only_new):
    """Speak the lines in LINES and store each take under assets/source/voices."""
    check_models(models)
    dest = ROOT / "source" / "voices"
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for name, (voice, pace, line) in LINES.items():
            if only_new and (dest / (name + ".flac")).exists():
                continue
            wav = Path(tmp) / (name + ".wav")
            speak(voice, pace, line, wav, models)
            # FLAC is lossless and half the size. Metadata is stripped so that
            # an identical take always produces an identical file.
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-map_metadata", "-1",
                            "-fflags", "+bitexact", str(dest / (name + ".flac"))], check=True)
            print(name)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), "--new" in sys.argv[2:])
