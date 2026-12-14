#!/usr/bin/env python3
"""Changed-line coverage gate (quality standard section 2).

Lines a change adds or changes in src/**/*.rs and macros/**/*.rs need 85% line coverage. The lcov file comes from
`cargo llvm-cov --lcov --features postgresql`. lcov from llvm-cov carries no branch data here, so this is statement
(line) coverage only, as the standard allows where a tool gives no branch figure.

Excluded: test code (tests/ folders, tests.rs, *_test.rs, #[cfg(test)] modules) and globs in
docs/tdp/coverage-exclude.txt. Lines lcov has no record for (comments, braces) are not instrumentable and not
counted. A changed file that lcov does not mention at all fails closed: it was not built or not measured, so list it
in the exclude file with a reason if that is intended.
Passes, and says so, when no Rust file under src/ or macros/ changed.

Usage: changed-line-coverage.py --lcov lcov.info --base <ref> [--min 85] [--diff-file F]
       changed-line-coverage.py --self-test
"""
import argparse
import fnmatch
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
EXCLUDE_FILE = os.path.join(ROOT, "docs", "tdp", "coverage-exclude.txt")
DEFAULT_MIN = 85.0


def is_candidate(path):
    return path.endswith(".rs") and (path.startswith("src/") or path.startswith("macros/"))


def is_test_path(path):
    base = os.path.basename(path)
    return "/tests/" in "/" + path or base == "tests.rs" or base.endswith("_test.rs") or base.endswith("_tests.rs")


def parse_diff(diff_text):
    """{path: set of added/changed line numbers} from `git diff -U0` output."""
    out, path, lineno = {}, None, 0
    for raw in diff_text.splitlines():
        if raw.startswith("+++ "):
            p = raw[4:]
            path = None if p == "/dev/null" else (p[2:] if p.startswith("b/") else p)
        elif raw.startswith("@@"):
            m = re.search(r"\+(\d+)(?:,(\d+))?", raw)
            lineno = int(m.group(1)) if m else 0
        elif raw.startswith("+") and not raw.startswith("+++") and path:
            out.setdefault(path, set()).add(lineno)
            lineno += 1
    return out


def parse_lcov(text, root=ROOT):
    """{repo-relative path: {line: hit count}} from an lcov tracefile."""
    out, cur = {}, None
    for raw in text.splitlines():
        if raw.startswith("SF:"):
            p = raw[3:].strip()
            if os.path.isabs(p):
                p = os.path.relpath(p, root) if p.startswith(root.rstrip("/") + "/") else p
            cur = out.setdefault(p, {})
        elif raw.startswith("DA:") and cur is not None:
            parts = raw[3:].split(",")
            if len(parts) >= 2 and parts[0].isdigit() and parts[1].lstrip("-").isdigit():
                line, hits = int(parts[0]), int(parts[1])
                cur[line] = cur.get(line, 0) + max(hits, 0)
        elif raw.startswith("end_of_record"):
            cur = None
    return out


def test_module_lines(source):
    """Line numbers inside `#[cfg(test)] mod x { ... }` blocks. Naive brace matching: braces inside strings or
    comments in a test module can throw it off, which only ever widens or narrows the excluded test block."""
    lines = source.splitlines()
    excluded, i = set(), 0
    while i < len(lines):
        if re.match(r"\s*#\[cfg\(test\)\]", lines[i]):
            j = i + 1
            while j < len(lines) and not re.search(r"\bmod\s+\w+\s*\{", lines[j]) and j - i < 5:
                j += 1
            if j < len(lines) and re.search(r"\bmod\s+\w+\s*\{", lines[j]):
                depth, k = 0, j
                while k < len(lines):
                    depth += lines[k].count("{") - lines[k].count("}")
                    if depth <= 0 and k >= j:
                        break
                    k += 1
                excluded.update(range(i + 1, k + 2))
                i = k
        i += 1
    return excluded


def load_excludes(path=EXCLUDE_FILE):
    if not os.path.exists(path):
        return []
    pats = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.split("#", 1)[0].strip()
            if line:
                pats.append(line)
    return pats


def evaluate(changed, lcov, minimum, excludes, read_source):
    """Pure core. `changed`: {path: set(lines)}, `lcov`: parse_lcov result, `read_source(path)` returns text or ''.
    Returns (ok, message lines, (covered, total))."""
    msgs, covered, total = [], 0, 0
    candidates = sorted(p for p in changed if is_candidate(p))
    if not candidates:
        return True, ["no Rust file under src/ or macros/ changed: nothing to measure, passing"], (0, 0)
    ok = True
    for path in candidates:
        if is_test_path(path) or any(fnmatch.fnmatch(path, g) for g in excludes):
            msgs.append(f"skip {path} (test code or listed in docs/tdp/coverage-exclude.txt)")
            continue
        if path not in lcov:
            ok = False
            msgs.append(f"FAIL {path}: changed but absent from the lcov file (not built or not measured); "
                        "fix the build, or list it in docs/tdp/coverage-exclude.txt with a reason")
            continue
        in_tests = test_module_lines(read_source(path))
        counted = [ln for ln in sorted(changed[path]) if ln in lcov[path] and ln not in in_tests]
        hit = [ln for ln in counted if lcov[path][ln] > 0]
        covered += len(hit)
        total += len(counted)
        miss = [ln for ln in counted if lcov[path][ln] == 0]
        msgs.append(f"{path}: {len(hit)}/{len(counted)} changed executable lines covered"
                    + (f"; uncovered: {miss[:20]}" if miss else ""))
    if total == 0:
        msgs.append("no changed executable lines to measure (comments, tests or exclusions only): passing")
    else:
        pct = 100.0 * covered / total
        msgs.append(f"changed-line coverage {pct:.1f}% ({covered}/{total}), minimum {minimum:.0f}% (line coverage; no branch data)")
        if pct + 1e-9 < minimum:
            ok = False
    return ok, msgs, (covered, total)


def self_test():
    src = "fn a() {}\n" * 3
    diff = "--- a/src/x.rs\n+++ b/src/x.rs\n@@ -0,0 +10,10 @@\n" + "".join(f"+line {i}\n" for i in range(10))
    changed = parse_diff(diff)
    assert changed == {"src/x.rs": set(range(10, 20))}, changed

    def lcov_with(n_covered):
        rows = "".join(f"DA:{10 + i},{1 if i < n_covered else 0}\n" for i in range(10))
        return parse_lcov("TN:\nSF:src/x.rs\n" + rows + "end_of_record\n")
    read = lambda p: src
    results = []

    def check(name, got, want):
        results.append(got == want)
        print(("ok   " if got == want else "FAIL ") + name)

    ok, msgs, _ = evaluate(changed, lcov_with(8), 85, [], read)
    check("80% changed-line coverage is RED", ok, False)
    ok, msgs, _ = evaluate(changed, lcov_with(9), 85, [], read)
    check("90% changed-line coverage is GREEN", ok, True)
    ok, msgs, _ = evaluate(changed, lcov_with(10), 85, [], read)
    check("100% is GREEN", ok, True)
    ok, msgs, _ = evaluate({"README.md": {1}, "docs/x.rs": {1}}, {}, 85, [], read)
    check("no Rust file under src/ or macros/ passes vacuously, with a message", ok and "nothing to measure" in msgs[0], True)
    ok, _, _ = evaluate(changed, {}, 85, [], read)
    check("changed file absent from lcov is RED (fail closed)", ok, False)
    ok, _, _ = evaluate(changed, {}, 85, ["src/x.rs"], read)
    check("excluded file is skipped (GREEN)", ok, True)
    ok, _, _ = evaluate({"src/tests/t.rs": {1, 2}}, {}, 85, [], read)
    check("test file is skipped", ok, True)
    mod_src = "fn real() {}\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\n"
    ok, msgs, cov = evaluate({"src/m.rs": {1, 4}}, parse_lcov("SF:src/m.rs\nDA:1,1\nDA:4,0\nend_of_record\n"), 85, [], lambda p: mod_src)
    check("uncovered lines inside #[cfg(test)] mod are ignored", ok and cov == (1, 1), True)
    lc = parse_lcov("SF:" + ROOT + "/src/x.rs\nDA:10,1\nend_of_record\n")
    check("absolute lcov paths are made repo-relative", "src/x.rs" in lc, True)
    check("is_candidate src and macros only", (is_candidate("src/a.rs"), is_candidate("macros/src/a.rs"), is_candidate("build.rs"), is_candidate("src/a.py")), (True, True, False, False))
    bad = results.count(False)
    print("changed-line-coverage self-test: " + ("ok" if not bad else f"{bad} failure(s)"))
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--lcov")
    ap.add_argument("--base")
    ap.add_argument("--min", type=float, default=DEFAULT_MIN)
    ap.add_argument("--diff-file", help="use this `git diff -U0` output instead of running git")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.diff_file and subprocess.call([os.path.join(HERE, "is-sync-branch.sh")]) == 0:
        # An upstream sync merges upstream's commits, which are not ours to measure (adr/0001), the same exemption
        # scan-secrets.sh, run-semgrep.sh and scan-committed-pii.py already use.
        print("sync branch: upstream's commits are not measured (adr/0001)")
        return 0
    if not a.base and not a.diff_file:
        ap.error("--base (or --diff-file) is required")
    diff = open(a.diff_file, encoding="utf-8").read() if a.diff_file else subprocess.check_output(
        ["git", "diff", "-U0", "--no-color", "--diff-filter=AM", f"{a.base}...HEAD", "--", "src", "macros"], text=True, errors="replace")
    changed = parse_diff(diff)
    if not any(is_candidate(p) for p in changed):
        print(evaluate(changed, {}, a.min, [], lambda p: "")[1][0])
        return 0
    if not a.lcov or not os.path.exists(a.lcov):
        print("FAIL: Rust files changed but no lcov file was produced")
        return 1

    def read_source(p):
        try:
            return open(os.path.join(ROOT, p), encoding="utf-8", errors="replace").read()
        except OSError:
            return ""
    ok, msgs, _ = evaluate(changed, parse_lcov(open(a.lcov, encoding="utf-8").read()), a.min, load_excludes(), read_source)
    print("\n".join(msgs))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
