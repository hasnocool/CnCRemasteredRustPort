#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``MouseClass`` translation
needs.

``REDALERT/MOUSE.CPP`` is the Red Alert mouse: the animation control table, the
shape override/revert path, the small-pointer switch, the per-frame ``AI``
animation step, ``One_Time``'s ``MOUSE.SHP`` load, and ``Init_Clear``'s reset.
Measured: 132 own live lines. The closure is in
``cpp/extracted/mouse/mousestub.h`` / ``mousestub.cpp``.

What this post-pass does, and why:

1. **Rebinds the three base calls the flattening made recursive.** cpp2rust
   lowers ``ScrollClass::One_Time()``, ``ScrollClass::Init_Clear()`` and
   ``ScrollClass::AI(input, x, y)`` to ``self.One_Time()`` /
   ``self.Init_Clear()`` / ``self.AI(...)`` because the flattened struct has no
   base. Left alone they are infinite recursion; they are rebound onto the
   crate's base recorders.
2. **Supplies the closure hooks declared in the stub header.** The stub bodies
   live in ``mousestub.cpp`` (the C++ reference), so the translation has calls
   without definitions: ``Get_Ticks``, ``Load_Alloc_Data``, ``MFCD::Retrieve``,
   ``RawFileClass``'s constructor and ``Is_Available``, ``Extract_Shape`` and
   ``Set_Mouse_Cursor``. Each is defined here over the crate's recorders.
3. **Exposes the shipped surface** the wrapper and harness read: the four
   ``MouseClass`` fields, the private ``MouseStruct`` entries, and the methods.
4. **Pins the shipped values before any rewrite**:
   ``MOUSE_NORMAL`` 0, ``MOUSE_AREA_GUARD`` 32, ``MOUSE_COUNT`` **42** (the
   ``MouseControl`` bound, ``MOUSE_CHRONO_DEST`` 41), the table entries the
   harness pins (``MOUSE_NORMAL`` ``{0,1,0,80,0,0}``, ``MOUSE_ENTER``
   ``{113,3,4,142,14,11}``, ``MOUSE_DEPLOY`` ``{59,9,4,-1,14,11}``,
   ``MOUSE_AREA_GUARD`` ``{147,1,0,146,14,11}``), the two ``assert`` sites, and
   the exact four own fields. The two hotspot expressions stay the shipped
   ``WD/2`` and ``HT/2`` (29/2, 23/2), not folded numbers.

The shipped constructor is re-supplied as ``MouseClass::construct``: the
normaliser drops cpp2rust's ``DefaultConstructibleUnsafe`` body.

Usage: patch_mouse_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("Bits", "CurrentMouseShape", "NormalMouseShape", "Frame")

METHODS = (
    "Set_Default_Mouse", "Revert_Mouse_Shape", "Mouse_Small",
    "Override_Mouse_Shape", "One_Time", "Init_Clear", "AI", "Get_Mouse_Shape",
)

HOOKS = '''

// ---------------------------------------------------------------------------
// The closure the stub header declares and `mousestub.cpp` defines for the C++
// reference. These route the translated calls onto the crate's recorders.
// ---------------------------------------------------------------------------

unsafe fn Get_Ticks_0() -> i32 {
    crate::rec_ticks() as i32
}

unsafe fn Load_Alloc_Data_4(_file: *mut RawFileClass) -> *mut c_void {
    crate::rec_load_alloc_data()
}

unsafe fn Set_Mouse_Cursor_5(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    crate::rec_set_mouse_cursor(hotx, hoty, cursor)
}

unsafe fn Extract_Shape_6(buffer: *const c_void, shape: i32) -> *mut c_void {
    crate::rec_extract_shape(buffer, shape)
}

impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, filename: *const c_char) {
        (*this).Name = filename;
        crate::rec_file_name(filename);
    }

    pub unsafe fn Is_Available(&mut self, _forced: i32) -> i32 {
        crate::rec_file_available()
    }
}

impl MFCD {
    pub unsafe fn Retrieve(filename: *const c_char) -> *const c_void {
        crate::rec_mix_retrieve(filename)
    }
}
'''

ACCESSORS = '''

/// `MouseClass::MouseClass(void)` (`MOUSE.CPP:68-73`). cpp2rust emitted it as
/// a `DefaultConstructibleUnsafe` impl, which the normaliser drops. The shipped
/// game object has static storage, so the fields the constructor does not name
/// are zero; the body below zeroes them and then performs the shipped two shape
/// stores. The shipped constructor does not touch the animation timer.
impl MouseClass {
    pub unsafe fn construct(this: *mut Self) {
        // `MOUSE.H:101`'s `IsSmall:1` lives in the packed `Bits` word
        // (see the --bitfields manifest in prepare_mouse.py), so the
        // constructor clears it through the generated setter.
        (*this).set_IsSmall(0_u32);
        (*this).CurrentMouseShape = 0;
        (*this).NormalMouseShape = 0;
        (*this).Frame = 0_i32;
        (*this).CurrentMouseShape = MouseType_MOUSE_NORMAL;
        (*this).NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
}

/// The shipped surface the wrapper and harness read. cpp2rust keeps the C++
/// fields private, so the accessors live beside the struct.
impl MouseClass {
    pub unsafe fn current_shape(&self) -> MouseType {
        self.CurrentMouseShape
    }

    pub unsafe fn normal_shape(&self) -> MouseType {
        self.NormalMouseShape
    }

    pub unsafe fn is_small(&self) -> u32 {
        self.get_IsSmall()
    }

    pub unsafe fn frame(&self) -> i32 {
        self.Frame
    }
}

/// Test/fixture reset of a `CDTimerClass<SystemTimerClass>` at the current
/// tick, which is what the shipped `Timer = 0` static initialisation and the
/// C++ harness's `Timer = CDTimerClass<SystemTimerClass>()` both construct.
pub unsafe fn test_reset_timer() {
    let mut value: CDTimerClass_SystemTimerClass_ = std::mem::zeroed();
    CDTimerClass_SystemTimerClass_::construct(&raw mut value, 0_u32);
    *Timer_3_get_mut() = value;
}

/// The loaded-shapes pointer alone, for the differential harness's per-case
/// reset.
pub unsafe fn test_reset_shapes() {
    *MouseShapes_1_get_mut() = std::ptr::null();
}

/// Test/fixture reset of the process-global statics (the shipped `startup`
/// flag, the shapes pointer and the animation timer). The differential harness
/// does not use it -- it drives the C++ reference's own function-local
/// `startup` in lockstep -- but the crate's tests need a known start regardless
/// of order.
pub unsafe fn test_reset_statics() {
    *startup_7_get_mut() = false;
    *MouseShapes_1_get_mut() = std::ptr::null();
    test_reset_timer();
}
'''


def make_public_fields(text: str) -> str:
    start = text.index("pub struct MouseClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    new_body = re.sub(r"(?m)^    (\w+:)", r"    pub \1", body)
    return text[:start] + new_body + text[end:]


def make_public_methods(text: str) -> str:
    # Every `impl MouseClass` block, not just the first: the bitfield
    # pass inserts its own accessor impl right after the struct, ahead of
    # the translated method impl.
    out = []
    pos = 0
    while True:
        start = text.find("impl MouseClass {", pos)
        if start < 0:
            out.append(text[pos:])
            break
        end = text.index("\n}\n", start)
        body = text[start:end]
        body = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", body)
        out.append(text[pos:start])
        out.append(body)
        pos = end
    return "".join(out)


def entry(start_frame, count, rate, small, x, y):
    number = lambda value: "%d_i32" % value if value < 0 else "%d" % value
    return (
        "StartFrame: %d,\n                FrameCount: %d,\n"
        "                FrameRate: %d,\n                SmallFrame: %s,\n"
        "                X: %s,\n                Y: %s,"
        % (start_frame, count, rate, number(small), x, y))


def assert_shape(text: str) -> None:
    if "pub struct MouseClass {" not in text:
        raise SystemExit("patch_mouse_output: the MouseClass struct is missing")

    start = text.index("pub struct MouseClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_mouse_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_mouse_output: MouseClass does not carry exactly the four "
            "shipped fields")

    # --- packed MOUSE.H bitfield word guard --------------------------------
    # The normalize --bitfields pass (manifest from prepare_mouse.py)
    # lowered MOUSE.H:101's `unsigned IsSmall:1` into one `pub Bits: u32`
    # word with get_/set_ accessors on MouseClass. Assert the packed shape
    # so a manifest or pass regression fails here.
    if "pub Bits: u32," not in body:
        raise SystemExit(
            "patch_mouse_output: MouseClass does not carry the packed Bits word")
    for acc in ("get_IsSmall", "set_IsSmall"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_mouse_output: the bitfield accessor %s is missing" % acc)
    if re.search(r"\bIsSmall\s*:", body):
        raise SystemExit(
            "patch_mouse_output: MouseClass still declares IsSmall unpacked")

    for method in METHODS:
        if len(re.findall(r"unsafe fn %s\(" % re.escape(method), text)) != 1:
            raise SystemExit(
                "patch_mouse_output: the method `%s` is missing or duplicated"
                % method)

    if "struct MouseClass_MouseStruct {" not in text:
        raise SystemExit(
            "patch_mouse_output: the private MouseStruct did not survive")

    bound = re.search(r"\[MouseClass_MouseStruct; (\d+)\]", text)
    if bound is None:
        raise SystemExit(
            "patch_mouse_output: the MouseControl array is missing, so its "
            "bound cannot be checked against MOUSE_COUNT")
    if bound.group(1) != "42":
        raise SystemExit(
            "patch_mouse_output: MouseControl is bound at %s, but Red Alert's "
            "MOUSE_COUNT is 42" % bound.group(1))

    for name, value in (("MOUSE_NORMAL", "0"), ("MOUSE_AREA_GUARD", "32"),
                        ("MOUSE_COUNT", "42"),
                        ("MOUSE_CHRONO_DEST", "41")):
        needle = "pub const MouseType_%s: MouseType = %s;" % (name, value)
        if needle not in text:
            raise SystemExit(
                "patch_mouse_output: %s is not the shipped %s"
                % (name, value))

    entries = (
        ("MOUSE_NORMAL", entry(0, 1, 0, 80, "0", "0")),
        ("MOUSE_ENTER",
         entry(113, 3, 4, 142, "((29) / (2))", "((23) / (2))")),
        ("MOUSE_DEPLOY",
         entry(59, 9, 4, -1, "((29) / (2))", "((23) / (2))")),
        ("MOUSE_AREA_GUARD",
         entry(147, 1, 0, 146, "((29) / (2))", "((23) / (2))")),
    )
    for label, needle in entries:
        if needle not in text:
            raise SystemExit(
                "patch_mouse_output: the MouseControl entry for %s is not "
                "the shipped values" % label)

    if text.count("(unsafe { self.One_Time() });") != 1:
        raise SystemExit(
            "patch_mouse_output: the recursive base One_Time is missing")
    if text.count("(unsafe { self.Init_Clear() });") != 1:
        raise SystemExit(
            "patch_mouse_output: the recursive base Init_Clear is missing")
    if text.count("(unsafe { self.AI(input, x, y) });") != 1:
        raise SystemExit(
            "patch_mouse_output: the recursive base AI is missing")

    if text.count("assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));") != 2:
        raise SystemExit(
            "patch_mouse_output: the two shipped assert sites are not intact")

    if text.count("CDTimerClass_SystemTimerClass_::to_u32(") != 1:
        raise SystemExit(
            "patch_mouse_output: the shipped `Timer == 0` conversion is missing")
    if text.count("CDTimerClass_SystemTimerClass_::construct(") != 3:
        raise SystemExit(
            "patch_mouse_output: the timer's three shipped constructions "
            "(static, Override, AI) are not all present")

    if "MOUSE.SHP" not in text:
        raise SystemExit("patch_mouse_output: the MOUSE.SHP spelling is gone")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # The base calls, rebound onto the recorders. The arguments are the shipped
    # forward: the key by reference, and the coordinates.
    text = text.replace("(unsafe { self.One_Time() });",
                        "crate::rec_scroll_one_time();")
    text = text.replace("(unsafe { self.Init_Clear() });",
                        "crate::rec_scroll_init_clear();")
    text = text.replace("(unsafe { self.AI(input, x, y) });",
                        "crate::rec_scroll_ai(unsafe { *input }, x, y);")

    if any("self.One_Time()" in line or "self.Init_Clear()" in line
           or "self.AI(input" in line for line in text.splitlines()):
        raise SystemExit(
            "patch_mouse_output: a recursive base call survived the rebind")

    text = text.replace("struct MouseClass_MouseStruct {",
                        "pub struct MouseClass_MouseStruct {")
    text = make_public_fields(text)
    text = make_public_methods(text)

    text = text.rstrip("\n") + "\n" + HOOKS + ACCESSORS

    # The ACCESSORS/HOOKS blocks above are injected by this script, i.e.
    # after the normaliser ran, so their IsSmall writes must go through
    # the packed accessors too.
    if re.search(r"\.IsSmall\b", text):
        raise SystemExit(
            "patch_mouse_output: an unpacked MOUSE.H bitfield access survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_mouse_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_mouse_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
