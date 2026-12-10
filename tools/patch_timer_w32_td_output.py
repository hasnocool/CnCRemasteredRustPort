#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/TIMER.CPP (cnc_timer_w32_td).

  * the StubWinTimer static-destructor registration (no such runtime
    helper in the generated crate; the destructor body is empty);
  * `*StubWinTimer_4_get();` in init-globals: WinTimerClass is not Copy,
    so the forced-init touch drops the deref.
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "TimerClass" in text and "Get_Ticks" in text, "TimerClass missing"
    assert "CNC_TIMER_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_TIMER_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    old_dtor = "            register_static_destructor(|| {\n                });\n"
    assert text.count(old_dtor) == 1, "static destructor registration"
    text = text.replace(old_dtor, "")
    old_touch = "    *StubWinTimer_4_get();\n"
    assert text.count(old_touch) == 1, "StubWinTimer init touch"
    text = text.replace(old_touch, "    StubWinTimer_4_get();\n")
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
