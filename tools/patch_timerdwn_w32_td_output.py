#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP (cnc_timerdwn_w32_td).

cpp2rust flattens the private TimerClass base away: the generated
CountDownTimerClass carries only DelayTime, so base-class writes through
a CountDownTimerClass pointer would land at the wrong offsets (and out of
the allocation). Restore the shipped layout -- Started, Accumulated,
TickType, then DelayTime -- and cast `this` at base-class call sites.
The constructors also call the base TimerClass construct the shipped
code runs first (cpp2rust omits it). Stable names for the suffixed
recorder controls.
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "CountDownTimerClass" in text, "CountDownTimerClass missing"
    old_struct = "pub struct CountDownTimerClass {\n    DelayTime: i32,\n}"  # cnc_long pin: long -> i32
    assert text.count(old_struct) == 1, "CountDownTimerClass struct shape"
    text = text.replace(old_struct,
        "pub struct CountDownTimerClass {\n    Started: i32,\n    Accumulated: i32,\n    TickType: BaseTimerEnum,\n    DelayTime: i32,\n}")
    text = re.sub(r"(?<![A-Za-z0-9_])TimerClass::(Reset|Stop|Start|Time|Set)\(this(?=[,)])", r"TimerClass::\1(this as *mut TimerClass", text)
    old_c1 = "        (&raw mut (*this).DelayTime).write(0_i32);\n        (unsafe { CountDownTimerClass::Set(this, set, on) });"
    assert text.count(old_c1) == 1, "construct_1 body"
    text = text.replace(old_c1, "        (&raw mut (*this).DelayTime).write(0_i32);\n        (unsafe { TimerClass::construct(this as *mut TimerClass, timer, on) });\n        (unsafe { CountDownTimerClass::Set(this, set, on) });")
    old_c2 = "        (&raw mut (*this).DelayTime).write(0_i32);\n        (*this).DelayTime = 0;"
    assert text.count(old_c2) == 1, "construct_2 body"
    text = text.replace(old_c2, "        (&raw mut (*this).DelayTime).write(0_i32);\n        (unsafe { TimerClass::construct(this as *mut TimerClass, timer, 0) });\n        (*this).DelayTime = 0;")
    text = re.sub(r"\b(CNC_TIMERDWN_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
