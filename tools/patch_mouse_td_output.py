#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``MouseClass`` translation
needs.

``TIBERIANDAWN/MOUSE.CPP`` is the Tiberian Dawn mouse: the animation control
table, the shape override/revert path, the small-pointer switch, the per-frame
``AI`` animation step, ``One_Time``'s ``MOUSE.SHP`` load, and ``Init_Clear``'s
reset. Measured: 126 own live lines. The closure is in
``cpp/extracted/mouse_td/mousestub.h`` / ``mousestub.cpp``.

What this post-pass does, and why:

1. **Rebinds the three base calls the flattening made recursive.** cpp2rust
   lowers ``ScrollClass::One_Time()``, ``ScrollClass::Init_Clear()`` and
   ``ScrollClass::AI(input, x, y)`` to ``self.One_Time()`` /
   ``self.Init_Clear()`` / ``self.AI(...)`` because the flattened struct has no
   base. Left alone they are infinite recursion; they are rebound onto the
   crate's base recorders.
2. **Supplies the closure hooks declared in the stub header.** The stub bodies
   live in ``mousestub.cpp`` (the C++ reference), so the translation has calls
   without definitions: ``Get_Ticks``, ``Load_Alloc_Data``, ``MixFileClass::
   Retrieve``, ``RawFileClass``'s constructor and ``Is_Available``,
   ``Extract_Shape``, ``Set_Mouse_Cursor`` and the isolated
   ``Mouse_VTable_From_This``. Each is defined here over the crate's recorders,
   the way ``patch_checkbox_td_output.py`` routes the checkbox's display calls.
3. **Exposes the shipped surface** the wrapper and harness read: the four
   ``MouseClass`` fields, the private ``MouseStruct`` entries, and the methods.
4. **Pins the shipped values before any rewrite**:
   ``MOUSE_NORMAL`` 0, ``MOUSE_AREA_GUARD`` 33, ``MOUSE_COUNT`` **34** (the
   ``MouseControl`` bound), the four table entries the harness pins
   (``MOUSE_NORMAL`` ``{0,1,0,86,0,0}``, ``MOUSE_ENTER`` ``{119,3,4,148,15,12}``,
   ``MOUSE_DEPLOY`` ``{53,9,4,-1,15,12}``, ``MOUSE_AREA_GUARD``
   ``{153,1,0,152,15,12}``), and the exact four own fields.

``Mouse_VTable_From_This`` is the one address-dependent line in the unit. The
shipped ``One_Time`` reads a pointer out of the object and stores it in the
never-read static ``VTable``. The translation keeps the write, pinned to a null
opaque value, rather than repeating an address-dependent read on a layout that
does not exist after de-virtualisation; the C++ reference still performs the
shipped read. The value is not compared, because no code in this unit reads it.

Usage: patch_mouse_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("IsSmall", "CurrentMouseShape", "NormalMouseShape", "Frame")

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

unsafe fn Load_Alloc_Data_5(_file: *mut RawFileClass) -> *mut c_void {
    crate::rec_load_alloc_data()
}

unsafe fn Mouse_VTable_From_This_6(_that: *mut c_void) -> *mut c_void {
    // The shipped read is address-dependent and its result is never read by
    // this unit; the write stays, pinned to an opaque value.
    crate::mouse_vtable_from_this()
}

unsafe fn Extract_Shape_7(buffer: *const c_void, shape: i32) -> *mut c_void {
    crate::rec_extract_shape(buffer, shape)
}

unsafe fn Set_Mouse_Cursor_8(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    crate::rec_set_mouse_cursor(hotx, hoty, cursor)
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

impl MixFileClass {
    pub unsafe fn Retrieve(filename: *const c_char) -> *const c_void {
        crate::rec_mix_retrieve(filename)
    }
}
'''

ACCESSORS = '''

/// `MouseClass::MouseClass(void)` (`MOUSE.CPP:238-248`). cpp2rust emitted it as
/// a `DefaultConstructibleUnsafe` impl, which the normaliser drops. The shipped
/// game object has static storage, so the fields the constructor does not name
/// are zero; the body below zeroes them and then performs the shipped two shape
/// stores and `Timer.Start()`.
impl MouseClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsSmall = 0_u32;
        (*this).CurrentMouseShape = 0;
        (*this).NormalMouseShape = 0;
        (*this).Frame = 0_i32;
        (*this).CurrentMouseShape = MouseType_MOUSE_NORMAL;
        (*this).NormalMouseShape = MouseType_MOUSE_NORMAL;
        CountDownTimerClass::Start(&raw mut (*Timer_3_get_mut()));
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
        self.IsSmall
    }

    pub unsafe fn frame(&self) -> i32 {
        self.Frame
    }
}

/// Test/fixture reset of the process-global statics (the shipped `startup`
/// flag, the shapes pointer and the animation timer). The differential harness
/// does not use it -- it drives the C++ reference's own function-local `startup`
/// in lockstep -- but the crate's tests need a known start regardless of order.
pub unsafe fn test_reset_statics() {
    *startup_9_get_mut() = false;
    *MouseShapes_2_get_mut() = std::ptr::null();
    *Timer_3_get_mut() = std::mem::zeroed();
    *VTable_4_get_mut() = std::ptr::null_mut();
}

/// The animation timer alone, for the differential harness's per-case reset.
pub unsafe fn test_reset_timer() {
    *Timer_3_get_mut() = std::mem::zeroed();
}

/// The loaded-shapes pointer alone, for the differential harness.
pub unsafe fn test_reset_shapes() {
    *MouseShapes_2_get_mut() = std::ptr::null();
}
'''


def make_public_fields(text: str) -> str:
    start = text.index("pub struct MouseClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    new_body = re.sub(r"(?m)^    (\w+:)", r"    pub \1", body)
    return text[:start] + new_body + text[end:]


def make_public_methods(text: str) -> str:
    start = text.index("impl MouseClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    body = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", body)
    return text[:start] + body + text[end:]


def assert_shape(text: str) -> None:
    if "pub struct MouseClass {" not in text:
        raise SystemExit("patch_mouse_td_output: the MouseClass struct is missing")

    start = text.index("pub struct MouseClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_mouse_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_mouse_td_output: MouseClass does not carry exactly the four "
            "shipped fields")

    for method in METHODS:
        if len(re.findall(r"unsafe fn %s\(" % re.escape(method), text)) != 1:
            raise SystemExit(
                "patch_mouse_td_output: the method `%s` is missing or duplicated"
                % method)

    if "struct MouseClass_MouseStruct {" not in text:
        raise SystemExit(
            "patch_mouse_td_output: the private MouseStruct did not survive")

    bound = re.search(r"\[MouseClass_MouseStruct; (\d+)\]", text)
    if bound is None:
        raise SystemExit(
            "patch_mouse_td_output: the MouseControl array is missing, so its "
            "bound cannot be checked against MOUSE_COUNT")
    if bound.group(1) != "34":
        raise SystemExit(
            "patch_mouse_td_output: MouseControl is bound at %s, but Tiberian "
            "Dawn's MOUSE_COUNT is 34" % bound.group(1))

    for name, value in (("MOUSE_NORMAL", "0"), ("MOUSE_AREA_GUARD", "33"),
                        ("MOUSE_COUNT", "34")):
        needle = "pub const MouseType_%s: MouseType = %s;" % (name, value)
        if needle not in text:
            raise SystemExit(
                "patch_mouse_td_output: %s is not the shipped %s"
                % (name, value))

    entries = (
        ("MOUSE_NORMAL", 0, 1, 0, 86, 0, 0),
        ("MOUSE_ENTER", 119, 3, 4, 148, 15, 12),
        ("MOUSE_DEPLOY", 53, 9, 4, -1, 15, 12),
        ("MOUSE_AREA_GUARD", 153, 1, 0, 152, 15, 12),
    )
    def number(value):
        # cpp2rust spells a negative in an initializer with its type suffix.
        return "%d_i32" % value if value < 0 else "%d" % value

    for (label, start_frame, count, rate, small, x, y) in entries:
        needle = (
            "StartFrame: %d,\n                FrameCount: %d,\n"
            "                FrameRate: %d,\n                SmallFrame: %s,\n"
            "                X: %d,\n                Y: %d,"
            % (start_frame, count, rate, number(small), x, y))
        if needle not in text:
            raise SystemExit(
                "patch_mouse_td_output: the MouseControl entry for %s is not "
                "the shipped values" % label)

    if text.count("(unsafe { self.One_Time() });") != 1:
        raise SystemExit(
            "patch_mouse_td_output: the recursive base One_Time is missing")
    if text.count("(unsafe { self.Init_Clear() });") != 1:
        raise SystemExit(
            "patch_mouse_td_output: the recursive base Init_Clear is missing")
    if text.count("(unsafe { self.AI(input, x, y) });") != 1:
        raise SystemExit(
            "patch_mouse_td_output: the recursive base AI is missing")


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
            "patch_mouse_td_output: a recursive base call survived the rebind")

    text = text.replace("struct MouseClass_MouseStruct {",
                        "pub struct MouseClass_MouseStruct {")
    text = make_public_fields(text)
    text = make_public_methods(text)

    text = text.rstrip("\n") + "\n" + HOOKS + ACCESSORS

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_mouse_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_mouse_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
