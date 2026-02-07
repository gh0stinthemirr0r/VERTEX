#!/usr/bin/env python3
"""
Scan the tree for organisation-identifying data that must not ship publicly.

VERTEX absorbs code from internal CNTRL projects, which carried the deploying
organisation's name in report footers and "about" panels. Those have been
generalised, but every future import risks reintroducing them — so this runs as
part of `npm run validate`.

What it flags:
  * Named organisations from the deny-list below.
  * Real-looking public IPv4 literals (RFC1918, loopback, multicast, the
    RFC5737 documentation ranges, and well-known public resolvers are allowed).
  * Internal-looking hostnames (.local / .lan / .corp / .internal).
  * Personal email addresses that are not obvious placeholders.

Exit codes: 0 = clean, 1 = findings.

Usage:
    python3 scripts/check-no-private-data.py [--add-org NAME]
"""

from __future__ import annotations

import argparse
import ipaddress
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCAN_DIRS = ["src", "src-tauri/src", "docs", "eklipse"]
SCAN_SUFFIXES = {".ts", ".js", ".svelte", ".rs", ".md", ".html", ".css", ".json"}

# Organisations whose names must never appear. Add to this list when importing
# from a new internal source.
DENY_ORGS = [
    r"rchsd",
    r"rady'?s?\b",
    r"rady\s+children'?s?",
    r"children'?s\s+hospital",
]

# Placeholder / documentation values that are fine to keep.
ALLOWED_EMAIL_SUBSTRINGS = {
    "example.com", "example.org", "domain.com", "yourdomain",
    "user@", "admin@", "noreply@", "test@", "foo@",
    # SSH/crypto algorithm identifiers are `name@vendor.tld` shaped but are not
    # addresses — e.g. `chacha20-poly1305@openssh.com`, `rsa-sha2-256@ssh.com`.
    "@openssh.com", "@libssh.org", "@ssh.com", "@putty.projects.tartarus.org",
}
ALLOWED_HOST_SUBSTRINGS = {
    "priority-card.local",  # CSS class, not a hostname
    "localhost",
}

EMAIL_RE = re.compile(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b")
IPV4_RE = re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")
# Require the label to start the token (preceded by start/space/quote/slash), so
# property chains like `doc.internal.pageSize` don't look like `*.internal` hosts.
HOST_RE = re.compile(
    r"(?:^|[\s\"'`(/=])([a-z0-9][a-z0-9-]{1,62}\.(?:local|lan|corp|internal))\b", re.I
)


def ip_is_allowed(text: str) -> bool:
    """True for addresses that are safe to hardcode."""
    try:
        ip = ipaddress.IPv4Address(text)
    except ipaddress.AddressValueError:
        return True  # not a valid IP (SNMP OID fragment, version string, …)
    if ip.is_private or ip.is_loopback or ip.is_multicast or ip.is_reserved:
        return True
    if ip.is_unspecified or ip.is_link_local:
        return True
    # RFC5737 documentation ranges.
    for net in ("192.0.2.0/24", "198.51.100.0/24", "203.0.113.0/24"):
        if ip in ipaddress.IPv4Network(net):
            return True
    # Well-known public resolvers used as legitimate defaults.
    return str(ip) in {
        "8.8.8.8", "8.8.4.4", "1.1.1.1", "1.0.0.1",
        "9.9.9.9", "149.112.112.112", "208.67.222.222", "208.67.220.220",
        "94.140.14.14", "94.140.15.15",
        # CleanBrowsing / Comodo / Neustar — shipped as selectable DNS presets.
        "185.228.168.9", "185.228.169.9", "8.26.56.26", "8.20.247.20",
        "156.154.70.1", "156.154.71.1", "76.76.19.19", "76.223.122.150",
    }


OID_RE = re.compile(r"\.?\b\d+(?:\.\d+){4,}\b")


def is_probably_oid(line: str) -> bool:
    """
    True when the dotted numbers on this line are an SNMP OID rather than an IP.

    OIDs have 5+ arcs (`1.3.6.1.2.1`), often lead with a dot, and commonly sit
    next to `oid`/`mib`/`snmp`. IPv4 literals have exactly 4 octets.
    """
    if re.search(r"\b(oid|mib|snmp|sysObjectID|iso\b)", line, re.I):
        return True
    return bool(OID_RE.search(line))


def iter_files():
    for d in SCAN_DIRS:
        base = ROOT / d
        if not base.exists():
            continue
        for p in base.rglob("*"):
            if p.is_file() and p.suffix in SCAN_SUFFIXES and "node_modules" not in p.parts:
                yield p


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--add-org", action="append", default=[],
                        help="additional organisation name to deny")
    args = parser.parse_args()

    org_patterns = [re.compile(p, re.I) for p in DENY_ORGS + [re.escape(o) for o in args.add_org]]

    findings: list[tuple[str, str, int, str]] = []

    for path in iter_files():
        rel = str(path.relative_to(ROOT))
        for lineno, line in enumerate(path.read_text(errors="ignore").splitlines(), 1):
            stripped = line.strip()

            for pat in org_patterns:
                if pat.search(line):
                    findings.append(("ORG NAME", rel, lineno, stripped[:120]))
                    break

            # SNMP OIDs are dotted-decimal too (`.1.3.6.1.2.1.1.5.0`) and will
            # otherwise match the IPv4 pattern on any 4 consecutive arcs.
            if not is_probably_oid(line):
                for m in IPV4_RE.finditer(line):
                    if not ip_is_allowed(m.group(0)):
                        findings.append(("PUBLIC IP", rel, lineno, stripped[:120]))
                        break

            for m in HOST_RE.finditer(line):
                host = m.group(1).lower()
                if any(a in host for a in ALLOWED_HOST_SUBSTRINGS):
                    continue
                # `doc.internal.pageSize` is a property chain, not a hostname —
                # a trailing `.identifier` means we're mid-expression.
                if line[m.end(1):m.end(1) + 1] == ".":
                    continue
                findings.append(("INTERNAL HOST", rel, lineno, stripped[:120]))
                break

            for m in EMAIL_RE.finditer(line):
                addr = m.group(0).lower()
                if not any(a in addr for a in ALLOWED_EMAIL_SUBSTRINGS):
                    findings.append(("EMAIL", rel, lineno, stripped[:120]))
                    break

    print("Private-data scan")
    print("=" * 70)
    if not findings:
        print("PASS — no organisation-identifying data found.")
        return 0

    by_kind: dict[str, list] = {}
    for kind, rel, lineno, text in findings:
        by_kind.setdefault(kind, []).append((rel, lineno, text))

    for kind, items in sorted(by_kind.items()):
        print(f"\n{kind} ({len(items)}):")
        for rel, lineno, text in items[:20]:
            print(f"  {rel}:{lineno}")
            print(f"      {text}")
        if len(items) > 20:
            print(f"  … and {len(items) - 20} more")

    print(f"\nFAIL — {len(findings)} finding(s). Generalise before shipping.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
