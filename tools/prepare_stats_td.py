#!/usr/bin/env python3
"""Prepare the ``stats_td`` extraction for cpp2rust.

``TIBERIANDAWN/STATS.CPP`` is the game's internet-statistics module. Measured
with ``tools/measure_units.py --defines shipped``: **30 own live lines**, and
the only ``*Class`` name it reaches is **``TimerClass``**. Almost all of the
file -- ``Send_Statistics_Packet`` -- is inside ``#if (0)``, so the live unit is
four globals and two functions::

    bool        GameTimerInUse = false;
    TimerClass  GameTimer;
    long        GameEndTime;
    void       *PacketLater = NULL;

    void Register_Game_Start_Time(void);
    void Register_Game_End_Time(void);

What the pre-pass does:

1. routes ``function.h`` at ``statstub.h``, which carries the Tiberian Dawn
   ``TimerClass`` narrowed to the members this unit reaches, the ``BOOL`` and
   ``HINSTANCE`` spellings the file uses, and the harness's clock counters;
2. drops ``tcpip.h``, ``packet.h`` and ``ccdde.h``. Every name they contribute
   is inside the ``#if (0)`` body -- ``PacketClass``, ``DDEServerClass``,
   ``ConnectionLost`` -- and none survives the preprocessor. The assertion below
   is on the *preprocessed* output, which is the only place that can be proved;
3. pins ``GameEndTime`` to ``int32_t``. The shipped ``long`` is four bytes on
   Win32 and eight on this host, and the timer values it holds are 32-bit;
4. asserts the ``#if (0)`` guard and its body are still in the source -- the
   extraction is the shipped file, not a slice of it -- and that the live output
   names the four globals, the two functions and ``TimerClass`` and nothing else
   from the object model.

Idempotent: every rewrite is guarded on the shipped spelling and every
assertion checks the post state.

Usage: prepare_stats_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "stats_td"

STUB = '#include "statstub.h"'
UMBRELLAS = ('#include\t"function.h"', '#include "function.h"',
             '#include\t"FUNCTION.H"', '#include "FUNCTION.H"')
DROPPED = ("tcpip.h", "packet.h", "ccdde.h")

GLOBALS = ("GameTimerInUse", "GameTimer", "GameEndTime", "PacketLater")
FUNCTIONS = ("Register_Game_Start_Time", "Register_Game_End_Time",
             "Send_Statistics_Packet")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-P",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), str(root / "stats.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_stats_td: preprocessing failed:\n"
                         + (out.stderr or out.stdout).strip()[:4000])
    return out.stdout


def compile_check(root: Path) -> None:
    for name in ("stats.cpp", "statsstub.cpp"):
        out = Path("/tmp/cnc_stats_td_prepare_%s.o" % name.replace(".", "_"))
        proc = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I.", "-c", name, "-o", str(out)],
            cwd=root, capture_output=True, text=True, errors="replace",
            timeout=120)
        if proc.returncode != 0:
            raise SystemExit(
                "prepare_stats_td: %s does not compile:\n%s"
                % (name, (proc.stderr or proc.stdout).strip()[:4000]))
        try:
            out.unlink()
        except FileNotFoundError:
            pass


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_stats_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("stats.cpp", "statstub.h", "statsstub.cpp"):
        if not (root / name).exists():
            raise SystemExit(
                "prepare_stats_td: %s is missing" % (root / name))

    cpp = root / "stats.cpp"
    text = cpp.read_text()
    for umbrella in UMBRELLAS:
        if umbrella in text:
            text = text.replace(umbrella, STUB, 1)
            break
    for header in DROPPED:
        text = re.sub(r'#include\s*"%s"\s*\n' % re.escape(header), "", text)
    # The shipped `long` is four bytes on Win32; every live timer value is
    # 32-bit, so pin it the way `mp.h`'s `digit` is pinned.
    text = re.sub(r"^long(\s+)GameEndTime;", r"int32_t\1GameEndTime;", text,
                  flags=re.M)
    cpp.write_text(text)

    source = strip_comments(cpp.read_text())
    for header in DROPPED:
        if '#include "%s"' % header in source:
            raise SystemExit(
                "prepare_stats_td: %s is still included" % header)
    for umbrella in ("function.h", "FUNCTION.H"):
        if umbrella in source:
            raise SystemExit(
                "prepare_stats_td: the source still includes `%s`" % umbrella)
    if not re.search(r"^int32_t\s+GameEndTime;", source, re.M):
        raise SystemExit(
            "prepare_stats_td: `GameEndTime` is not pinned to int32_t")

    # The extraction is the shipped file: the `#if (0)` guard and the dead
    # statistics body are still there, and the preprocessor is what removes them.
    if "#if (0)" not in source:
        raise SystemExit(
            "prepare_stats_td: the `#if (0)` guard is missing -- the extraction "
            "is not the shipped file")
    for dead in ("PacketClass", "DDEServerClass", "HouseClass"):
        if dead not in source:
            raise SystemExit(
                "prepare_stats_td: `%s` is missing from the source -- the dead "
                "statistics body was trimmed" % dead)

    # The live closure, measured on the preprocessed output: the four globals,
    # the three functions and `TimerClass`, and nothing else from the model.
    live = preprocess(root)
    for name in GLOBALS + FUNCTIONS:
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_stats_td: `%s` is not in the live output" % name)
    if not re.search(r"\bTimerClass\b", live):
        raise SystemExit("prepare_stats_td: `TimerClass` is not in the live output")
    for dead in ("HouseClass", "PacketClass", "DDEServerClass",
                 "ConnectionLost"):
        if re.search(r"\b%s\b" % re.escape(dead), live):
            raise SystemExit(
                "prepare_stats_td: `%s` survived preprocessing -- the closure is "
                "wider than the measurement" % dead)

    # The stub carries the class the unit drives.
    stub = strip_comments((root / "statstub.h").read_text())
    for needed in ("class TimerClass", "BaseTimerEnum", "int32_t Set(",
                   "int32_t Time(", "TimerSystemOn", "StatsStubSystemTicks"):
        if needed not in stub:
            raise SystemExit(
                "prepare_stats_td: statstub.h does not carry `%s`" % needed)

    compile_check(root)
    print("prepare_stats_td: function.h routed at the TimerClass stub, the "
          "three dead includes dropped, GameEndTime pinned to int32_t, the "
          "#if (0) body intact, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
