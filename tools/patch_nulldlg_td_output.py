#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD nulldlg translation needs.

`TIBERIANDAWN/NULLDLG.CPP` measured with `tools/measure_units.py
--defines shipped` is 98 own live lines: the three functions after
the big `#if (0)` block -- `Smart_Printf`, `Hex_Dump_Data`, `itoh`.
The ~8100 lines inside `#if (0)` are never translated.
`tools/prepare_nulldlg_td.py` supplies the closure (the two
`EXTERNS.H` debug bools, `Special.IsMonoEnabled`, `Mono_Printf`, and
the libc surface), and cpp2rust emits exactly those three bodies.

What the translation still needs is routing, all asserted:

1. **The extern globals bind to the C++ symbols.** cpp2rust leaves
   `Debug_Smart_Print_1` / `Debug_Heap_Dump_0` / `Special_2` as
   `LazyCell::force_mut` derefs of undefined statics. The patch
   rewrites those three sites to plain derefs and appends an
   `extern "C"` block binding the suffixed names to the plain symbol
   names (`Debug_Smart_Print`, `Debug_Heap_Dump`, `Special`) the
   harness TU and the extraction object reference. The Rust root
   owns the storage, so the crate links standalone in its parity
   tests.
2. **`printf` goes through a crate helper** (the `cnc_startup_td`
   precedent): the two `libc::printf("%s", buf)` sites become
   `cnc_printf_s`, backed by the C heap's own variadic `printf`.
3. **`Mono_Printf` is defined in the crate** (the `cnc_combuf_td`
   precedent): cpp2rust emits only the `Box<[VaArg]>` call sites for
   the stub-declared variadic, so the patch appends the definition:
   format through the crate-local `cnc_vsprintf` shim into a stack
   buffer and forward the text to the Rust mono recorder
   `cnc_nulldlg_td_mono_printf_text` -- exactly what the C++ stub TU
   does with `vsnprintf`.
4. **The dead bodies stay dead.** No dead entry point
   (`Init_Null_Modem`, `Phone_Dialog`, ...) may appear; they are
   inside `#if (0)` in the shipped file.

Usage: patch_nulldlg_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

DEAD = ("Init_Null_Modem", "Phone_Dialog", "Com_Scenario_Dialog",
        "Destroy_Null_Connection", "Test_Null_Modem", "Shutdown_Modem",
        "Select_Serial_Dialog", "Reconnect_Null_Modem",
        "Edit_Phone_Dialog")

GLOBALS = (("Debug_Smart_Print_1", "Debug_Smart_Print", "bool"),
           ("Debug_Heap_Dump_0", "Debug_Heap_Dump", "bool"),
           ("Special_2", "Special", "SpecialClass"))


def fail(msg):
    raise SystemExit("patch_nulldlg_td_output: %s" % msg)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for fn in ("Smart_Printf", "Hex_Dump_Data", "itoh"):
        if not re.search(r"pub unsafe fn %s_\d+\(" % fn, text):
            fail("`%s` is missing from the translation" % fn)
    mono = re.search(r"\b(Mono_Printf_\d+)\(", text)
    if mono is None:
        fail("the `Mono_Printf` call site is missing from the translation")
    mono_name = mono.group(1)

    # 1. Extern globals: LazyCell derefs of undefined statics become
    # plain derefs of the appended extern block's statics.
    def repl(match):
        return "(*(&raw mut %s))" % match.group(1)

    text, n = re.subn(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&\s*raw mut (\w+)\)\)",
        repl, text)
    if n != 3:
        fail("expected 3 LazyCell global sites, rewrote %d" % n)
    for suffixed, _plain, _ty in GLOBALS:
        if suffixed not in text:
            fail("global `%s` missing after the LazyCell rewrite" % suffixed)

    # 2. printf routing.
    text, n = re.subn(r"\blibc::printf\(", "cnc_printf_s(", text)
    if n != 2:
        fail("expected 2 libc::printf sites, rewrote %d" % n)

    # 3. Appended closure definitions.
    externs = "\n".join(
        '    #[link_name = "%s"]\n    static mut %s: %s;' % (plain, suffixed, ty)
        for suffixed, plain, ty in GLOBALS)
    text += """
// The closure globals, bound to the plain symbol names the C++
// extraction object and harness TU reference; the Rust root owns
// the storage (`cnc_getcpu` precedent).
unsafe extern "C" {
%s
}

extern "C" {
    fn printf(fmt: *const c_char, ...) -> i32;
}

/// `printf(%%s, string)`, the only form the shipped bodies reach,
/// on the C heap's own stdio.
pub unsafe fn cnc_printf_s(fmt: *const c_char, string: *const c_char) {
    unsafe {
        printf(fmt, string);
    }
}

/// The variadic `Mono_Printf` (`MONOC.H:179`): formats through the
/// crate-local `cnc_vsprintf` shim and forwards the text to the mono
/// recorder, exactly as the C++ stub TU does with `vsnprintf`.
pub unsafe fn %s(fmt: *const c_char, args: Box<[VaArg]>) -> i32 {
    let mut buf: [c_char; 512] = [0 as c_char; 512];
    unsafe { cnc_vsprintf(buf.as_mut_ptr(), fmt, args.as_ptr()) };
    unsafe { crate::cnc_nulldlg_td_mono_printf_text(buf.as_ptr()) }
}
""" % (externs, mono_name)

    # 4. Dead bodies stay dead, and no libc surface survives.
    for name in DEAD:
        if re.search(r"\b%s\b" % re.escape(name), text):
            fail("dead entry point `%s` was translated; the `#if (0)` "
                 "body must stay dead" % name)
    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_nulldlg_td_output: %d bytes written to %s (3 live "
          "bodies, extern globals bound, printf/Mono_Printf routed, "
          "dead bodies absent)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
