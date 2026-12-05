#!/usr/bin/env python3
"""Coverage floors with a ratchet (quality standard section 2).

The record is docs/tdp/coverage-floors.json. A floor is floor(measured) - 2 and only rises. Lowering it needs
Derek's explicit yes and a hand edit of the record; this script never lowers one.

  --check lcov.info   fails when measured line coverage is below a recorded floor. With a null floor it passes,
                      prints the measured number and the value --write would record. Also says when the record is
                      behind (measured - 2 is above the floor).
  --write lcov.info   records floor(measured) - 2, but never lowers an existing floor.
  --self-test         proves --check goes red below the floor and --write never lowers one.

Total line coverage here is the whole crate as llvm-cov sees it (upstream code included).
"""
import json
import math
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
FLOORS = os.path.join(HERE, "..", "..", "..", "docs", "tdp", "coverage-floors.json")


def measure(lcov_text):
    """Line coverage percent from LF/LH records, falling back to DA lines. None when nothing was instrumented."""
    lf = lh = da_total = da_hit = 0
    for raw in lcov_text.splitlines():
        if raw.startswith("LF:"):
            lf += int(raw[3:])
        elif raw.startswith("LH:"):
            lh += int(raw[3:])
        elif raw.startswith("DA:"):
            parts = raw[3:].split(",")
            da_total += 1
            da_hit += 1 if int(parts[1]) > 0 else 0
    if lf > 0:
        return 100.0 * lh / lf
    if da_total > 0:
        return 100.0 * da_hit / da_total
    return None


def candidate_floor(measured):
    return max(0, math.floor(measured) - 2)


def check(measured, floor):
    """Returns (ok, message)."""
    if measured is None:
        return False, "no instrumented lines in the lcov file: a green that measured nothing is a failure"
    cand = candidate_floor(measured)
    if floor is None:
        return True, (f"report-only: no floor recorded yet. Measured {measured:.2f}% line coverage; "
                      f"record {cand} with `coverage-floors.py --write <lcov>` (floor(measured) - 2).")
    if measured + 1e-9 < floor:
        return False, f"line coverage {measured:.2f}% is below the recorded floor {floor}%"
    note = f"; the record is behind, --write would raise it to {cand}" if cand > floor else ""
    return True, f"line coverage {measured:.2f}% meets the recorded floor {floor}%{note}"


def write(measured, floor):
    """Returns the floor to record: never lower than an existing one."""
    cand = candidate_floor(measured)
    return cand if floor is None else max(floor, cand)


def load(path=FLOORS):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def save(data, path=FLOORS):
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2)
        f.write("\n")


def self_test():
    bad = []

    def expect(name, got, want):
        if got != want:
            bad.append(name)
        print(("ok   " if got == want else "FAIL ") + name)
    lcov = lambda lf, lh: f"SF:src/a.rs\nDA:1,1\nLF:{lf}\nLH:{lh}\nend_of_record\n"
    expect("measure 83/100 = 83%", measure(lcov(100, 83)), 83.0)
    expect("no instrumented lines gives None", measure("TN:\n"), None)
    expect("null floor passes (report-only)", check(83.4, None)[0], True)
    expect("null floor message names the candidate 81", "record 81" in check(83.4, None)[1], True)
    expect("measured below a recorded floor is RED", check(70.0, 81)[0], False)
    expect("measured at or above the floor is GREEN", check(81.0, 81)[0], True)
    expect("nothing measured is RED", check(None, 81)[0], False)
    expect("write records floor(measured)-2", write(83.4, None), 81)
    expect("write never lowers a floor", write(70.0, 81), 81)
    expect("write raises a floor", write(90.9, 81), 88)
    expect("floor never negative", write(1.5, None), 0)
    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "floors.json")
        save({"total": {"lines": None}, "note": "n"}, path)
        data = load(path)
        data["total"]["lines"] = write(83.4, data["total"]["lines"])
        save(data, path)
        expect("file round trip keeps note and records 81", (load(path)["total"]["lines"], load(path)["note"]), (81, "n"))
    print("coverage-floors self-test: " + ("ok" if not bad else f"{len(bad)} failure(s)"))
    return 1 if bad else 0


def main(argv):
    if len(argv) >= 2 and argv[1] == "--self-test":
        return self_test()
    if len(argv) != 3 or argv[1] not in ("--check", "--write"):
        print(__doc__)
        return 2
    with open(argv[2], encoding="utf-8") as f:
        measured = measure(f.read())
    data = load()
    floor = data.get("total", {}).get("lines")
    if argv[1] == "--check":
        ok, msg = check(measured, floor)
        print(msg)
        return 0 if ok else 1
    if measured is None:
        print("nothing measured; refusing to write")
        return 1
    new = write(measured, floor)
    data.setdefault("total", {})["lines"] = new
    save(data)
    print(f"recorded total line floor {new}% (measured {measured:.2f}%)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
