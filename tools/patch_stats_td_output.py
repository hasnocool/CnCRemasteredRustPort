#!/usr/bin/env python3
"""Finish the ``stats_td`` translation: the timer's empty destructor hook.

``TIBERIANDAWN/STATS.CPP``'s live unit is four globals and two functions, and
the translation carries all of them:

* ``GameTimerInUse`` (``bool``, false), ``GameTimer`` (the shipped
  ``TimerClass``, constructed ``BT_SYSTEM`` without starting), ``GameEndTime``
  (``int32_t``, 0) and ``PacketLater`` (``void *``, null);
* ``Send_Statistics_Packet`` -- the whole body is ``#if (0)``, so the
  translation is empty, exactly as the shipped build compiles it;
* ``Register_Game_Start_Time`` and ``Register_Game_End_Time``, which drive
  ``GameTimer`` through ``Set(0, true)`` and ``Time()``.

The one residual is the translator's static-destructor registration. The
shipped ``~TimerClass(void){}`` is empty, so the normaliser emits
``register_static_destructor(|| { });`` inside ``GameTimer``'s initialiser; the
runtime symbol does not exist in this crate and there is nothing to run, so the
call is removed. Everything else in the file is the unit and is left alone.

The assertions are the shape: the four statics, the three functions, the
``TimerClass`` fields and the four methods the unit reaches.

Usage: patch_stats_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STATICS = ("pub static GameTimerInUse_8:", "pub static GameTimer_9:",
           "pub static GameEndTime_10:", "pub static PacketLater_11:")
FUNCTIONS = ("pub unsafe fn Send_Statistics_Packet_12(",
             "pub unsafe fn Register_Game_Start_Time_13(",
             "pub unsafe fn Register_Game_End_Time_14(")
METHODS = ("pub unsafe fn construct(", "pub unsafe fn Time(",
           "pub unsafe fn Start(", "pub unsafe fn Set(")
FIELDS = ("Started: i32", "Accumulated: i32", "TickType: BaseTimerEnum")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct TimerClass" not in text:
        raise SystemExit("patch_stats_td_output: `TimerClass` is missing")
    for field in FIELDS:
        if field not in text:
            raise SystemExit(
                "patch_stats_td_output: `TimerClass` field `%s` is missing -- "
                "the class is not the shipped 32-bit clock" % field)
    for method in METHODS:
        if method not in text:
            raise SystemExit(
                "patch_stats_td_output: `TimerClass` method `%s` is missing -- "
                "the unit's two functions call it" % method)
    for static in STATICS:
        if static not in text:
            raise SystemExit(
                "patch_stats_td_output: `%s` is missing -- it is one of the "
                "unit's four globals" % static)
    for function in FUNCTIONS:
        if function not in text:
            raise SystemExit(
                "patch_stats_td_output: `%s` is missing" % function)

    # The normaliser forces each static in `__cpp2rust_init_globals` with a
    # dereference. That is a move for a non-`Copy` value, and `TimerClass` is
    # only `Clone`; forcing it through the reference is the same initialisation.
    if "*GameTimer_9_get();" not in text:
        raise SystemExit(
            "patch_stats_td_output: the init-forcing dereference of `GameTimer` "
            "is not the shape this patch fixes")
    text = text.replace("*GameTimer_9_get();", "GameTimer_9_get();", 1)

    text, removed = re.subn(
        r"\n\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)
    if removed == 0:
        raise SystemExit(
            "patch_stats_td_output: no `register_static_destructor` call to "
            "remove -- the translation is not the shape this patch documents")
    if "register_static_destructor" in text:
        raise SystemExit(
            "patch_stats_td_output: a `register_static_destructor` call "
            "survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_stats_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_stats_td_output: %d bytes written to %s (four statics, three "
          "functions, the TimerClass closure; %d empty destructor hook(s) "
          "removed)" % (len(text), dest, removed))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
