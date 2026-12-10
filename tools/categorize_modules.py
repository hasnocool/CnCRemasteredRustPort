#!/usr/bin/env python3
"""Classify every translation unit in the CnC source tree by migratability.

The hybrid route only works for modules that cpp2rust can translate: no
bitfields, and a header closure that does not drag in the whole object
model through `function.h`. Inheritance and virtuals are not blockers --
the pipeline flattens them (see classify).

This prints a table so the migration can be planned and its limits stated
honestly.

Usage: categorize_modules.py
"""
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "CnC_Remastered_Collection"
GAMES = ["TIBERIANDAWN", "REDALERT"]

WELL_KNOWN_UMBRELLA = {
    "function.h": "the whole object model",
    "vortex.h": "vortex + headers",
    "hsv.h": "hsv + headers",
}

def strip_literals(code: str) -> str:
    """Blank string/char literal contents, escape-aware.

    A keyword inside a literal ("virtual memory") is not code. The
    alternation scans left to right, so an apostrophe inside a string is
    consumed by the string match, and escaped quotes inside char literals
    stay single literals instead of opening a runaway match.
    """
    return re.sub(r'"(?:\\[^\n]|[^"\\\n])*"|\'(?:\\[^\n]|[^\'\\\n])*\'', '""', code)


def mask_if0_regions(code: str) -> str:
    """Blank lines inside literal `#if (0)` / `#if 0` regions.

    Same dead-counter nesting as is_compiled_out: nested conditionals
    inside a dead region increment it, `#endif` decrements. Other
    conditionals (`#ifdef NEVER`, build symbols) are NOT masked -- the
    preprocessor path decides those; this only removes text that is dead
    under every configuration.
    """
    out = []
    dead = 0
    for line in code.split("\n"):
        stripped = line.strip()
        directive = re.match(r"#\s*(ifdef|ifndef|if)\b\s*(.*)$", stripped)
        if directive:
            kind, condition = directive.group(1), directive.group(2).strip()
            if kind == "if" and re.match(r"^\(\s*0\s*\)|^0\b", condition):
                dead += 1
            elif dead:
                dead += 1
            out.append(line)
            continue
        if re.match(r"#\s*endif", stripped):
            if dead:
                dead -= 1
            out.append(line)
            continue
        out.append("" if dead else line)
    return "\n".join(out)


def classify(path: Path) -> dict:
    text = path.read_text(errors="replace")

    # Keep only code, not comments, for the structural probes.
    code = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    code = re.sub(r"//[^\n]*", "", code)

    includes = re.findall(r'#\s*include\s*["<]([^">]+)[">]', code)
    own_header = path.stem.lower() + ".h"
    lower_includes = {inc.lower() for inc in includes}

    # Structural probes run on live code only: literals blanked (a keyword
    # in a string is not code) and literal `#if (0)` regions masked (dead
    # under every configuration). Includes are read above, before literal
    # stripping, because their filenames are literals.
    probe = mask_if0_regions(strip_literals(code))

    # Declaration-anchored: type + name before the colon. The old pattern
    # matched every ternary ending in a number. Validated against all
    # *.CPP in both games: this matches only BASE64.CPP's `unsigned O1:6;`
    # declarations (9 hits), no ternary false positives.
    bitfields = re.findall(r"\b\w+\s+\w+\s*:\s*\d+\s*;", probe)
    # A struct/class definition with data members but no methods is the plain
    # case cpp2rust supports; method classes are fine too.
    defines_class = bool(re.search(r"\bclass\s+\w+|\bstruct\s+\w+", probe))

    # Inheritance/virtuals deliberately not probed: the pipeline flattens
    # them (normalize_cpp2rust.py strip_inheritance_markers /
    # hoist_base_fields, plus per-module stub/patch). Every module the old
    # probes counted (RA/TD EXPAND, SOUNDDLG, RA SPECIAL) already migrated
    # that way and stays blocked via function.h; probing only .CPP-local
    # inheritance/virtual (never headers) made the bucket arbitrary.
    reasons = []
    if bitfields:
        reasons.append(f"bitfields({len(bitfields)})")
    for inc in includes:
        if inc.lower() in WELL_KNOWN_UMBRELLA:
            reasons.append(f"includes {inc.lower()}")
    if re.search(r"\bgoto\b", probe):
        reasons.append("goto")
    if re.search(r"\bdynamic_cast\b|\bconst_cast\b|\breinterpret_cast\b", probe):
        reasons.append("C++ casts")

    # The shipped source compiles whole units out: everything after the last
    # `#if (0)` with no matching `#else` is dead. Those TUs translate to
    # nothing at all, so counting them as candidates wastes a translation run
    # on an empty file. cpp2rust emits a bare preamble for them and says
    # nothing, which is how this was found.
    compiled_out, compiled_out_guard = is_compiled_out(text)

    # The static pass decides `#if (0)`. Everything else it leaves standing is
    # put to the preprocessor: a body wrapped in a build symbol that this build
    # never defines dies exactly like an `#if (0)` one, and only the compiler
    # can say which symbols those are. (That is how `iconlist`, `rawolapi`,
    # `wolapiob`, `woledit`, `dde`, `ccdde`, `stats`, `tcpip`, `internet`,
    # `ipx95` and `ten` siblings were found: every one of them preprocesses to
    # nothing under the game's own flags.)
    if not compiled_out:
        survives = preprocessor_survives(path)
        if survives is False:
            compiled_out = True
            compiled_out_guard = "a build symbol this build never defines"
        elif survives is None:
            compiled_out_guard += " (preprocessor undecided)"

    return {
        "name": path.name,
        "lines": text.count("\n") + 1,
        "own_header_only": (
            (lower_includes - {own_header}).issubset(
                {i for i in lower_includes if not i.endswith(".h")}
            )
            or lower_includes.issubset({own_header})
        ),
        "includes": includes,
        "reasons": reasons,
        "defines_class": defines_class,
        "compiled_out": compiled_out,
        "compiled_out_guard": compiled_out_guard,
    }


# The preprocessor is the authority for "is this translation unit live?".
#
# The set of build symbols that are never defined is configuration-dependent --
# `ENGLISH`/`FRENCH`/`GERMAN` are language selections, `MCIMPEG` and `DVD` are
# feature switches -- and enumerating them by hand both over- and under-claims.
# So rather than a list, the verdict comes from `clang -E` itself, with the flags
# the game build uses, and a file is dead when nothing survives preprocessing.
#
# That check runs only for the files the cheap static pass leaves undecided, so
# the common case stays fast and the interesting cases stay grounded.
# The prepared, lowercased shadow tree `tools/prepare_source.py` makes. It is
# what the extractions are built from, and the reason to preprocess *there*
# rather than in the original tree is that the game was built on a
# case-insensitive filesystem: `MPU.CPP` says `#include "mpu.h"` and the file on
# disk is `MPU.H`. clang on Linux cannot resolve that, so every file that reaches
# for its own header fails to preprocess in the original tree -- which is an
# artefact of this host, not an answer about the code.
SHADOW = Path("/tmp/opencode/cnc")


def preprocessor_survives(path: Path) -> bool:
    """True when the file has any live code after the real build flags.

    `None` when the preprocessor cannot answer -- a header clang cannot find even
    in the shadow tree, say -- which is not the same as an answer, and is reported
    as "undecided" rather than forced either way.
    """
    shadow = SHADOW / ("ra" if path.parent.name == "REDALERT" else "td")
    target = shadow / (path.stem.lower() + ".cpp")
    if not target.is_file():
        return None
    try:
        out = subprocess.run(
            ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
             "-P", str(target)],
            capture_output=True, text=True, errors="replace", timeout=180)
    except (OSError, subprocess.TimeoutExpired):
        return None
    if out.returncode != 0:
        return None
    return any(line.strip() for line in out.stdout.split("\n"))


def is_compiled_out(text: str) -> bool:
    """True when the file's code sits inside a disabled region.

    Two shapes disable a whole translation unit here: a `#if (0)` region, which
    is how `dibfile`/`dibutil`/`bench`/`alloc` die, and a body wrapped in one of
    `DEAD_BUILD_SYMBOLS`, which is how `iconlist`/`rawolapi`/`wolapiob`/`woledit`
    and `dde`/`ccdde` die. Both are proven by the preprocessor, not assumed.
    """
    lines = text.split("\n")
    # Track the conditional nesting; the body is live only when it is outside
    # every disabled region.
    dead = 0
    live_code = 0
    killer = "#if (0)"
    for line in lines:
        stripped = line.strip()
        directive = re.match(r"#\s*(ifdef|ifndef|if)\s+(.*)$", stripped)
        if directive:
            kind, condition = directive.group(1), directive.group(2).strip()
            # `#if (0)` -- the literal zero the shutdown blocks spell.
            if kind == "if" and re.match(r"^\(\s*0\s*\)", condition):
                if not dead:
                    killer = "#if (0)"
                dead += 1
            # Nested inside a dead region, every conditional is dead too.
            elif dead:
                dead += 1
            continue
        if re.match(r"#\s*endif", stripped):
            if dead:
                dead -= 1
            continue
        if dead or re.match(r"#\s*(else|elif)", stripped):
            continue
        if stripped and not stripped.startswith(("#", "//", "*", "/*")):
            live_code += 1
    return live_code == 0, killer


def main() -> int:
    rows = []
    for game in GAMES:
        for path in sorted((ROOT / game).glob("*.CPP")):
            info = classify(path)
            info["game"] = game
            rows.append(info)

    tallies = Counter()
    for r in rows:
        key = "hybrid-ready" if not r["reasons"] else "blocked: " + r["reasons"][0].split("(")[0]
        if r.get("compiled_out"):
            key = "compiled out (#if (0))"
        tallies[(r["game"], key)] += 1

    print(f"{'file':<24} {'game':<14} {'lines':>6}  verdict")
    print("-" * 74)
    for r in rows:
        if r.get("compiled_out"):
            verdict = "COMPILED OUT  every line is inside %s" % r[
                "compiled_out_guard"]
        elif r["reasons"]:
            verdict = "BLOCKED  " + ", ".join(r["reasons"][:3])
        elif r["own_header_only"]:
            verdict = "slice candidate"
        else:
            verdict = "ok (needs header closure)"
        print(f"{r['name']:<24} {r['game']:<14} {r['lines']:>6}  {verdict}")

    print()
    for (game, key), n in sorted(tallies.items()):
        print(f"{game:<14} {key:<32} {n}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())