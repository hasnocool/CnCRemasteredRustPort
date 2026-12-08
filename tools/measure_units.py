#!/usr/bin/env python3
"""Measure a C&C unit the way the migration plan's protocol pins it: own live
lines and the ``*Class`` set, with the umbrella measurement that calibrates them.

This is the repo tool for GAP-9 (plan todo 2).  It reproduces, per unit:

  * **own live lines** -- non-blank lines attributed to the unit's own ``.cpp``
    by clang's line markers in the preprocessed output (``clang -E`` *without*
    ``-P``).  This is the method that reproduces the repo's five published
    counts exactly (``FACE.CPP`` 67, ``INTRO.CPP`` 4, ``NULLDLG.CPP`` 1,
    ``CCMPATH.CPP`` 16, ``CCTEN.CPP`` 35) and turret's 3541/3549.  The raw
    ``clang -E -P | grep -c .`` non-blank count is the **expansion** figure and
    is never reported as own live lines.
  * **the ``*Class`` set** -- identifiers matching ``/[A-Z][A-Za-z0-9_]*Class\\b/``
    reaching the unit in its own live lines, umbrella stripped.
  * **two expansion figures** -- the full expansion (umbrella on) and the
    umbrella-stripped expansion (an empty ``function.h`` stub, the manoeuvre
    ``tools/prepare_face.py`` performs), both labelled so they can never be
    mistaken for own live lines.

Protocol (baked in):

  1. ``tools/prepare_source.py`` builds a lowercased shadow tree per game under
     ``/tmp/opencode/measure_units`` (idempotent; ``--fresh`` rebuilds).  The
     vendor tree is never touched.
  2. clang preprocesses the unit inside the shadow tree::

       clang++ -x c++ -std=gnu++14 -E <defines> -UBIG_ENDIAN -P
               -I. -isystem win32lib -isystem <repo>/cpp/win32shim
               -I<repo>/cpp/measure_stubs <unit>

     (``-P`` for the expansion figures, without it for the line-marker run.)
  3. The **contested point**, settled by measurement on the protocol host
     (2026-12): ``-UBIG_ENDIAN`` *alone* does NOT preprocess a Red Alert
     umbrella unit -- clang ships its own builtin ``endian.h`` wrapper, which
     re-defines ``BIG_ENDIAN`` after the ``-U``, and ``DEFINES.H:562``'s
     ``#ifdef BIG_ENDIAN`` turns ``#if SLUFF_BITS`` (``sizeof`` inside a
     preprocessor expression) fatal at ``defines.h:563``.  The fix that works
     is the audit's shadowing ``endian.h`` (``#include_next <endian.h>`` then
     ``#undef BIG_ENDIAN/LITTLE_ENDIAN/PDP_ENDIAN``) shipped FIRST on the
     include path in ``cpp/measure_stubs``.  The tool bakes in **both**: the
     ``-U`` (harmless, and documents the intent) plus the shadow header.

Units resolve case-insensitively against the vendor tree -- ``REDALERT/STATS.CPP``
or a bare ``face.cpp`` (if a bare name exists in both games, both are reported,
``REDALERT`` first).  Preprocess failures exit non-zero with clang's first
error named (e.g. the ``defines.h:563`` ``SLUFF_BITS`` one).

Usage:
    python3 tools/measure_units.py --validate
    python3 tools/measure_units.py face.cpp
    python3 tools/measure_units.py --defines shipped REDALERT/STATS.CPP
"""

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
VENDOR = REPO / "CnC_Remastered_Collection"
DEFAULT_RUN_DIR = Path("/tmp/opencode/measure_units")
STUB_DIR = REPO / "cpp" / "measure_stubs"

GAMES = ("REDALERT", "TIBERIANDAWN")

# The five published counts this protocol is calibrated against
# (docs/hybrid-migration.md:2067, :2101, :2105, :2499, :2500).
PUBLISHED = (
    ("REDALERT", "FACE.CPP", 67),
    ("REDALERT", "INTRO.CPP", 4),
    ("REDALERT", "NULLDLG.CPP", 1),
    ("REDALERT", "CCMPATH.CPP", 16),
    ("REDALERT", "CCTEN.CPP", 35),
)

# The shipped release .vcxproj strings (per game; ENGLISH is Red Alert's).
SHIPPED_DEFINES = {
    "REDALERT": ("TRUE_FALSE_DEFINED", "ENGLISH", "WIN32", "NDEBUG",
                 "_WINDOWS", "_USRDLL", "REDALERT_EXPORTS"),
    "TIBERIANDAWN": ("TRUE_FALSE_DEFINED", "WIN32", "NDEBUG", "_WINDOWS",
                     "_USRDLL", "TIBERIANDAWN_EXPORTS"),
}

MARKER_RE = re.compile(r'^# (\d+) "([^"]*)"')
CLASS_RE = re.compile(r"[A-Z][A-Za-z0-9_]*Class\b")


class MeasureError(Exception):
    """A named, non-zero exit: no half-written output, a reason on stderr."""

    def __init__(self, reason: str, code: int = 1):
        super().__init__(f"measure_units: {reason}")
        self.code = code


def fail(reason: str, code: int = 1) -> MeasureError:
    return MeasureError(reason, code)


# ---------------------------------------------------------------------------
# Shadow trees
# ---------------------------------------------------------------------------

def tree_fingerprint(game: str) -> str:
    """sha256 over (relative path, size) of the vendor game tree."""
    h = hashlib.sha256()
    src = VENDOR / game
    for path in sorted(src.rglob("*")):
        if path.is_file():
            h.update(str(path.relative_to(src)).encode())
            h.update(str(path.stat().st_size).encode())
    return h.hexdigest()


def prepare_tree(game: str, out: Path, fresh: bool) -> Path:
    """Build (or reuse) the lowercased shadow tree for one game."""
    stamp = out / ".measure_units_stamp"
    want = f"game={game}\nrepo={VENDOR}\nfingerprint={tree_fingerprint(game)}\n"
    if not fresh and stamp.exists() and stamp.read_text() == want \
            and (out / "function.h").exists():
        return out
    if out.exists():
        shutil.rmtree(out)
    proc = subprocess.run(
        [sys.executable, str(REPO / "tools" / "prepare_source.py"),
         "--game", game, "--out", str(out)],
        capture_output=True, text=True, timeout=600)
    if proc.returncode != 0:
        raise fail(f"prepare_source.py failed for {game}: "
                   f"{(proc.stderr or proc.stdout).strip()[:400]}")
    stamp.write_text(want)
    return out


def build_trees(game: str, run_dir: Path, fresh: bool) -> tuple[Path, Path]:
    """The full tree, and the umbrella-stripped twin (empty function.h)."""
    full = prepare_tree(game, run_dir / (game.lower() + "-full"), fresh)
    strip = prepare_tree(game, run_dir / (game.lower() + "-strip"), fresh)
    function_h = strip / "function.h"
    if function_h.exists() and function_h.stat().st_size != 0:
        function_h.write_bytes(b"")
    return full, strip


# ---------------------------------------------------------------------------
# The protocol
# ---------------------------------------------------------------------------

def clang_command(defines: tuple[str, ...], p_flag: bool, stub_dir: Path,
                  unit: str) -> list[str]:
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-E"]
    cmd += [f"-D{d}" for d in defines]
    cmd.append("-UBIG_ENDIAN")
    if p_flag:
        cmd.append("-P")
    cmd += ["-I.", "-isystem", "win32lib",
            "-isystem", str(REPO / "cpp" / "win32shim"),
            "-I", str(stub_dir), unit]
    return cmd


def preprocess(tree: Path, unit: str, defines: tuple[str, ...], p_flag: bool,
               stub_dir: Path, timeout: int) -> str:
    env = dict(os.environ, LC_ALL="C")
    cmd = clang_command(defines, p_flag, stub_dir, unit)
    try:
        proc = subprocess.run(cmd, cwd=tree, capture_output=True, text=True,
                              errors="replace", timeout=timeout, env=env)
    except subprocess.TimeoutExpired:
        raise fail(f"preprocessing {unit} exceeded the {timeout}s timeout "
                   f"(--timeout); the tool never hangs without a guard")
    if proc.returncode != 0:
        detail = named_error(proc.stderr) or proc.stderr.strip()[:200] \
            or f"clang exit {proc.returncode}"
        raise fail(f"preprocessing {unit} failed: {detail}")
    return proc.stdout


def named_error(stderr: str) -> str:
    """clang's first diagnostic, verbatim -- the named reason."""
    for line in stderr.splitlines():
        if "error:" in line or "fatal error:" in line:
            return line.strip()
    return ""


def own_live_lines(preprocessed: str, unit: str) -> int:
    """Non-blank lines clang attributes to the unit's own .cpp (line markers)."""
    current = None
    count = 0
    target = unit.replace("\\", "/").lower()
    for line in preprocessed.splitlines():
        m = MARKER_RE.match(line)
        if m:
            current = m.group(2).replace("\\", "/").lower()
            current = current[2:] if current.startswith("./") else current
            continue
        if current == target and line.strip():
            count += 1
    return count


def classes_in(preprocessed: str, unit: str) -> list[str]:
    current = None
    found: set[str] = set()
    target = unit.replace("\\", "/").lower()
    for line in preprocessed.splitlines():
        m = MARKER_RE.match(line)
        if m:
            current = m.group(2).replace("\\", "/").lower()
            current = current[2:] if current.startswith("./") else current
            continue
        if current == target:
            found.update(CLASS_RE.findall(line))
    return sorted(found)


# ---------------------------------------------------------------------------
# Unit resolution (case-insensitive, Windows semantics)
# ---------------------------------------------------------------------------

def resolve_unit(arg: str) -> list[tuple[str, str]]:
    """-> [(game, unit-relative-to-tree), ...] in canonical upper-case game."""
    text = arg.replace("\\", "/").strip()
    if os.path.isdir(arg):
        raise fail(f"'{arg}' is a directory, not a .cpp unit", 2)
    if not text.lower().endswith(".cpp"):
        raise fail(f"'{arg}' is not a .cpp unit name", 2)
    parts = text.split("/")
    games = [g for g in GAMES if g.lower() == parts[0].lower()] \
        if len(parts) > 1 else list(GAMES)
    name = parts[-1].lower()
    hits = []
    for game in games:
        candidate = VENDOR / game / name
        if candidate.is_file():
            hits.append((game, name))
        else:
            matches = [p for p in (VENDOR / game).iterdir()
                       if p.is_file() and p.name.lower() == name]
            hits.extend((game, m.name.lower()) for m in matches)
    if not hits:
        raise fail(f"unit '{arg}' does not exist in "
                   f"{' or '.join(games)} (case-insensitive)", 2)
    return hits


# ---------------------------------------------------------------------------
# Measurement
# ---------------------------------------------------------------------------

def measure_one(game: str, unit: str, defines_mode: str, run_dir: Path,
                stub_dir: Path, timeout: int, fresh: bool) -> str:
    defines = (SHIPPED_DEFINES[game] if defines_mode == "shipped"
               else ("TRUE_FALSE_DEFINED",))
    full, strip = build_trees(game, run_dir, fresh)
    # Own live lines + classes: line-marker runs (no -P) on both trees.
    out_strip = preprocess(strip, unit, defines, False, stub_dir, timeout)
    own_strip = own_live_lines(out_strip, unit)
    classes = classes_in(out_strip, unit)
    own_full = own_live_lines(preprocess(full, unit, defines, False,
                                         stub_dir, timeout), unit)
    # The two expansion figures (-P non-blank), labelled so they can never
    # be mistaken for own live lines.
    full_exp = sum(1 for l in preprocess(full, unit, defines, True,
                                         stub_dir, timeout).splitlines()
                   if l.strip())
    strip_exp = sum(1 for l in preprocess(strip, unit, defines, True,
                                          stub_dir, timeout).splitlines()
                    if l.strip())
    lines = [f"{game}/{unit.upper()}: {own_strip} own live lines; "
             f"classes: {classes if classes else '[]'}"]
    if own_full != own_strip:
        lines.append(f"  note: own live lines with umbrella on: {own_full}")
    lines.append(f"  umbrella-stripped expansion (NOT own lines): {strip_exp}")
    lines.append(f"  full expansion, umbrella on (NOT own lines): {full_exp}")
    return "\n".join(lines)


def validate(defines_mode: str, run_dir: Path, stub_dir: Path, timeout: int,
             fresh: bool) -> int:
    print("validating the protocol against the five published counts "
          "(REDALERT; docs/hybrid-migration.md:2067,:2101,:2105,:2499,:2500):")
    ok = True
    for game, unit, published in PUBLISHED:
        defines = (SHIPPED_DEFINES[game] if defines_mode == "shipped"
                   else ("TRUE_FALSE_DEFINED",))
        full, strip = build_trees(game, run_dir, fresh)
        # The shadow tree is lowercased end to end.
        shadow_unit = unit.lower()
        own = own_live_lines(preprocess(strip, shadow_unit, defines, False,
                                        stub_dir, timeout), shadow_unit)
        mark = "ok" if own == published else "MISMATCH"
        if own != published:
            ok = False
        print(f"  {game}/{unit}: {own} own live lines "
              f"(published {published}) [{mark}]")
    if ok:
        print("validate: all five published counts reproduce exactly")
        return 0
    print("validate: FAILED -- a count differs from the published record",
          file=sys.stderr)
    return 1


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------

def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("units", nargs="*",
                        help=".cpp units, e.g. REDALERT/STATS.CPP or face.cpp")
    parser.add_argument("--validate", action="store_true",
                        help="reproduce the five published counts "
                             "(FACE 67, INTRO 4, NULLDLG 1, CCMPATH 16, "
                             "CCTEN 35); exit 0 only if all match exactly")
    parser.add_argument("--defines", choices=("true-false", "shipped"),
                        default="true-false",
                        help="true-false: -DTRUE_FALSE_DEFINED (the protocol "
                             "default).  shipped: the release .vcxproj string "
                             "TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;"
                             "_WINDOWS;_USRDLL;REDALERT_EXPORTS "
                             "(TIBERIANDAWN without ENGLISH)")
    parser.add_argument("--run-dir", type=Path, default=DEFAULT_RUN_DIR,
                        help="scratch root for the shadow trees "
                             "(default /tmp/opencode/measure_units)")
    parser.add_argument("--stub-dir", type=Path, default=STUB_DIR,
                        help="stub headers dir, searched FIRST on the "
                             "include path (ships the shadowing endian.h)")
    parser.add_argument("--timeout", type=int, default=120,
                        help="per-clang-run timeout in seconds (default 120)")
    parser.add_argument("--fresh", action="store_true",
                        help="rebuild the shadow trees even if stamped")
    args = parser.parse_args()

    if not args.stub_dir.is_dir():
        raise fail(f"stub dir {args.stub_dir} does not exist", 2)
    if not any(VENDOR / g for g in GAMES):
        raise fail(f"vendor tree {VENDOR} not found", 2)

    args.run_dir.mkdir(parents=True, exist_ok=True)
    try:
        if args.validate:
            return validate(args.defines, args.run_dir, args.stub_dir,
                            args.timeout, args.fresh)
        if not args.units:
            parser.error("no units given (or use --validate)")
        reports = []
        for arg in args.units:
            for game, unit in resolve_unit(arg):
                reports.append(measure_one(game, unit, args.defines,
                                           args.run_dir, args.stub_dir,
                                           args.timeout, args.fresh))
        print("\n".join(reports))
        return 0
    except MeasureError as err:
        print(err, file=sys.stderr)
        return err.code


if __name__ == "__main__":
    raise SystemExit(main())
