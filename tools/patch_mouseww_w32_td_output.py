#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP (cnc_mouseww_w32_td).

The normaliser drops the Destructible impl, taking ~WWMouseClass with
it; restore it from the shipped body (note: the shipped destructor does
not free EraseBuffer -- replicated). Stable names for the suffixed free
and stub functions. Width pin: DWORD callback/timeSetEvent parameters
are pinned to uint32_t in prepare. The own-mod header defines
tagPOINT/tagRECT with int32_t fields (the shared shim spells LONG as
host long, 64-bit), so cpp2rust emits the i32 tagPOINT itself; the
stub cursor globals and recorder API are pinned to int32_t in
prepare, so GetCursorPos writes i32 fields directly (no cast here).
"""
import re, sys
from pathlib import Path
NAMES = ("Block_Mouse", "Unblock_Mouse", "Process_Mouse", "Hide_Mouse", "Show_Mouse",
         "Conditional_Hide_Mouse", "Conditional_Show_Mouse", "Get_Mouse_State",
         "Set_Mouse_Cursor", "Get_Mouse_X", "Get_Mouse_Y",
         "InitializeCriticalSection", "DeleteCriticalSection", "EnterCriticalSection",
         "LeaveCriticalSection", "GetCursorPos", "timeBeginPeriod", "timeEndPeriod",
         "timeSetEvent", "timeKillEvent")
POSTLUDE = '''
impl WWMouseClass {
    pub unsafe fn destroy_mouse(this: *mut Self) {
        (*this).MouseUpdate += 1;
        if !((*this).MouseCursor).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseCursor,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if !((*this).MouseBuffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseBuffer,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if ((*this).TimerHandle != 0) {
            timeKillEvent((*this).TimerHandle);
            (*this).TimerHandle = 0;
        }
        timeEndPeriod((1000_u32).wrapping_div(60));
        DeleteCriticalSection(&raw mut (*this).MouseCriticalSection);
        WWMouseClass::Clear_Cursor_Clip(this);
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_MOUSEWW_W32_TD_Reset" in text, "recorder missing"
    assert "destroy_mouse" not in text, "destroy already present"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_MOUSEWW_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    # Own-header tagPOINT (int32_t fields) and int32_t stub cursor
    # globals are emitted by cpp2rust directly; assert the i32 layout
    # and direct GetCursorPos writes (no i64 recorder casts survive).
    assert "pub struct tagPOINT {\n    pub x: i32,\n    pub y: i32,\n}" in text, \
        "emitted tagPOINT i32 layout missing"
    for stub, field in (("StubCursorX_1", "x"), ("StubCursorY_2", "y")):
        old = "(*pt).%s = (*%s_get_mut());" % (field, stub)
        assert text.count(old) == 1, f"GetCursorPos {field} direct write missing"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
