#!/usr/bin/env python3
"""Finds what must not be in a public repository.

Looks through every file git knows or would add, for secrets, public addresses
that belong to somebody, host names of internal domains, mail addresses and
serial numbers. Examples are fine where they use what is reserved for them:
example.com, 192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24, 2001:db8::/32.

The names of organisations to look for are never written here, because this
file is public as well. They come from the variable PRIVATE_NAMES or the file
private/names.txt, one per line.

Ends with 1 if something was found.
"""

import ipaddress
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# They hold hashes.
SKIPPED = ("Cargo.lock", "ui/package-lock.json")
BINARY = {".png", ".ico", ".icns", ".woff2", ".pcap", ".gz"}

# Public addresses everybody knows, or that no host has.
KNOWN = {
    "1.1.1.1", "1.0.0.1", "8.8.8.8", "8.8.4.4", "9.9.9.9", "149.112.112.112",
    "208.67.222.222", "208.67.220.220",
    # The upper half of all addresses begins with it.
    "128.0.0.0",
    # Object identifiers that look like addresses.
    "1.3.6.1", "1.3.101.112", "1.3.101.113",
}
RESERVED = [
    ipaddress.ip_network(n)
    for n in (
        "0.0.0.0/8", "10.0.0.0/8", "100.64.0.0/10", "127.0.0.0/8", "169.254.0.0/16", "172.16.0.0/12",
        "192.0.0.0/24", "192.0.2.0/24", "192.88.99.0/24", "192.168.0.0/16", "198.18.0.0/15",
        "198.51.100.0/24", "203.0.113.0/24", "224.0.0.0/3",
        "::/8", "64:ff9b::/96", "100::/64", "2001::/23", "2001:db8::/32", "2002::/16", "3fff::/20",
        "fc00::/7", "fe80::/10", "ff00::/8",
    )
]

NUMBERS = re.compile(r"(?<![\w.])(?:\d{1,3}\.){3}\d{1,3}(?![\w.]*\.\d|\w)")
COLONS = re.compile(r"(?<![\w:.])[0-9a-fA-F]{1,4}:[0-9a-fA-F:]{2,}(?![\w:.])")
MAIL = re.compile(r"[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})\b")
INSIDE = re.compile(r"\b[a-z0-9][a-z0-9-]*(?:\.[a-z0-9-]+)*\.(?:corp|intra|intranet|lan|internal)\b(?!\()", re.I)
SERIAL = re.compile(r"(?<![\w.])0[0-2]\d{10}(?:\d{3})?(?![\w.])")
SECRETS = {
    "a private key": re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----\s*\n[A-Za-z0-9+/=]{20}"),
    "an API key of a firewall": re.compile(r"\bLUFRPT[0-9A-Za-z+/=]{30,}"),
    "a password hash": re.compile(r"\$(?:1|5|6)\$[./0-9A-Za-z]{4,16}\$[./0-9A-Za-z]{22,}"),
    "a token of GitHub": re.compile(r"\bgh[pousr]_[0-9A-Za-z]{36}\b"),
    "a key of a cloud provider": re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
}


def belongs_to_somebody(text):
    """Whether this is an address of a real host or network."""
    try:
        address = ipaddress.ip_address(text)
    except ValueError:
        return False
    return text not in KNOWN and not any(address in n for n in RESERVED if n.version == address.version)


def look(text, names):
    """What is wrong with a text: the place in it, what it is, and what it says."""
    for kind, form in SECRETS.items():
        for m in form.finditer(text):
            yield m.start(), kind, m.group(0)[:12] + "…"
    for form in (NUMBERS, COLONS):
        for m in form.finditer(text):
            if belongs_to_somebody(m.group(0)):
                yield m.start(), "a public address", m.group(0)
    for m in MAIL.finditer(text):
        domain = m.group(1).lower()
        # Methods of SSH and names of pictures are written like addresses.
        fine = ("example.com", "example.org", "example.net", "openssh.com", "libssh.org", "anthropic.com")
        ends = (".test", ".example", ".png")
        if not any(domain == f or domain.endswith("." + f) for f in fine) and not domain.endswith(ends):
            yield m.start(), "a mail address", m.group(0)
    for m in INSIDE.finditer(text):
        yield m.start(), "a host of an internal domain", m.group(0)
    for m in SERIAL.finditer(text):
        # Those of the lab begin with nine zeros.
        if not m.group(0).startswith("000000000"):
            yield m.start(), "a serial number", m.group(0)
    for name in names:
        for m in re.finditer(rf"\b{re.escape(name)}\b", text, re.I):
            yield m.start(), "a private name", "(not repeated here)"


def files():
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=ROOT, check=True, capture_output=True,
    )
    for name in sorted(set(listed.stdout.decode().split("\0"))):
        path = ROOT / name
        if name and not name.startswith(SKIPPED) and path.suffix not in BINARY and path.is_file():
            yield name, path


def prove():
    """It would be worse than nothing if it did not find anything."""
    # The ~ is taken out first. With it, this file does not find itself.
    bad = {
        "a public address": ["see 93.184.~215.14 there", "2606:2800:~21f:cb07:6820:80da:af6b:8b2c"],
        "a mail address": ["write to somebody@~company.org"],
        "a host of an internal domain": ["https://mail.company.~corp/"],
        "a serial number": ["serial 007951~000123456"],
        "a private name": ["the Umbrella site"],
        "an API key of a firewall": ["key=LUFR~PT" + "1" * 40],
        "a private key": ["-----BEGIN PRIVATE KEY-----~\n" + "A" * 64],
    }
    good = "10.1.1.1 192.0.2.7 2001:db8::1 8.8.8.8 11.1.4 1.3.6.1.2.1 a@example.com 000000000101 12:30:15"
    for kind, texts in bad.items():
        for text in texts:
            found = [k for _, k, _ in look(text.replace("~", ""), ["Umbrella"])]
            assert found == [kind], f"{kind} is not found in {text!r}, only {found}"
    assert not list(look(good, ["Umbrella"])), list(look(good, ["Umbrella"]))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    prove()
    listed = os.environ.get("PRIVATE_NAMES", "")
    kept = ROOT / "private" / "names.txt"
    if kept.is_file():
        listed += "\n" + kept.read_text(encoding="utf-8")
    names = sorted({n.strip() for n in listed.splitlines() if n.strip()})

    found = looked = 0
    for name, path in files():
        text = path.read_text(encoding="utf-8", errors="replace")
        looked += 1
        for at, kind, what in look(text, names):
            found += 1
            print(f"{name}:{text.count(chr(10), 0, at) + 1}: {kind}: {what}")
    print(f"{looked} files, {len(names)} private names to look for, {found} findings")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
