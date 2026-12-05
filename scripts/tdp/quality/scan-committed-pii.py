#!/usr/bin/env python3
"""PII scan over the lines OUR change adds (quality standard section 4).

Finds committed personal data: email addresses, phone numbers and private-key blocks. Only lines the change adds are
looked at (git diff -U0 <base>...HEAD), so upstream's existing content in a file we touch is not our finding.
Allowlist: docs/tdp/pii-scan-allowlist.json. Matches are masked in the output.

Usage: scan-committed-pii.py [base-ref]      (default: scripts/tdp/quality/resolve-base.sh)
       scan-committed-pii.py --self-test     (no git, no network)
Exit: 0 clean, 1 findings, 2 usage or tool error.
"""
import fnmatch
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ALLOWLIST = os.path.join(ROOT, "docs", "tdp", "pii-scan-allowlist.json")

EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+")
# North American (3-3-4 with separators or parentheses) and international (+CC ...) numbers.
PHONE_NA = re.compile(r"(?<![\w.])(?:\+?1[ .-])?(?:\(\d{3}\)\s?|\d{3}[ .-])\d{3}[ .-]\d{4}(?![\w.])")
PHONE_INTL = re.compile(r"(?<![\w.])\+(?!1[ .-])\d{1,3}[ .-]?\d{2,4}(?:[ .-]\d{2,4}){2,3}(?![\w.])")
PRIVATE_KEY = re.compile(r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----")
FICTIONAL_555 = re.compile(r"555[ .-]01\d\d")  # 555-0100..0199 are reserved for fiction


def load_allowlist(path=ALLOWLIST):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    return {
        "domains": [d.lower() for d in data.get("emailDomains", [])],
        "roles": [r.lower() for r in data.get("thedoodleprojectRoleLocalParts", [])],
        "emails": [e.lower() for e in data.get("emails", [])],
        "phones": [re.sub(r"\D", "", p) for p in data.get("phones", [])],
        "paths": data.get("paths", []),
    }


def email_allowed(email, allow):
    email = email.lower()
    local, _, domain = email.rpartition("@")
    if email in allow["emails"]:
        return True
    if domain == "thedoodleproject.com" and local in allow["roles"]:
        return True
    return any(domain == d or domain.endswith("." + d) for d in allow["domains"])


def mask(value):
    return value[:2] + "***" if len(value) > 2 else "***"


def scan_line(text, allow):
    """Returns [(kind, masked match)] for one line of text."""
    found = []
    if PRIVATE_KEY.search(text):
        found.append(("private-key block", "-----BEGIN ***"))
    for m in EMAIL.finditer(text):
        if not email_allowed(m.group(0), allow):
            found.append(("email", mask(m.group(0))))
    for rx in (PHONE_NA, PHONE_INTL):
        for m in rx.finditer(text):
            digits = re.sub(r"\D", "", m.group(0))
            if FICTIONAL_555.search(m.group(0)) or digits in allow["phones"] or len(digits) < 10:
                continue
            found.append(("phone", mask(m.group(0))))
    return found


def added_lines(diff_text):
    """Yields (path, line number, text) for every added line of a `git diff -U0` text. Binary files have none."""
    path, lineno = None, 0
    for raw in diff_text.splitlines():
        if raw.startswith("+++ "):
            path = raw[4:]
            path = None if path == "/dev/null" else (path[2:] if path.startswith("b/") else path)
        elif raw.startswith("@@"):
            m = re.search(r"\+(\d+)", raw)
            lineno = int(m.group(1)) if m else 0
        elif raw.startswith("+") and not raw.startswith("+++") and path:
            yield path, lineno, raw[1:]
            lineno += 1


def scan_diff(diff_text, allow):
    findings = []
    for path, lineno, text in added_lines(diff_text):
        if any(fnmatch.fnmatch(path, pat) for pat in allow["paths"]):
            continue
        for kind, shown in scan_line(text, allow):
            findings.append((path, lineno, kind, shown))
    return findings


def run(base):
    if subprocess.run([os.path.join(HERE, "is-sync-branch.sh")]).returncode == 0:
        print("sync branch: upstream's changes are not scanned (adr/0001)")
        return 0
    if base is None:
        base = subprocess.check_output([os.path.join(HERE, "resolve-base.sh")], text=True).strip()
    diff = subprocess.check_output(["git", "diff", "-U0", "--no-color", "--diff-filter=AM", f"{base}...HEAD"],
                                   text=True, errors="replace")
    findings = scan_diff(diff, load_allowlist())
    n_lines = sum(1 for _ in added_lines(diff))
    print(f"scanned {n_lines} added line(s) in {base}...HEAD")
    for path, lineno, kind, shown in findings:
        print(f"{path}:{lineno}: {kind} ({shown})")
    if findings:
        print(f"{len(findings)} PII finding(s). Remove the value, or allowlist a known-fake one in "
              "docs/tdp/pii-scan-allowlist.json with a reason.")
        return 1
    print("no committed PII found")
    return 0


def self_test():
    allow = {"domains": ["example.com", "test.invalid"], "roles": ["support"], "emails": [], "phones": [], "paths": ["docs/skip/*"]}
    at = "@"
    red = {
        "email": f"contact: jane.doe{at}gmail.com",
        "phone": "call (" + "415) 867" + "-5309 now",  # assembled so this file holds no number
        "intl phone": "tel +" + "44 20 7946" + " 0958",
        "private key": "-----BEGIN " + "RSA PRIVATE KEY-----",
        "role on wrong domain": f"support{at}otherdomain.com",
    }
    green = {
        "allowlisted domain": f"user{at}example.com and x{at}sub.example.com",
        "role address": f"support{at}thedoodleproject.com",
        "non-role address": None,  # checked below as red
        "fiction number": "call 555-0123 or 212-555-0142",
        "version and ip": "version 1.2.3 build 2026-12-05 host 10.0.0.12:8080",
        "plain text": "nothing personal here",
    }
    failures = []
    for name, text in red.items():
        if not scan_line(text, allow):
            failures.append(f"missed (should be red): {name}")
    for name, text in green.items():
        if text is None:
            continue
        got = scan_line(text, allow)
        if got:
            failures.append(f"false positive (should be green): {name}: {got}")
    if not scan_line(f"derek{at}thedoodleproject.com", allow):
        failures.append("personal thedoodleproject.com address should be red")
    # Diff parsing: only added lines, correct file and line numbers, allowlisted path skipped.
    diff = (
        "diff --git a/x.md b/x.md\n--- a/x.md\n+++ b/x.md\n@@ -1,0 +5,2 @@\n+ok line\n"
        f"+mail me: bob{at}gmail.com\n"
        "diff --git a/docs/skip/y.md b/docs/skip/y.md\n--- a/docs/skip/y.md\n+++ b/docs/skip/y.md\n@@ -0,0 +1 @@\n"
        f"+carol{at}gmail.com\n"
        f"-removed dave{at}gmail.com\n"
    )
    got = scan_diff(diff, allow)
    if [(p, n, k) for p, n, k, _ in got] != [("x.md", 6, "email")]:
        failures.append(f"diff scan wrong: {got}")
    if any("gmail" in shown for *_, shown in got):
        failures.append("output not masked")
    for f in failures:
        print("FAIL:", f)
    if failures:
        return 1
    print(f"RED ok: {len(red)} PII shapes + a personal role-domain address caught, matches masked")
    print("GREEN ok: allowlisted domains, role addresses, fiction numbers, versions/IPs and plain text pass")
    print("DIFF ok: only added lines, right line numbers, allowlisted paths skipped")
    print("scan-committed-pii self-test: ok")
    return 0


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--self-test":
        sys.exit(self_test())
    sys.exit(run(sys.argv[1] if len(sys.argv) > 1 else None))
