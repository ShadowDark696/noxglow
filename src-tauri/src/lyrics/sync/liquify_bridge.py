import json
import subprocess
import sys
from pathlib import Path

from aligner import db, pipeline


def main():
    audio_path, lyrics_path, title, artist, duration = sys.argv[1:6]
    with open(lyrics_path, encoding="utf-8") as handle:
        lyrics_text = handle.read()
    prepared = {
        "version": {"status": "unknown"},
        "reference": None,
        "startOffsetSec": 0,
        "autoLyrics": False,
    }
    result = pipeline.run(
        audio_path,
        prepared,
        lyrics_text,
        lambda stage: print(f"stage:{stage}", flush=True),
    )
    lines = [
        {
            "startMs": line["startTimeMs"],
            "endMs": line["endTimeMs"],
            "text": line["words"],
            "words": [
                {
                    "startMs": token["startTimeMs"],
                    "endMs": token["endTimeMs"],
                    "text": token["text"],
                }
                for token in line["syllables"]
            ],
            "background": [
                {
                    "startMs": token["startTimeMs"],
                    "endMs": token["endTimeMs"],
                    "text": token["text"],
                }
                for token in line.get("backgroundTokens") or []
            ],
        }
        for line in result["lines"]
    ]
    quality = result["metadata"].get("quality") or {}
    result["metadata"].update(
        title=title,
        artist=artist,
        durationSec=float(duration) or None,
        spotifyTrackId=None,
    )
    if quality.get("verdict") != "dudosa":
        saved = db.save_track(result)
        print(f"saved:{saved}", flush=True)
        publisher = Path(pipeline.__file__).resolve().parents[1] / "publish.py"
        subprocess.Popen(
            [
                sys.executable,
                str(publisher),
                "--message",
                f"letras: {artist} - {title}",
            ],
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
    print(
        "result:"
        + json.dumps(
            {"lines": lines, "verdict": quality.get("verdict")}, ensure_ascii=False
        ),
        flush=True,
    )


main()
