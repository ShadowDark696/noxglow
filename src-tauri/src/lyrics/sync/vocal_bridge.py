import difflib
import json
import os
import re
import sys
from pathlib import Path

MODEL = os.environ.get("NOXGLOW_WHISPER_MODEL", "large-v3")
ALIGN_MODEL = os.environ.get("NOXGLOW_ALIGN_MODEL", "small")
RATE = 16000
WORD = re.compile(r"[^\w']+", re.UNICODE)
GOOD_MATCH = 0.45
WINDOW_MS = 4000.0
DRIFT_S = 1.0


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


def can_force():
    import importlib.util

    return importlib.util.find_spec("stable_whisper") is not None


def precision():
    return "float16" if device() == "cuda" else "int8"


def language_of(model, vocals, lines, synced):
    start = int(max(0.0, lines[0]["start"] / 1000.0) * RATE) if synced else 0
    sample = vocals[start : start + 30 * RATE]
    if len(sample) < RATE:
        sample = vocals[: 30 * RATE]
    language, _, _ = model.detect_language(sample)
    return language


def realign(model, vocals, line, language):
    start = line["start"] / 1000.0
    _, end = line_span(line, len(line["text"].split()))
    end = min(end / 1000.0, start + 10.0)
    low = max(0.0, start - 1.0)
    clip = vocals[int(low * RATE) : int((end + 1.0) * RATE)]
    local = model.align(
        clip, line["text"], language=language, original_split=True, verbose=None
    )
    return [(word, low) for segment in local.segments for word in segment.words]


def forced_lines(vocals, lines, synced):
    import stable_whisper

    stage("alinear")
    model = stable_whisper.load_faster_whisper(
        ALIGN_MODEL, device=device(), compute_type=precision()
    )
    language = language_of(model, vocals, lines, synced)
    text = "\n".join(line["text"] for line in lines)
    result = model.align(
        vocals, text, language=language, original_split=True, verbose=None
    )
    if len(result.segments) != len(lines):
        return None
    aligned = [[(word, 0.0) for word in segment.words] for segment in result.segments]
    if synced:
        for index, line in enumerate(lines):
            words = aligned[index]
            if not words or abs(words[0][0].start - line["start"] / 1000.0) <= DRIFT_S:
                continue
            local = realign(model, vocals, line, language)
            if len(local) == len(words):
                aligned[index] = local
    return aligned


def forced_result(lines, aligned):
    output = []
    probabilities = []
    instant = 0
    for line, words in zip(lines, aligned):
        timed = []
        for word, offset in words:
            label = word.word.strip()
            if not label:
                continue
            start = (word.start + offset) * 1000.0
            end = max(start, (word.end + offset) * 1000.0)
            instant += end - start < 1.0
            probabilities.append(word.probability)
            timed.append({"startMs": start, "endMs": end, "text": label})
        if timed:
            output.append(
                {
                    "startMs": timed[0]["startMs"],
                    "endMs": timed[-1]["endMs"],
                    "text": line["text"],
                    "words": timed,
                }
            )
    total = max(1, len(probabilities))
    score = sum(probabilities) / total
    good = score >= 0.35 and instant / total <= 0.15 and len(output) == len(lines)
    return output, ("ok" if good else "dudosa"), score


def read_lines(path):
    data = json.loads(path.read_text(encoding="utf-8"))
    lines = []
    for line in data.get("lines", []):
        words = line.get("text", "").strip()
        if words:
            lines.append(
                {"text": words, "start": line.get("startMs"), "end": line.get("endMs")}
            )
    synced = bool(data.get("synced")) and all(
        line["start"] is not None for line in lines
    )
    return lines, synced


def tokens(lines):
    flat = []
    for line_index, line in enumerate(lines):
        for word in line["text"].split():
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


def similar(left, right):
    return left == right or difflib.SequenceMatcher(None, left, right).ratio() >= 0.6


def line_span(line, count):
    start = line["start"]
    end = line["end"]
    if end is None or end <= start:
        end = start + 320.0 * count
    return start, end


def candidates(line, count, heard, cursor, synced):
    if synced:
        start, end = line_span(line, count)
        low, high = start - WINDOW_MS, end + WINDOW_MS
        return [
            index
            for index in range(cursor, len(heard))
            if low <= heard[index][1] <= high
        ]
    return list(range(cursor, min(len(heard), cursor + count * 3 + 12)))


def pair_words(words, keys):
    matcher = difflib.SequenceMatcher(
        None, [word["key"] for word in words], keys, autojunk=False
    )
    pairs = []
    for tag, a_start, a_end, b_start, _ in matcher.get_opcodes():
        if tag not in ("equal", "replace"):
            continue
        for offset in range(min(a_end - a_start, len(keys) - b_start)):
            left, right = words[a_start + offset]["key"], keys[b_start + offset]
            if tag == "equal" or similar(left, right):
                pairs.append((a_start + offset, b_start + offset))
    return pairs


def match(lines, flat, heard, synced):
    stage("alinear")
    matched = 0
    cursor = 0
    for line_index, line in enumerate(lines):
        words = [item for item in flat if item["line"] == line_index]
        pool = candidates(line, len(words), heard, cursor, synced) if words else []
        if not pool:
            continue
        pairs = pair_words(words, [heard[index][0] for index in pool])
        for word_index, pool_index in pairs:
            _, start, end = heard[pool[pool_index]]
            words[word_index]["start"], words[word_index]["end"] = start, end
        matched += len(pairs)
        if pairs:
            cursor = pool[pairs[-1][1]] + 1
    return matched / max(1, len(flat))


def spread(lines, flat):
    for line_index, line in enumerate(lines):
        words = [item for item in flat if item["line"] == line_index]
        if not words or any(word["start"] is not None for word in words):
            continue
        start, end = line_span(line, len(words))
        step = (end - start) / len(words)
        for position, word in enumerate(words):
            word["start"] = start + step * position
            word["end"] = word["start"] + step * 0.9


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
    for index in range(1, len(flat)):
        flat[index]["start"] = max(flat[index]["start"], flat[index - 1]["start"])
    for index, item in enumerate(flat[:-1]):
        following = flat[index + 1]["start"]
        if item["end"] > following:
            item["end"] = max(item["start"] + 60.0, following)
    return True


def build(lines, flat):
    result = []
    for line_index, line in enumerate(lines):
        words = [item for item in flat if item["line"] == line_index]
        if not words:
            continue
        result.append(
            {
                "startMs": words[0]["start"],
                "endMs": words[-1]["end"],
                "text": line["text"],
                "words": [
                    {"startMs": w["start"], "endMs": w["end"], "text": w["text"]}
                    for w in words
                ],
            }
        )
    return result


def emit(lines, verdict, ratio):
    print(
        "result:" + json.dumps({"lines": lines, "verdict": verdict, "ratio": ratio}),
        flush=True,
    )


def main():
    gentle()
    audio, lyric_file = Path(sys.argv[1]), Path(sys.argv[2])
    lines, synced = read_lines(lyric_file)
    vocals = separate(audio)
    if can_force():
        aligned = forced_lines(vocals, lines, synced)
        if aligned is not None:
            emit(*forced_result(lines, aligned))
            return
    prompt = " ".join(line["text"] for line in lines)
    heard = transcribe(vocals, prompt)
    flat = tokens(lines)
    ratio = match(lines, flat, heard, synced)
    if synced:
        spread(lines, flat)
    if not fill_gaps(flat):
        raise RuntimeError("no lyric word was heard in the song")
    emit(build(lines, flat), "ok" if ratio >= GOOD_MATCH else "dudosa", ratio)


if __name__ == "__main__":
    main()
