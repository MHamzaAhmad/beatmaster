"""Decode MIDI into inspectable evidence; this does not write musical interpretations.

Usage: python3 scripts/inspect_midi.py INDEX [INDEX ...]
Indices are zero-based rows in the MAESTRO CSV. Times are performance seconds.
Only the Python standard library is required.
"""
import argparse
import csv
import json
import struct
import sys
from collections import defaultdict, deque
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "maestro-v3.0.0"


def decode(path):
    data = path.read_bytes()
    assert data[:4] == b"MThd"
    size = int.from_bytes(data[4:8], "big")
    fmt, tracks, division = struct.unpack(">HHH", data[8:14])
    assert fmt in (0, 1) and not division & 0x8000
    pos, events = 8 + size, []
    for track in range(tracks):
        assert data[pos:pos + 4] == b"MTrk"
        end = pos + 8 + int.from_bytes(data[pos + 4:pos + 8], "big")
        pos += 8
        tick, running = 0, None

        def variable():
            nonlocal pos
            value = 0
            while True:
                byte = data[pos]
                pos += 1
                value = (value << 7) | (byte & 127)
                if byte < 128:
                    return value

        while pos < end:
            tick += variable()
            if data[pos] & 128:
                status = data[pos]
                pos += 1
                if status < 0xF0:
                    running = status
            else:
                assert running is not None
                status = running
            if status == 0xFF:
                kind = data[pos]
                pos += 1
                length = variable()
                payload = data[pos:pos + length]
                pos += length
                events.append((tick, track, len(events), "meta", kind, payload))
            elif status in (0xF0, 0xF7):
                length = variable()
                pos += length
                running = None
            else:
                assert status < 0xF0
                length = 1 if status >> 4 in (12, 13) else 2
                payload = list(data[pos:pos + length])
                pos += length
                events.append((tick, track, len(events), "channel", status, payload))
        assert pos == end
    tempo, last_tick, seconds = 500000, 0, 0.0
    active, notes, controls, metadata = defaultdict(deque), [], [], []
    unmatched = 0
    for tick, track, order, kind, status, payload in sorted(events):
        seconds += (tick - last_tick) * tempo / division / 1e6
        last_tick = tick
        if kind == "meta":
            if status == 0x51:
                tempo = int.from_bytes(payload, "big")
            if status in (0x51, 0x58, 0x59):
                metadata.append([round(seconds, 4), status, list(payload)])
            continue
        channel = status & 15
        command = status >> 4
        if command == 9 and payload[1]:
            active[channel, payload[0]].append((seconds, payload[1]))
        elif command == 8 or command == 9:
            queue = active[channel, payload[0]]
            if queue:
                start, velocity = queue.popleft()
                notes.append((start, seconds, payload[0], velocity, channel))
            else:
                unmatched += 1
        elif command == 11:
            controls.append((seconds, channel, *payload))
    unclosed = sum(map(len, active.values()))
    return sorted(notes), controls, metadata, {"unmatched_off": unmatched, "unclosed_on": unclosed}


def name(pitch):
    return ("C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B")[pitch % 12] + str(pitch // 12 - 1)


def groups(notes):
    result = []
    for note in notes:
        if not result or note[0] - result[-1][0][0] > .035:
            result.append([])
        result[-1].append(note)
    return result


def evidence(index):
    rows = list(csv.DictReader((DATA / "maestro-v3.0.0.csv").open()))
    row = rows[index]
    notes, controls, metadata, issues = decode(DATA / row["midi_filename"])
    onset_groups = groups(notes)
    duration = max(n[1] for n in notes)
    blocks = []
    for part in range(12):
        a, b = duration * part / 12, duration * (part + 1) / 12
        ns = [n for n in notes if a <= n[0] < b]
        gs = [g for g in onset_groups if a <= g[0][0] < b]
        blocks.append({"seconds": [round(a, 1), round(b, 1)], "notes": len(ns),
                       "pitch_range": [name(min(n[2] for n in ns)), name(max(n[2] for n in ns))] if ns else [],
                       "mean_velocity": round(sum(n[3] for n in ns) / len(ns), 1) if ns else None,
                       "mean_group_size": round(sum(map(len, gs)) / len(gs), 2) if gs else None})
    excerpts = []
    for fraction in (0, .2, .4, .6, .8, .98):
        selected = [g for g in onset_groups if g[0][0] >= duration * fraction][:24]
        excerpts.append({"at_fraction": fraction, "events": [
            [round(g[0][0], 3), " ".join(f"{name(n[2])}:{n[3]}/{n[1]-n[0]:.2f}" for n in g)] for g in selected]})
    return {"index": index, **row, "notes": len(notes), "note_end_seconds": round(duration, 3),
            "issues": issues, "meta": metadata, "controller_counts": {
                str(cc): sum(c[2] == cc for c in controls) for cc in sorted({c[2] for c in controls})},
            "blocks": blocks, "excerpts": excerpts}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("indices", type=int, nargs="+")
    parser.add_argument("--output", type=Path, help="Export summaries and complete note/controller evidence here")
    args = parser.parse_args()
    for index in args.indices:
        report = evidence(index)
        if args.output is None:
            print(json.dumps(report, ensure_ascii=False))
            continue
        args.output.mkdir(parents=True, exist_ok=True)
        notes, controls, metadata, issues = decode(DATA / report["midi_filename"])
        report["evidence_format"] = {
            "notes": "[onset_seconds, key_release_seconds, MIDI_pitch, velocity, channel]",
            "controllers": "[seconds, channel, controller_number, value]",
            "grouping": "onsets within 35 ms of the first onset; not chord or voice labels",
            "pitch_spelling": "display names are fixed enharmonic conveniences, not score spellings",
        }
        report["all_notes"] = [[round(a, 6), round(b, 6), p, v, c] for a, b, p, v, c in notes]
        report["all_controllers"] = [[round(t, 6), ch, cc, value] for t, ch, cc, value in controls]
        (args.output / f"{index:04d}.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
        lines = [f"# Metadata row {index}: {report['canonical_title']}",
                 "Complete grouped onset sequence. Times in seconds; MIDI pitches, C4=60.",
                 "35 ms grouping is an inspection aid, not a chord/voice assignment.", ""]
        onset_groups = groups(notes)
        for start in range(0, int(max(n[1] for n in notes)) + 1, 5):
            events = [f"{g[0][0]:.3f}:" + ",".join(str(n[2]) for n in g)
                      for g in onset_groups if start <= g[0][0] < start + 5]
            lines.append(" | ".join(events))
        (args.output / f"{index:04d}-onsets.txt").write_text("\n".join(lines) + "\n")
        print(f"Exported {index}: {len(notes)} notes; issues={issues}")
