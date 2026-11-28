import difflib
import json
import os
import re
import sys
from pathlib import Path

MODEL = os.environ.get("NOXGLOW_WHISPER_MODEL", "large-v3")
WORD = re.compile(r"[^\w']+", re.UNICODE)
GOOD_MATCH = 0.45


def gentle():
    try:
        import psutil
    except ImportError:
        return
    process = psutil.Process()
    windows = os.name == "nt"
    process.nice(psutil.BELOW_NORMAL_PRIORITY_CLASS if windows else 10)
    if hasattr(process, "ionice"):
        process.ionice(psutil.IOPRIO_VERYLOW if windows else psutil.IOPRIO_CLASS_IDLE)


def stage(name):
    print(f"stage:{name}", flush=True)


def norm(text):
    return WORD.sub("", text.lower().replace("’", "'")).strip("'")


def device():
    try:
        import torch

        return "cuda" if torch.cuda.is_available() else "cpu"
    except ImportError:
        return "cpu"


def separate(audio):
    stage("separar")
    import numpy
    import torch
    from demucs.apply import apply_model
    from demucs.pretrained import get_model
    from scipy.signal import resample_poly

    model = get_model("htdemucs")
    model.eval()
    mono = load_16k(audio)
    stereo = resample_poly(mono, model.samplerate, 16000).astype(numpy.float32)
    mix = torch.from_numpy(numpy.stack([stereo, stereo]))[None]
    scale = float(mix.abs().max()) or 1.0
    with torch.no_grad():
        parts = apply_model(
            model, mix / scale, device=device(), progress=False, split=True, overlap=0.1
        )
    vocals = parts[0, model.sources.index("vocals")].mean(dim=0).cpu().numpy() * scale
    return resample_poly(vocals, 16000, model.samplerate).astype(numpy.float32)


def load_16k(path):
    import wave

    import numpy
    from scipy.signal import resample_poly

    with wave.open(str(path), "rb") as handle:
        rate = handle.getframerate()
        channels = handle.getnchannels()
        width = handle.getsampwidth()
        raw = handle.readframes(handle.getnframes())
    kinds = {2: numpy.int16, 4: numpy.int32}
    if width not in kinds:
        raise RuntimeError(f"unsupported wav sample width {width}")
    samples = numpy.frombuffer(raw, dtype=kinds[width]).astype(numpy.float32)
    samples /= float(numpy.iinfo(kinds[width]).max)
    if channels > 1:
        samples = samples.reshape(-1, channels).mean(axis=1)
    if rate != 16000:
        samples = resample_poly(samples, 16000, rate).astype(numpy.float32)
    return samples


def transcribe(vocals, prompt):
    stage("transcribir")
    from faster_whisper import WhisperModel

    where = device()
    model = WhisperModel(
        MODEL, device=where, compute_type="float16" if where == "cuda" else "int8"
    )
    segments, _ = model.transcribe(
        vocals,
        word_timestamps=True,
        vad_filter=False,
        initial_prompt=prompt[:220],
        condition_on_previous_text=False,
    )
    heard = []
    for segment in segments:
        for word in segment.words or []:
            key = norm(word.word)
            if key:
                heard.append((key, word.start * 1000.0, word.end * 1000.0))
    return heard


def tokens(lines):
    flat = []
    for line_index, line in enumerate(lines):
        for word in line.split():
            flat.append(
                {
                    "line": line_index,
                    "text": word,
                    "key": norm(word),
                    "start": None,
                    "end": None,
                }
            )
    return flat


def match(flat, heard):
    stage("alinear")
    left = [item["key"] for item in flat]
    right = [item[0] for item in heard]
    matcher = difflib.SequenceMatcher(None, left, right, autojunk=False)
    matched = 0
    for block in matcher.get_matching_blocks():
        for offset in range(block.size):
            item = flat[block.a + offset]
            _, start, end = heard[block.b + offset]
            item["start"], item["end"] = start, end
            matched += 1
    for tag, a_start, a_end, b_start, b_end in matcher.get_opcodes():
        if tag != "replace" or a_end - a_start != b_end - b_start:
            continue
        for offset in range(a_end - a_start):
            item = flat[a_start + offset]
            ratio = difflib.SequenceMatcher(
                None, item["key"], heard[b_start + offset][0]
            ).ratio()
            if ratio >= 0.6:
                _, start, end = heard[b_start + offset]
                item["start"], item["end"] = start, end
                matched += 1
    return matched / max(1, len(flat))


def fill_gaps(flat):
    known = [index for index, item in enumerate(flat) if item["start"] is not None]
    if not known:
        return False
    for index, item in enumerate(flat):
        if item["start"] is not None:
            continue
        before = max((k for k in known if k < index), default=None)
        after = min((k for k in known if k > index), default=None)
        if before is None:
            anchor = flat[after]["start"]
            steps = after - index
            item["start"] = max(0.0, anchor - steps * 320.0)
        elif after is None:
            anchor = flat[before]["end"]
            steps = index - before
            item["start"] = anchor + (steps - 1) * 320.0
        else:
            low = flat[before]["end"]
            high = flat[after]["start"]
            span = after - before
            item["start"] = low + (high - low) * (index - before - 1) / max(1, span - 1)
        item["end"] = item["start"] + 280.0
    for index, item in enumerate(flat[:-1]):
        following = flat[index + 1]["start"]
        if item["end"] > following:
            item["end"] = max(item["start"] + 60.0, following)
    return True


def build(lines, flat):
    result = []
    for line_index, text in enumerate(lines):
        words = [item for item in flat if item["line"] == line_index]
        if not words:
            continue
        result.append(
            {
                "startMs": words[0]["start"],
                "endMs": words[-1]["end"],
                "text": text,
                "words": [
                    {"startMs": w["start"], "endMs": w["end"], "text": w["text"]}
                    for w in words
                ],
            }
        )
    return result


def main():
    gentle()
    audio, lyric_file = Path(sys.argv[1]), Path(sys.argv[2])
    lines = [
        line.strip()
        for line in lyric_file.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    heard = transcribe(separate(audio), " ".join(lines))
    flat = tokens(lines)
    ratio = match(flat, heard)
    if not fill_gaps(flat):
        raise RuntimeError("no lyric word was heard in the song")
    verdict = "ok" if ratio >= GOOD_MATCH else "dudosa"
    print(
        "result:"
        + json.dumps({"lines": build(lines, flat), "verdict": verdict, "ratio": ratio}),
        flush=True,
    )


if __name__ == "__main__":
    main()
