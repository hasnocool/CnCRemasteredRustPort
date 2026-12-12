#!/usr/bin/env python3
"""Pin the Tiberian Dawn globals translation after normalisation.

Usage: patch_globals_td_output.py IN.rs OUT.rs

`tools/normalize_cpp2rust.py` converts every lowered static to the
`OnceLock` + accessor shape -- except `OverridePath_38`
(`char OverridePath[128]="."` under the shipped `PATCH` define), which it
leaves as a `static mut LazyCell` with a bare `LazyCell::force` call site
and no accessor. This step converts that one block to the same
`OnceLock` shape (reusing the shipped byte image verbatim), rewires the
force call site to the new accessor, and asserts the shape plus every
shipped constant the initialisers spell (`SysMemPage` 768x200,
`ScreenWidth`/`ScreenHeight` 1536, the `Ipx` socket/product constants,
`RECORD.BIN`, `TrapFrame`, the three `BT_SYSTEM` timers, the
`MPlayerGColors` table).
"""
import re
import sys
from pathlib import Path

# (needle, minimum occurrences, why)
CONSTANTS = (
    ("GraphicBufferClass::construct_1(&raw mut __v, 768, 200, std::ptr::null_mut())",
     1, "SysMemPage(DEFAULT_SCREEN_WIDTH, 200, NULL)"),
    ("1536", 6, "ScreenWidth/ScreenHeight and the two viewports"),
    ("34835", 1, "VIRGIN_SOCKET (0x8813) in the Ipx arguments"),
    ("anon_1_COMMAND_AND_CONQUER: anon_1 = 43521",
     1, "IPXGlobalConnClass::COMMAND_AND_CONQUER (0xaa01)"),
    ('c"RECORD.BIN".as_ptr()', 1, "RecordFile filename"),
    # Pinned: TrapFrame is cnc_long (i32), so the literal is plain
    # `2147483647` (pre-pin: `2147483647_i64`).
    ("2147483647", 1, "TrapFrame (0x7fffffff)"),
    ("BaseTimerEnum_BT_SYSTEM", 3, "FrameTimer/DebugTimer/CountDownTimer"),
    ("[5, 127, 135, 26, 4, 202]", 1, "MPlayerGColors shipped table"),
    ("546_usize", 2, "Ipx Arg2 and MetaSize packet-size arithmetic"),
)

OVERRIDE_BLOCK = """/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverridePath_38_SyncCell<T>(T);
impl<T> std::ops::Deref for OverridePath_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverridePath_38_SyncCell<T> {}
unsafe impl<T> Send for OverridePath_38_SyncCell<T> {}

unsafe fn __static_init_OverridePath_38() -> OverridePath_38_SyncCell<[c_char; 128]> {
    OverridePath_38_SyncCell(unsafe { %s })
}

/// The static, initialised exactly once.
pub static OverridePath_38: std::sync::OnceLock<OverridePath_38_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverridePath_38_get() -> &'static [c_char; 128] {
    &OverridePath_38.get_or_init(|| unsafe { __static_init_OverridePath_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverridePath_38_get_mut() -> &'static mut [c_char; 128] {
    let cell = OverridePath_38.get_or_init(|| unsafe { __static_init_OverridePath_38() });
    &mut (*(cell as *const OverridePath_38_SyncCell<[c_char; 128]> as *mut OverridePath_38_SyncCell<[c_char; 128]>)).0
}
"""


def fail(message):
    raise SystemExit("patch_globals_td_output: %s" % message)


def assert_constants(text):
    for needle, count, why in CONSTANTS:
        found = text.count(needle)
        if found < count:
            fail("expected %d of %r (%s), found %d" % (count, needle, why, found))


def fix_override_path(text):
    start_marker = "pub static mut OverridePath_38:"
    if start_marker not in text:
        fail("OverridePath_38 LazyCell block is missing")
    start = text.index(start_marker)
    end_marker = "/// `Send + Sync` wrapper for a lowered C++ static's value. See\n/// `fix_static_lazy_cells`.\n#[allow(non_camel_case_types)]\nstruct CurrentObject_39_SyncCell"
    end = text.index(end_marker, start)
    span = text[start:end]
    match = re.search(r"std::mem::transmute\(\*b\"[^\"]*\"\)", span)
    if not match:
        fail("OverridePath byte image not found in LazyCell block")
    text = text[:start] + (OVERRIDE_BLOCK % match.group(0)) + text[end:]
    force = "std::cell::LazyCell::force(&*&raw const OverridePath_38);"
    if force not in text:
        fail("OverridePath LazyCell::force call site is missing")
    text = text.replace(force, "*OverridePath_38_get();", 1)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_globals_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_constants(text)
    text = fix_override_path(text)
    if "pub static mut OverridePath_38" in text:
        fail("OverridePath_38 LazyCell block survived")
    if text.count("OverridePath_38_get()") < 2:
        fail("OverridePath_38 accessor/force-site wiring missing")
    assert_constants(text)
    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
