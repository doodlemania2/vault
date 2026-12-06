#!/usr/bin/env python3
"""Gate over a Semgrep JSON report (quality standard section 4, SAST).

ERROR-severity findings block. WARNING and INFO are printed as advisory. The gate fails closed: a report that
scanned no file while Rust files were handed to Semgrep, or one that lists a fatal error, is a failure.

Usage: gate-semgrep.py report.json [changed-files.txt]
       gate-semgrep.py --self-test
"""
import json
import sys

BLOCKING = {"ERROR", "CRITICAL", "HIGH"}


def evaluate(report, changed_files):
    """Returns (ok, lines). `report` is Semgrep's --json output, `changed_files` the paths given to Semgrep."""
    lines, ok = [], True
    results = report.get("results", [])
    scanned = report.get("paths", {}).get("scanned", [])
    blocking = [r for r in results if str(r.get("extra", {}).get("severity", "")).upper() in BLOCKING]
    advisory = [r for r in results if r not in blocking]
    for r in blocking:
        lines.append(f"BLOCK {r['path']}:{r.get('start', {}).get('line', '?')} {r['check_id']}")
    for r in advisory:
        lines.append(f"advisory {r['path']}:{r.get('start', {}).get('line', '?')} {r['check_id']}")
    if blocking:
        ok = False
        lines.append(f"{len(blocking)} blocking finding(s) (ERROR severity)")
    fatal = [e for e in report.get("errors", []) if str(e.get("level", "")).lower() == "error"
             and e.get("type") not in ("PartialParsing", "Syntax error", "SyntaxError")]
    for e in fatal:
        lines.append(f"FATAL scanner error: {e.get('type')}: {str(e.get('message', ''))[:200]}")
    if fatal:
        ok = False
    rust = [f for f in changed_files if f.endswith(".rs")]
    if rust and not scanned:
        ok = False
        lines.append("report scanned zero files although Rust files changed: failing closed")
    lines.append(f"scanned {len(scanned)} file(s), {len(results)} finding(s)")
    return ok, lines


def self_test():
    def finding(sev):
        return {"check_id": "rule.x", "path": "src/a.rs", "start": {"line": 3}, "extra": {"severity": sev}}
    cases = [
        ("ERROR finding blocks", {"results": [finding("ERROR")], "paths": {"scanned": ["src/a.rs"]}}, ["src/a.rs"], False),
        ("WARNING only is advisory", {"results": [finding("WARNING")], "paths": {"scanned": ["src/a.rs"]}}, ["src/a.rs"], True),
        ("clean report passes", {"results": [], "paths": {"scanned": ["src/a.rs"]}}, ["src/a.rs"], True),
        ("zero scanned with Rust changed fails closed", {"results": [], "paths": {"scanned": []}}, ["src/a.rs"], False),
        ("zero scanned, docs only, passes", {"results": [], "paths": {"scanned": []}}, ["README.md"], True),
        ("fatal scanner error fails", {"results": [], "paths": {"scanned": ["a"]}, "errors": [{"level": "error", "type": "RuleParse", "message": "x"}]}, [], False),
    ]
    bad = 0
    for name, report, files, want in cases:
        ok, _ = evaluate(report, files)
        print(("ok   " if ok == want else "FAIL ") + name + (" (red as expected)" if not want else " (green as expected)"))
        bad += ok != want
    print("gate-semgrep self-test: " + ("ok" if not bad else f"{bad} failure(s)"))
    return 1 if bad else 0


def main(argv):
    if len(argv) > 1 and argv[1] == "--self-test":
        return self_test()
    if len(argv) < 2:
        print(__doc__)
        return 2
    with open(argv[1], encoding="utf-8") as f:
        report = json.load(f)
    changed = []
    if len(argv) > 2:
        with open(argv[2], encoding="utf-8") as f:
            changed = [line.strip() for line in f if line.strip()]
    ok, lines = evaluate(report, changed)
    print("\n".join(lines))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
