#!/usr/bin/env python3
"""Post-steps for the `cnc_palettec` translation.

`REDALERT/PALETTEC.CPP` translated cleanly on the first trial -- `PaletteClass`
is inheritance-free and `Set()`'s WIN32 branch is exactly the shipped spelling
-- so the patch is shape work, not surgery:

1. **Assert the shipped shape before any rewrite.** Every member of the
   closure, every overload count, and every shipped constant *value*:
   `COLOR_COUNT` 256, `MAX_VALUE` 255 (twice -- `RGBClass`'s and `HSVClass`'s),
   the 4294967295 `Started` sentinel, the `>> 2` gun scale in `RGBClass`'s
   constructor, the modulo-256 index in both `operator[]`s, `WinTimerClass`'s
   default 60 Hz, `WindowsTimer` initialising null, and `Set_Palette` copying
   768 bytes.
2. **Publish every field** the wrapper or the harness reads. cpp2rust leaves
   struct fields private; the palette array, the gun bytes and both timer
   structs' state are the module's whole observable behaviour.
3. **Flatten the base into the derived.** `CDTimerClass<SystemTimerClass>`
   derives from `BasicTimerClass<SystemTimerClass>`; cpp2rust emits the derived
   struct with only its own fields (`DelayTime`, `WasStarted`), but the
   `to_u64` body it *did* translate reaches `(*this).Started` -- a base member.
   The base's two fields (`Timer`, `Started`) go first, at offset zero, which
   is exactly `CDTimerClass<T>`'s shipped layout, and the base-member reads
   that come in through a `cast_const()` are re-spelled `cast()`.
4. **Restore the two constructors cpp2rust dropped.** Both timer constructors
   initialise a *base*, which is the shape the translator skips:
   `BasicTimerClass<T>(unsigned long set)` (its member-init list reads
   `Started(Timer()-set)`) and `CDTimerClass<T>(unsigned long set)` (it names
   `BasicTimerClass<T>(0)`). `Set()` calls the second, so the call site it
   emitted is dangling until both bodies are transcribed from the shipped
   header -- which is where they live, inline, in the templates.
5. **Re-type the callback.** `Set(time, callback)` crosses the C ABI, so
   `Option<unsafe fn()>` becomes `Option<unsafe extern "C" fn()>`; the body is
   untouched.

Finishing checks: no `libc::`-qualified name, braces balanced.

Usage: patch_palettec_output.py SRC DEST
"""
import re
import sys
from pathlib import Path

# Every field the wrapper, the harness or the translated bodies reach.
PUBLISHED = (
    "Red", "Green", "Blue",             # RGBClass
    "Palette",                          # PaletteClass
    "Frequency", "SysTicks",            # WinTimerClass
    "Timer", "Started",                 # BasicTimerClass<SystemTimerClass>
    "DelayTime", "WasStarted",          # CDTimerClass<SystemTimerClass>
    "Hue", "Saturation", "Value",       # HSVClass
    "Width", "Height", "Data",          # BitmapClass
    "x", "y",                           # TPoint2D
)

# (struct marker, [(field, type), ...]) -- the fields the base contributes go
# FIRST, which is the derived's shipped layout.
FLATTEN = {
    "pub struct CDTimerClass_SystemTimerClass_ {":
        [("Timer", "SystemTimerClass"), ("Started", "u32")],
}

# The shipped values, asserted as exact output fragments before any rewrite.
SHIPPED = (
    "pub const anon_2_COLOR_COUNT: anon_2 = 256;",
    "pub const anon_0_MAX_VALUE: anon_0 = 255;",
    "pub const anon_8_MAX_VALUE: anon_8 = 255;",
    "if (((*this).Started) != (4294967295_u32)) {",
    '(&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));',
    '((index).wrapping_rem((anon_2_COLOR_COUNT as u32)))',
    "WinTimerClass::construct(&raw mut __v, 60_u32);",
    "WindowsTimer_4_SyncCell(unsafe {  std::ptr::null_mut()\n    })",
    "                768_usize,",
    "CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, (time as u32));",
)

# The members the closure must carry, by the names the translation spells them.
MEMBERS = (
    "pub struct PaletteClass {",
    "pub struct RGBClass {",
    "pub struct HSVClass {",
    "pub struct WinTimerClass {",
    "pub struct BasicTimerClass_SystemTimerClass_ {",
    "pub struct CDTimerClass_SystemTimerClass_ {",
    "pub struct SystemTimerClass {}",
    "pub struct BitmapClass {",
    "pub struct TPoint2D {",
    "pub struct NoInitClass {}",
    "fn construct_1(this: *mut Self, rgb: *const RGBClass)",           # PaletteClass(RGBClass const &)
    "fn operator_eq(this: *const Self, palette: *const PaletteClass)", # operator ==
    "fn operator_ne(this: *const Self, palette: *const PaletteClass)", # operator !=
    "fn operator_index_3(this: *mut Self",                             # operator[] mutable
    "fn operator_index_4(this: *const Self",                           # operator[] const
    "fn Get_Data_8(this: *const Self)",                                # Get_Data const
    "fn Get_Data_9(this: *mut Self)",                                  # Get_Data mutable
    "fn Adjust_10(this: *mut Self, mut ratio: i32)",                   # Adjust(ratio)
    "fn Adjust_11(this: *mut Self, mut ratio: i32, palette: *const PaletteClass)",  # Adjust(ratio, palette)
    "fn Partial_Adjust_12(this: *mut Self, mut ratio: i32, mut lut: *mut c_char)",
    "fn Partial_Adjust_13(",                                           # Partial_Adjust(ratio, palette, lut)
    "fn Closest_Color(this: *const Self, rgb: *const RGBClass)",
    "fn Set(this: *const Self, mut time: i32",                         # the fade
    "fn construct_1(this: *mut Self, mut red: u8",                     # RGBClass(r,g,b)
    "fn Adjust(this: *mut Self, mut ratio: i32, rgb: *const RGBClass)",  # RGBClass::Adjust
    "fn Difference(this: *const Self, rgb: *const RGBClass)",          # RGBClass::Difference
    "fn Set(this: *const Self, mut color: i32)",                       # RGBClass::Set
    "fn to_HSVClass_3(this: *const Self)",                             # operator HSVClass
    "fn Red_Component(this: *const Self)",
    "fn Green_Component(this: *const Self)",
    "fn Blue_Component(this: *const Self)",
    "fn operator_call(this: *const Self) -> i32",                      # SystemTimerClass::operator() (cnc_long pinned)
    "fn to_i32(this: *const Self) -> i32",                             # SystemTimerClass conversion
    "fn Update_Tick_Count(this: *mut Self)",                           # WinTimerClass
    "fn Get_System_Tick_Count(this: *mut Self) -> u32",                # WinTimerClass
    "fn Value(this: *const Self) -> u32",                              # BasicTimerClass::Value (cnc_ulong pinned)
    "fn to_u32(this: *const Self) -> u32",                             # CDTimerClass conversion
    "pub unsafe fn Set_Palette_6(",
    "pub static CurrentPalette_3:",
    "pub static CurrentPalette_5:",
    "pub static WindowsTimer_4:",
    "pub static BlackColor_1:",
    "pub unsafe fn __cpp2rust_init_globals()",
)

# ---------------------------------------------------------------------------
# The two dropped timer bodies, transcribed from the shipped FTIMER.H, which is
# where they live (inline, inside the templates). Both initialise a base, which
# is exactly the shape cpp2rust skips.
# ---------------------------------------------------------------------------
TIMER_CTORS = '''
impl BasicTimerClass_SystemTimerClass_ {
    /// `BasicTimerClass<T>(unsigned long set)` -- the shipped spelling.
    ///
    /// The member-init list is `Started(Timer()-set)`: it reads the clock
    /// *now* and back-dates the start, so a timer set to `set` reads `set`
    /// until the clock moves.
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(Default::default());
        (&raw mut (*this).Started).write(
            ((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                .wrapping_sub(set));
    }
}

impl CDTimerClass_SystemTimerClass_ {
    /// `CDTimerClass<T>(unsigned long set)` -- the shipped spelling.
    ///
    /// The base is constructed with 0 (so it counts from now), the remaining
    /// ticks are `set`, and the timer has not been stopped.
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        BasicTimerClass_SystemTimerClass_::construct_1(this.cast(), 0_u32);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
}
'''


def publish_state(text: str) -> str:
    """Make every struct's own state reachable from the wrapper."""
    for marker in re.findall(r"pub struct \w+[^;{]*\{", text):
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in PUBLISHED:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    # Not every field exists on every struct -- the check is that no occurrence
    # of one of these names is left private, rather than that each appears
    # everywhere.
    for name in PUBLISHED:
        private = re.search(r"\n\s*%s:" % re.escape(name), text)
        if private and "pub %s:" % name not in text:
            raise SystemExit("patch_palettec_output: %s is still private" % name)
    return text


def flatten_base_into_derived(text: str) -> str:
    """Hoist `BasicTimerClass<T>`'s fields into `CDTimerClass<T>`'s layout.

    The shipped class derives from the basic timer, so its object begins with
    the base's two fields (`Timer`, `Started`) and its own two follow. cpp2rust
    emits the derived struct with only its own fields, but the `to_u64` body it
    translated reaches `(*this).Started` -- a base member -- so the layout must
    carry them or the translation does not compile at all.
    """
    marker = "pub struct CDTimerClass_SystemTimerClass_ {"
    if marker not in text:
        raise SystemExit("patch_palettec_output: the countdown timer struct is missing")
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    if "pub Started" in body:
        return text          # already flattened: the pre-pass is idempotent

    head, _, rest = body.partition("{")
    own = [l for l in rest.strip("\n").split("\n")
           if "DelayTime" in l or "WasStarted" in l]
    if len(own) != 2:
        raise SystemExit(
            "patch_palettec_output: the countdown timer carries %d of its own "
            "fields" % len(own))
    fields = FLATTEN[marker]
    body = (head + "{\n"
            + "".join("    pub %s: %s,\n" % (n, t) for n, t in fields)
            + "\n".join(l.rstrip(",") + "," for l in own))
    text = text[:i] + body + text[j:]

    # The bodies the tool translated reach the base's members through a
    # `cast_const()`, which cannot name a base member it does not hold; the
    # flattened layout makes the derived *be* the base at offset zero, so the
    # reads are `cast()`.
    text = text.replace(
        "BasicTimerClass_SystemTimerClass_::Value((this).cast_const())",
        "BasicTimerClass_SystemTimerClass_::Value((this).cast())")
    if "pub Started" not in text[text.index(marker):text.index("\n}\n", text.index(marker))]:
        raise SystemExit(
            "patch_palettec_output: the base's fields did not survive")
    return text


def add_missing_timer_bodies(text: str) -> str:
    """Add the two timer constructors cpp2rust dropped.

    Every one of them initialises a base, the shape the translator skips --
    and `Set()` calls `CDTimerClass<T>(unsigned long set)` directly, so its
    call site is dangling until the body lands.
    """
    probe = text.split("impl BasicTimerClass_SystemTimerClass_ {")[0]
    if re.search(r"fn construct_1\(this: \*mut Self, mut set: u32\)", probe):
        raise SystemExit(
            "patch_palettec_output: the timer constructors are already present")
    # The bodies go in front of the `SystemTimerClass` struct, so the file
    # still reads base, derived, member-clock.
    anchor = "#[repr(C)]\n#[derive(Copy, Clone, Default)]\npub struct SystemTimerClass {}"
    if anchor not in text:
        raise SystemExit("patch_palettec_output: the system timer struct is missing")
    text = text.replace(anchor, TIMER_CTORS.strip() + "\n\n" + anchor, 1)
    if text.count("fn construct_1(this: *mut Self, mut set: u32)") != 2:
        raise SystemExit(
            "patch_palettec_output: the two timer constructors did not land")
    return text


def retype_callback(text: str) -> str:
    """`Set(time, callback)` crosses the C ABI: make the fn pointer `extern "C"`."""
    before = "mut callback: Option<unsafe fn()>"
    after = "mut callback: Option<unsafe extern \"C\" fn()>"
    if before not in text:
        raise SystemExit(
            "patch_palettec_output: the fade's callback parameter was not found")
    return text.replace(before, after)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Assert the shipped shape before any rewrite.
    for marker in MEMBERS:
        if marker not in text:
            raise SystemExit(
                "patch_palettec_output: the translation is missing %r" % marker)
    for fragment in SHIPPED:
        if fragment not in text:
            raise SystemExit(
                "patch_palettec_output: the translation is missing its shipped "
                "value %r" % fragment)
    for method, count in (
            ("fn Adjust_10(", 1), ("fn Adjust_11(", 1),
            ("fn Partial_Adjust_12(", 1), ("fn Partial_Adjust_13(", 1),
            ("fn operator_index_3(", 1), ("fn operator_index_4(", 1),
            ("fn Get_Data_8(", 1), ("fn Get_Data_9(", 1),
            ("fn construct_1(this: *mut Self, rgb: *const RGBClass)", 1),
            ("fn construct_1(this: *mut Self, mut red: u8", 1),
            ("fn to_HSVClass_3(", 1)):
        if text.count(method) != count:
            raise SystemExit(
                "patch_palettec_output: %r appears %d times, expected %d"
                % (method, text.count(method), count))

    text = publish_state(text)
    text = flatten_base_into_derived(text)
    text = add_missing_timer_bodies(text)
    text = retype_callback(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_palettec_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_palettec_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_palettec_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    sys.exit(main())
