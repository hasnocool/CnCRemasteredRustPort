#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/TIMERINI.CPP (cnc_timerini_w32_td).

The normaliser drops the Destructible impl, taking ~WinTimerClass with
it; restore it from the shipped body. The TickCount/CountDown globals'
static-destructor registrations and init touches are dropped/derefed
like session's (no such runtime helper; the classes are not Copy). Stable names for the suffixed
unit, stub and recorder functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Timer_Callback", "timeBeginPeriod", "timeEndPeriod", "timeSetEvent", "timeKillEvent", "GetLastError", "OutputDebugString")
POSTLUDE = '''
impl WinTimerClass {
    pub unsafe fn destroy_wintimer(this: *mut Self) {
        if ((*this).TimerHandle != 0) {
            timeKillEvent((*this).TimerHandle);
            (*this).TimerHandle = 0;
        }
        *TimerSystemOn_1_get_mut() = 0;
        timeEndPeriod((1000_u32).wrapping_div((*this).Frequency));
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_TIMERINI_W32_TD_Reset" in text, "recorder missing"
    assert "destroy_wintimer" not in text, "destroy already present"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_TIMERINI_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    for old_dtor in ("        register_static_destructor(|| {\n            });\n",
                     "            register_static_destructor(|| {\n                });\n"):
        assert text.count(old_dtor) == 1, "static destructor registration"
        text = text.replace(old_dtor, "")
    for touch in ("    *TickCount_2_get();\n", "    *CountDown_3_get();\n"):
        assert text.count(touch) == 1, "init touch"
        text = text.replace(touch, touch.replace("*", "", 1))
    old_sprintf = "Box::new([(unsafe { GetLastError() }).into()])"
    assert text.count(old_sprintf) == 1, "sprintf arg site"
    text = text.replace(old_sprintf, "Box::new([((unsafe { GetLastError() }) as i32).into()])")
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
