import difflib
import json
import os
import re
import sys
import unicodedata
from pathlib import Path

MODEL = os.environ.get("NOXGLOW_WHISPER_MODEL", "large-v3")
ALIGN_MODEL = os.environ.get("NOXGLOW_ALIGN_MODEL", "small")
RATE = 16000
HOP = RATE // 50
FRAME_S = HOP / RATE
SILENCE_FRAMES = 4
MIN_WORD_S = 0.15
WORD = re.compile(r"[^\w']+", re.UNICODE)
GOOD_MATCH = 0.45
WINDOW_MS = 4000.0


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


def installed(module):
    import importlib.util

    return importlib.util.find_spec(module) is not None


def precision():
    return "float16" if device() == "cuda" else "int8"


def clean(word):
    plain = (
        unicodedata.normalize("NFKD", word.lower()).encode("ascii", "ignore").decode()
    )
    return re.sub(r"[^a-z']", "", plain.replace("’", "'")).strip("'")


def line_window(lines, index):
    line = lines[index]
    start = line["start"] / 1000.0
    _, end = line_span(line, len(line["text"].split()))
    end = end / 1000.0
    if index + 1 < len(lines):
        end = max(end, lines[index + 1]["start"] / 1000.0)
    return max(0.0, start - 0.4), min(end + 0.3, start + 12.0)


def ctc_spans(model, tokenizer, aligner, clip, keys):
    import torch

    with torch.inference_mode():
        emission, _ = model(clip)
    emission = emission[0].cpu()
    ratio = clip.shape[1] / emission.shape[0] / RATE
    try:
        spans = aligner(emission, tokenizer(["*", *keys, "*"]))[1:-1]
    except RuntimeError:
        return []
    return [(span[0].start * ratio, span[-1].end * ratio) for span in spans]


def ctc_lines(vocals, lines):
    import torch
    from torchaudio.pipelines import MMS_FA

    stage("alinear")
    where = device()
    model = MMS_FA.get_model().to(where).eval()
    tokenizer = MMS_FA.get_tokenizer()
    aligner = MMS_FA.get_aligner()
    result = []
    for index, line in enumerate(lines):
        low, high = line_window(lines, index)
        clip = torch.from_numpy(vocals[int(low * RATE) : int(high * RATE)])[None].to(
            where
        )
        raw = line["text"].split()
        keys = [clean(word) for word in raw]
        usable = [key for key in keys if key]
        found = []
        if usable and clip.shape[1] > RATE // 4:
            found = ctc_spans(model, tokenizer, aligner, clip, usable)
        spans = iter(found)
        cursor = line["start"] / 1000.0
        timed = []
        for word, key in zip(raw, keys):
            span = next(spans, None) if key else None
            begin, finish = (low + span[0], low + span[1]) if span else (cursor, cursor)
            cursor = finish
            timed.append((word, begin, finish, 1.0 if span else 0.0))
        result.append(timed)
    return result


def language_of(model, vocals, lines, synced):
    start = int(max(0.0, lines[0]["start"] / 1000.0) * RATE) if synced else 0
    sample = vocals[start : start + 30 * RATE]
    if len(sample) < RATE:
        sample = vocals[: 30 * RATE]
    language, _, _ = model.detect_language(sample)
    return language


def as_tuples(words, offset):
    return [
        (word.word.strip(), word.start + offset, word.end + offset, word.probability)
        for word in words
        if word.word.strip()
    ]


def whisper_lines(vocals, lines, synced):
    import stable_whisper

    stage("alinear")
    model = stable_whisper.load_faster_whisper(
        ALIGN_MODEL, device=device(), compute_type=precision()
    )
    language = language_of(model, vocals, lines, synced)
    options = {
        "original_split": True,
        "verbose": None,
        "word_dur_factor": None,
        "max_word_dur": None,
    }
    text = "\n".join(line["text"] for line in lines)
    result = model.align(vocals, text, language=language, **options)
    if len(result.segments) != len(lines):
        return None
    return [as_tuples(segment.words, 0.0) for segment in result.segments]


def envelope(vocals):
    import numpy

    frames = len(vocals) // HOP
    power = (vocals[: frames * HOP].reshape(frames, HOP) ** 2).mean(1)
    level = numpy.sqrt(numpy.convolve(power, numpy.ones(3) / 3, "same"))
    return level, 0.12 * float(numpy.percentile(level, 95))


def onsets(level, floor):
    found = []
    for index in range(6, len(level) - 15):
        rising = level[index] > floor and (level[index - 5 : index] < floor).all()
        around = level[max(0, index - 8) : index + 8]
        ahead = level[index : index + 15]
        valley = (
            level[index] == around.min()
            and level[index] < 0.45 * ahead.max()
            and level[index + 3 : index + 15].min() > floor
        )
        if rising or valley:
            found.append(index * FRAME_S + (0.0 if rising else 2 * FRAME_S))
    return found


def voiced_share(level, floor, low, high):
    part = level[int(low / FRAME_S) : int(high / FRAME_S)]
    return float((part > floor).mean()) if len(part) else 0.0


def voiced_until(level, floor, moment, limit):
    index = int(moment / FRAME_S)
    stop = min(len(level), int(limit / FRAME_S))
    quiet = 0
    last = index
    while index < stop and quiet <= SILENCE_FRAMES:
        if level[index] > floor:
            last = index
            quiet = 0
        else:
            quiet += 1
        index += 1
    return min(limit, max(moment, (last + 1) * FRAME_S))


def hold_notes(aligned, starts, level, floor):
    for index, words in enumerate(aligned):
        if not words:
            continue
        for position in range(len(words) - 1):
            word, begin, finish, score = words[position]
            following = words[position + 1][1]
            words[position] = (
                word,
                begin,
                voiced_until(level, floor, finish, following),
                score,
            )
        following = next((later[0][1] for later in aligned[index + 1 :] if later), None)
        if index + 1 < len(starts):
            following = (
                starts[index + 1]
                if following is None
                else min(following, starts[index + 1])
            )
        word, begin, finish, score = words[-1]
        limit = (
            finish + 4.0 if following is None else min(following - 0.05, finish + 4.0)
        )
        words[-1] = (
            word,
            begin,
            voiced_until(level, floor, finish, max(finish, limit)),
            score,
        )


def located(words, start, level, floor):
    heard = [word for word in words if word[3] > 0]
    if len(heard) < max(1, len(words) // 2):
        return None
    first = heard[0][1]
    if (
        first - start > 2.0
        and voiced_share(level, floor, start + 0.3, first - 0.3) >= 0.75
    ):
        return None
    return first, max(word[2] for word in heard) - first


def place_words(lines, aligned, level, floor):
    marks = onsets(level, floor)
    starts = [line["start"] / 1000.0 for line in lines]
    for index, words in enumerate(aligned):
        found = located(words, starts[index], level, floor) if words else None
        if found is None:
            aligned[index] = []
            continue
        first, span = found
        earlier = [mark for mark in marks if first - 0.6 <= mark <= first]
        onset = max(earlier) if earlier else first
        if span / len(words) < MIN_WORD_S:
            aligned[index] = []
            if onset - starts[index] > 1.0:
                starts[index] = onset
            continue
        word, begin, finish, score = words[0]
        words[0] = (word, min(begin, onset), finish, score)
    return starts


def line_end(starts, lines, index):
    if index + 1 < len(starts):
        return starts[index + 1] * 1000.0 - 50.0
    return line_span(lines[index], len(lines[index]["text"].split()))[1]


def aligned_result(lines, aligned, minimum, starts=None):
    output = []
    scores = []
    instant = 0
    for index, (line, words) in enumerate(zip(lines, aligned)):
        timed = []
        for word, begin, finish, score in words:
            instant += finish - begin < 0.05
            scores.append(score)
            timed.append(
                {"startMs": begin * 1000.0, "endMs": finish * 1000.0, "text": word}
            )
        if not timed and starts is None:
            continue
        start = timed[0]["startMs"] if timed else starts[index] * 1000.0
        if starts is not None:
            start = min(start, starts[index] * 1000.0)
        end = timed[-1]["endMs"] if timed else line_end(starts, lines, index)
        output.append(
            {"startMs": start, "endMs": end, "text": line["text"], "words": timed}
        )
    total = max(1, len(scores))
    score = sum(scores) / total
    good = score >= minimum and instant / total <= 0.2 and len(output) == len(lines)
    return output, score, good


def aligned_lines(vocals, lines, synced):
    level, floor = envelope(vocals)
    if synced and installed("torchaudio"):
        aligned = ctc_lines(vocals, lines)
        raw = aligned_result(lines, aligned, 0.5)
        starts = place_words(lines, aligned, level, floor)
        hold_notes(aligned, starts, level, floor)
        return aligned_result(lines, aligned, 0.0, starts)[0], raw[1], raw[2]
    if installed("stable_whisper"):
        aligned = whisper_lines(vocals, lines, synced)
        if aligned is not None:
            raw = aligned_result(lines, aligned, 0.35)
            hold_notes(aligned, [], level, floor)
            return aligned_result(lines, aligned, 0.0)[0], raw[1], raw[2]
    return None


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
    found = aligned_lines(vocals, lines, synced)
    if found is not None:
        output, score, good = found
        emit(output, "ok" if good else "dudosa", score)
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
