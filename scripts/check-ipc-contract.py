#!/usr/bin/env python3
"""
Validate the Tauri IPC contract between the SvelteKit frontend and the Rust backend.

This is the check that would have caught most of the defects in
`docs/06-remediation-action-items.md`. It is pure static analysis — no build, no
device, no network — so it is cheap enough to run in CI or a pre-commit hook.

It reports three classes of breakage:

  1. BROKEN INVOKE   — the frontend calls `invoke('x')` but `x` is not registered
                       in `tauri::generate_handler!`.
  2. BROKEN ROUTE    — `cntrl-router.ts` maps a REST path to a command that is
                       not registered. (This is how `cntrl_acknowledge_drift`
                       and `cntrl_session_filter` were caught.)
  3. UNMAPPED PATH   — the frontend requests an `/api/...` path the router cannot
                       resolve, so it silently returns null.

Also reports, as warnings, commands defined with `#[tauri::command]` but never
registered — dead backend surface.

Exit codes: 0 = clean, 1 = broken invokes or broken routes found.
Unmapped paths alone do not fail the run (many are intentionally degraded), but
are always listed.

Usage:
    python3 scripts/check-ipc-contract.py [--strict]

`--strict` also fails on unmapped paths and unregistered command definitions.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST_SRC = ROOT / "src-tauri" / "src"
LIB_RS = RUST_SRC / "lib.rs"
FE_SRC = ROOT / "src"
ROUTER = FE_SRC / "lib" / "api" / "cntrl-router.ts"

# Frontend files that are known-dead and excluded from the invoke scan.
# `cntrl.ts` is ~87 KB of REST-era helpers that nothing imports; it accounts for
# the large majority of "missing command" hits and would otherwise drown the
# real signal. See docs/06 A5.1.
DEAD_FRONTEND_FILES = {"src/lib/api/cntrl.ts"}


def rust_command_definitions() -> dict[str, str]:
    """Every `#[tauri::command]` fn → the file that defines it."""
    defined: dict[str, str] = {}
    pattern = re.compile(
        r"#\[tauri::command[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*"
        r"(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z0-9_]+)"
    )
    for path in RUST_SRC.rglob("*.rs"):
        text = path.read_text(errors="ignore")
        for m in pattern.finditer(text):
            defined[m.group(1)] = path.relative_to(ROOT).as_posix()
    return defined


def compiled_modules() -> set[str]:
    """
    Directory names reachable from the crate's module graph.

    A `.rs` file only compiles if some ancestor declares it with `mod`. The
    `eklipse/omnis/` tree (21 files) sits in the repo with no `pub mod omnis;`
    anywhere, so rustc never sees it — but a naive file scan still finds its
    `#[tauri::command]` fns and reports them as "defined but unregistered".
    Distinguishing the two matters: unregistered compiled code is a wiring bug,
    uncompiled code is abandoned source. See docs/06 A5.3.
    """
    declared: set[str] = set()
    mod_decl = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-zA-Z0-9_]+)\s*;", re.M)
    for path in RUST_SRC.rglob("*.rs"):
        for m in mod_decl.finditer(path.read_text(errors="ignore")):
            declared.add(m.group(1))
    return declared


def is_compiled(rel_path: str, declared: set[str]) -> bool:
    """True if every directory component of the path is a declared module."""
    parts = Path(rel_path).parts
    try:
        start = parts.index("src", parts.index("src-tauri")) + 1
    except ValueError:
        return True
    for part in parts[start:-1]:
        if part not in declared:
            return False
    stem = Path(rel_path).stem
    return stem in {"lib", "main", "mod"} or stem in declared


def registered_commands() -> set[str]:
    """Names inside the `tauri::generate_handler![...]` macro in lib.rs."""
    text = LIB_RS.read_text(errors="ignore")
    start = text.index("generate_handler![")
    cursor = start + len("generate_handler!")
    depth = 0
    end = cursor
    for i in range(cursor, len(text)):
        if text[i] == "[":
            depth += 1
        elif text[i] == "]":
            depth -= 1
            if depth == 0:
                end = i
                break
    block = re.sub(r"//.*", "", text[cursor:end])
    return {
        entry.strip().split("::")[-1]
        for entry in block.split(",")
        if entry.strip()
    }


def frontend_invocations() -> dict[str, set[str]]:
    """Command name → set of files invoking it (excluding dead files)."""
    invoked: dict[str, set[str]] = {}
    pattern = re.compile(r"invoke(?:<[^>]*>)?\s*\(\s*['\"`]([a-zA-Z0-9_]+)['\"`]")
    for path in list(FE_SRC.rglob("*.ts")) + list(FE_SRC.rglob("*.svelte")):
        rel = path.relative_to(ROOT).as_posix()
        if rel in DEAD_FRONTEND_FILES:
            continue
        for m in pattern.finditer(path.read_text(errors="ignore")):
            invoked.setdefault(m.group(1), set()).add(rel)
    return invoked


def router_targets() -> set[str]:
    """Commands the REST routing adapter dispatches to."""
    if not ROUTER.exists():
        return set()
    text = ROUTER.read_text(errors="ignore")
    targets = set(re.findall(r"command:\s*'([a-z0-9_]+)'", text))
    # commandResolver / ternary targets appear as bare quoted names too.
    targets |= set(re.findall(r"\?\s*'([a-z0-9_]+)'\s*:\s*'([a-z0-9_]+)'", text) and
                   [x for pair in re.findall(r"\?\s*'([a-z0-9_]+)'\s*:\s*'([a-z0-9_]+)'", text)
                    for x in pair])
    targets |= set(re.findall(r"^\s*[a-z]+:\s*'(cntrl_[a-z0-9_]+)',?$", text, re.M))
    return targets


def router_coverage() -> tuple[set[str], list[re.Pattern[str]], set[str]]:
    """(exact paths, compiled patterns, derived-default paths) from the router."""
    if not ROUTER.exists():
        return set(), [], set()
    text = ROUTER.read_text(errors="ignore")
    exact = set(re.findall(r"^\s*'(/api/[^']+)':", text, re.M))

    derived: set[str] = set()
    if "DERIVED_DEFAULTS" in text:
        seg = text[text.index("DERIVED_DEFAULTS"):]
        seg = seg[: seg.index("};") + 2] if "};" in seg else seg
        derived = set(re.findall(r"'(/api/[^']+)'", seg))

    # Extract the JS literal between `pattern: /` and its closing `/`.
    # A regex literal ends at the first unescaped `/` that is NOT inside a
    # character class — `[^/]` is extremely common in these routes, so the
    # scanner has to track `[...]` state or it truncates every pattern.
    patterns: list[re.Pattern[str]] = []
    for m in re.finditer(r"pattern:\s*/", text):
        i = m.end()
        buf: list[str] = []
        in_class = False
        while i < len(text):
            ch = text[i]
            if ch == "\\":
                buf.append(text[i : i + 2])
                i += 2
                continue
            if ch == "[":
                in_class = True
            elif ch == "]":
                in_class = False
            elif ch == "/" and not in_class:
                break
            buf.append(ch)
            i += 1
        src = "".join(buf).replace("\\/", "/")
        try:
            patterns.append(re.compile(src))
        except re.error:
            print(f"  ! could not parse route pattern: {src}", file=sys.stderr)

    if not patterns:
        # Fail loudly rather than silently reporting every :id path as unmapped.
        print(
            "  ! WARNING: no route patterns parsed from cntrl-router.ts — "
            "unmapped-path results are unreliable",
            file=sys.stderr,
        )
    return exact - derived, patterns, derived


def frontend_api_paths() -> dict[str, set[str]]:
    """`/api/...` path → files using it, with `${...}` normalised to `ID`."""
    paths: dict[str, set[str]] = {}
    pattern = re.compile(r"['\"`](/api/[a-zA-Z0-9/_${}.\-]+)")
    for path in list(FE_SRC.rglob("*.ts")) + list(FE_SRC.rglob("*.svelte")):
        rel = path.relative_to(ROOT).as_posix()
        if rel in DEAD_FRONTEND_FILES or rel.endswith("cntrl-router.ts") or rel.startswith("src/tests/"):
            continue
        for m in pattern.finditer(path.read_text(errors="ignore")):
            raw = m.group(1).split("?")[0]
            norm = re.sub(r"\$\{[^}]*\}?", "ID", raw)
            if "..." in norm or norm.rstrip("/") == "/api":
                continue  # doc placeholders like `/api/...`
            paths.setdefault(norm, set()).add(rel)
    return paths


def to_camel(s: str) -> str:
    parts = s.split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def rust_command_params() -> dict[str, tuple[set[str], set[str]]]:
    """Command name → (all_wire_params, required_wire_params) per Tauri 2 camelCase rules."""
    params_map: dict[str, tuple[set[str], set[str]]] = {}
    pattern = re.compile(
        r"#\[tauri::command([^\]]*)\]\s*(?:#\[[^\]]*\]\s*)*"
        r"(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(([^)]*)\)",
        re.S,
    )
    declared = compiled_modules()
    for path in RUST_SRC.rglob("*.rs"):
        rel = path.relative_to(ROOT).as_posix()
        if not is_compiled(rel, declared):
            continue
        text = path.read_text(errors="ignore")
        for m in pattern.finditer(text):
            attr, name, raw_params = m.group(1), m.group(2), m.group(3)
            snake = "snake_case" in attr
            all_p: set[str] = set()
            req_p: set[str] = set()
            for item in raw_params.split(","):
                item = item.strip()
                if not item or ":" not in item:
                    continue
                pname, ptype = [x.strip() for x in item.split(":", 1)]
                pname = re.sub(r"^mut\s+", "", pname).strip()
                if "State<" in ptype or "AppHandle" in ptype or "Window" in ptype:
                    continue
                wire = pname if snake else to_camel(pname)
                all_p.add(wire)
                if not ptype.startswith("Option<"):
                    req_p.add(wire)
            params_map[name] = (all_p, req_p)
    return params_map


def check_invoke_param_mismatches() -> list[tuple[str, str, list[str], list[str]]]:
    """Return list of (file, cmd, bad_keys, missing_required_keys)."""
    params_map = rust_command_params()
    issues: list[tuple[str, str, list[str], list[str]]] = []
    # Match invoke('cmd', { ... })
    call_re = re.compile(
        r"invoke(?:<[^>]*>)?\s*\(\s*['\"`]([a-zA-Z0-9_]+)['\"`]\s*,\s*\{([^}]{0,500})\}",
        re.S,
    )
    for path in list(FE_SRC.rglob("*.ts")) + list(FE_SRC.rglob("*.svelte")):
        rel = path.relative_to(ROOT).as_posix()
        if rel in DEAD_FRONTEND_FILES:
            continue
        text = path.read_text(errors="ignore")
        for m in call_re.finditer(text):
            cmd, body = m.group(1), m.group(2)
            if cmd not in params_map or "..." in body:
                continue
            all_p, req_p = params_map[cmd]
            cleaned = re.sub(r"'[^']*'|\"[^\"]*\"|`[^`]*`", "''", body)
            depth = 0
            top: list[str] = []
            buf: list[str] = []
            for ch in cleaned:
                if ch in "{[(":
                    depth += 1
                elif ch in "}])":
                    depth -= 1
                elif ch == "," and depth == 0:
                    top.append("".join(buf).strip())
                    buf = []
                    continue
                if depth == 0:
                    buf.append(ch)
            if buf:
                top.append("".join(buf).strip())
            keys: set[str] = set()
            for part in top:
                km = re.match(r"^([a-zA-Z_][a-zA-Z0-9_]*)\s*(?::|$)", part)
                if km:
                    keys.add(km.group(1))
            if not keys:
                continue
            bad = sorted(keys - all_p)
            miss = sorted(req_p - keys)
            if bad or miss:
                issues.append((rel, cmd, bad, miss))
    return issues


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--strict", action="store_true")
    args = parser.parse_args()

    defined = rust_command_definitions()
    registered = registered_commands()
    invoked = frontend_invocations()
    targets = router_targets()
    exact, patterns, derived = router_coverage()
    api_paths = frontend_api_paths()

    broken_invokes = sorted(set(invoked) - registered)
    broken_routes = sorted(t for t in targets if t not in registered)
    unregistered = sorted(set(defined) - registered)
    param_issues = check_invoke_param_mismatches()

    unmapped = []
    for path in sorted(api_paths):
        if path in exact or path in derived:
            continue
        if any(p.match(path) for p in patterns):
            continue
        unmapped.append(path)

    print("IPC contract check")
    print("=" * 70)
    print(f"  commands defined     : {len(defined)}")
    print(f"  commands registered  : {len(registered)}")
    print(f"  frontend invocations : {len(invoked)}")
    print(f"  router targets       : {len(targets)}")
    print(f"  frontend /api paths  : {len(api_paths)}")
    print()

    failed = False

    if broken_invokes:
        failed = True
        print(f"BROKEN INVOKE ({len(broken_invokes)}) — called but not registered:")
        for name in broken_invokes:
            where = "defined but unregistered" if name in defined else "no Rust fn"
            callers = ", ".join(sorted(invoked[name])[:2])
            print(f"  ✗ {name}  [{where}]  ← {callers}")
        print()

    if broken_routes:
        failed = True
        print(f"BROKEN ROUTE ({len(broken_routes)}) — router targets a missing command:")
        for name in broken_routes:
            where = "defined but unregistered" if name in defined else "no Rust fn"
            print(f"  ✗ {name}  [{where}]")
        print()

    if unmapped:
        print(f"UNMAPPED PATH ({len(unmapped)}) — router returns null:")
        for path in unmapped:
            print(f"  · {path}  ← {sorted(api_paths[path])[0]}")
        print()
        if args.strict:
            failed = True

    if unregistered:
        declared = compiled_modules()
        compiled_dead = [n for n in unregistered if is_compiled(defined[n], declared)]
        orphaned = [n for n in unregistered if n not in compiled_dead]

        if compiled_dead:
            print(f"DEAD BACKEND ({len(compiled_dead)}) — compiled but never registered:")
            for name in compiled_dead[:15]:
                print(f"  · {name}  ({defined[name]})")
            if len(compiled_dead) > 15:
                print(f"  … and {len(compiled_dead) - 15} more")
            print()

        if orphaned:
            files = sorted({defined[n] for n in orphaned})
            print(
                f"ORPHANED SOURCE ({len(orphaned)}) — in a module the crate never "
                f"declares, so rustc never compiles it:"
            )
            for f in files[:8]:
                print(f"  · {f}")
            if len(files) > 8:
                print(f"  … and {len(files) - 8} more files")
            print()

        if args.strict:
            failed = True

    if param_issues:
        failed = True
        print(f"PARAM MISMATCH ({len(param_issues)}) — frontend invoke() keys vs Tauri 2 camelCase params:")
        for rel, cmd, bad, miss in param_issues:
            detail = []
            if bad:
                detail.append(f"unexpected={bad}")
            if miss:
                detail.append(f"missing={miss}")
            print(f"  ✗ {cmd} ({', '.join(detail)})  ← {rel}")
        print()

    if not failed:
        print("PASS — every frontend call, router target, and param contract resolves.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
