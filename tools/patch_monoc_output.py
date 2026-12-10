#!/usr/bin/env python3
"""Semantic fixes the MonoClass translation needs. Usage: IN.rs OUT.rs

The normaliser drops cpp2rust's runtime-trait bodies. This post-step:

1. restores the default constructor, destructor and copy-assignment
   from the raw cpp2rust output (`cpp/extracted/monoc/monoc.raw.rs`),
   rewritten into the normalised dialect (`PageUsage_1_get_mut()`,
   inherent `destroy`), including the shipped `delete this` when all
   16 pages are taken;
2. reroutes the two harness inputs: `MonoStub_Page_3` ->
   `crate::monoc_page` (the RAM backing store) and `Text_String_5`
   -> `crate::monoc_text_string` (the string table);
3. makes `MonoClass`'s fields `pub` for the wrapper;
4. restores `memmove` (`copy`, not `copy_nonoverlapping`) at every
   lowered site: the copy-assignment's ranges can coincide on
   self-assignment, and `Pan`/`Scroll` shift rows onto themselves;
5. restores the `MonoClass::construct(__p)` call the normaliser's
   default-constructor strip removed from the nine `new MonoClass()`
   sites in the C wrappers;
6. rewrites the one `switch!` invocation (`Print`'s character
   dispatch, `MONOC.CPP:636-685`) as an if/else chain: the proc
   macro that implements its fallthrough (`'\t'` into the default
   body, edge-of-window into the `'\n'` body) is stripped with the
   rest of the runtime, and a trivial loop macro would lose both
   fallthroughs. Arm bodies are the generated ones, verbatim minus
   their `break`s; every arm guard is asserted.

The declared-but-never-defined copy constructor
(`MONOC.H:119`, raw body `unreachable!()`) is deliberately not
restored: the shipped code defines no body for it either.

Every replacement is asserted. Usage: IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "cpp" / "extracted" / "monoc" / "monoc.raw.rs"

FIELDS = ("X", "Y", "Attrib", "Page", "SubX", "SubY", "SubW", "SubH")


def raw_body(raw: str, trait: str, name: str, cls: str) -> str:
    sig = (r"copy_assign\(this: \*mut Self, src: \*const MonoClass\)"
           r" -> \*mut MonoClass") if name == "copy_assign" else \
        r"%s\(this: \*mut Self\)" % name
    match = re.search(
        r"impl %s for %s \{\n"
        r"    unsafe fn %s \{\n"
        r"(.*?)\n    \}\n\}"
        % (trait, cls, sig), raw, re.S)
    if not match:
        raise SystemExit(
            "patch_monoc_output: the raw %s body is missing" % name)
    return match.group(1)


def normalized(body: str) -> str:
    body = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut (\w+)\)\)",
        r"(*\1_get_mut())", body)
    body = body.replace("DestructibleUnsafe::destroy(__p);",
                        "MonoClass::destroy(__p);")
    body = body.replace("::libc::c_void", "c_void")
    body = body.replace("::libc::c_char", "c_char")
    body = body.replace("libc::c_void", "c_void")
    body = body.replace("libc::c_char", "c_char")
    for bad in ("LazyCell", "DestructibleUnsafe", "::libc::",
                "DefaultConstructibleUnsafe", "CopyAssignableUnsafe"):
        if bad in body:
            raise SystemExit(
                "patch_monoc_output: %r survived in a restored body" % bad)
    return body


def restored_block(raw: str) -> str:
    ctor = normalized(raw_body(
        raw, "DefaultConstructibleUnsafe", "default_constructor", "MonoClass"))
    dtor = normalized(raw_body(
        raw, "DestructibleUnsafe", "destroy", "MonoClass"))
    assign = normalized(raw_body(
        raw, "CopyAssignableUnsafe", "copy_assign", "MonoClass"))
    needle = "::std::ptr::copy_nonoverlapping("
    if assign.count(needle) != 1:
        raise SystemExit(
            "patch_monoc_output: copy_assign memmove is not exactly one")
    assign = assign.replace(
        needle, "::std::ptr::copy(", 1)
    for needle in ("MonoClass_MonoAttribute_NORMAL",
                   "MonoClass_MonoClassPageEnums_MAX_MONO_PAGES",
                   "MonoClass::destroy(__p);"):
        if needle not in ctor:
            raise SystemExit(
                "patch_monoc_output: constructor lost %r" % needle)
    if "std::ptr::null_mut();" not in dtor:
        raise SystemExit("patch_monoc_output: destructor body looks wrong")
    if "MonoClass::Set_Cursor(this, _x, _y)" not in assign:
        raise SystemExit("patch_monoc_output: copy_assign body looks wrong")
    return (
        "impl MonoClass {\n"
        "    /// `MONOC.CPP`'s default constructor, body verbatim from the\n"
        "    /// raw translation (the normaliser drops it with cpp2rust's\n"
        "    /// runtime trait), including the shipped `delete this` when\n"
        "    /// every page is taken.\n"
        "    pub unsafe fn construct(this: *mut Self) {\n"
        + ctor + "\n"
        "    }\n"
        "    /// `MONOC.CPP`'s destructor, body verbatim from the raw\n"
        "    /// translation: release this object's page.\n"
        "    pub unsafe fn destroy(this: *mut Self) {\n"
        + dtor + "\n"
        "    }\n"
        "    /// `MONOC.CPP`'s `operator=`, body verbatim from the raw\n"
        "    /// translation.\n"
        "    pub unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {\n"
        + assign + "\n"
        "    }\n"
        "}\n"
    )


PRINT_SWITCH = r"""            if cell.Character == ('\r' as c_char) as u8 {
                if (((*this).Y) == (((*this).SubH) - (1))) {
                    (unsafe { MonoClass::Scroll(this, 1) });
                }
                (unsafe {
                    let _y: i32 = (((*this).Y) + (1));
                    MonoClass::Set_Cursor(this, startcol, _y)
                });
            } else if cell.Character == ('\n' as c_char) as u8 {
                if (((*this).Y) == (((*this).SubH) - (1))) {
                    (unsafe { MonoClass::Scroll(this, 1) });
                }
                (unsafe {
                    let _y: i32 = (((*this).Y) + (1));
                    MonoClass::Set_Cursor(this, 0, _y)
                });
            } else {
                if cell.Character == ('\t' as c_char) as u8 {
                    cell.Character = ((' ' as c_char) as u8);
                }
                (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                    [(((*this).SubY) + ((*this).Y)) as usize]
                    [(((*this).SubX) + ((*this).X)) as usize] = cell;
                if (((*this).X) < (((*this).SubW) - (1))) {
                    (unsafe {
                        let _x: i32 = (((*this).X) + (1));
                        let _y: i32 = (*this).Y;
                        MonoClass::Set_Cursor(this, _x, _y)
                    });
                } else {
                    if (((*this).Y) == (((*this).SubH) - (1))) {
                        (unsafe { MonoClass::Scroll(this, 1) });
                    }
                    (unsafe {
                        let _y: i32 = (((*this).Y) + (1));
                        MonoClass::Set_Cursor(this, 0, _y)
                    });
                }
            }
"""

def rewrite_print_switch(text: str) -> str:
    start_marker = "            switch!(match (cell.Character as i32) {"
    if text.count(start_marker) != 1:
        raise SystemExit("patch_monoc_output: Print switch is not exactly one")
    start = text.index(start_marker)
    end_marker = "\n            });\n"
    end = text.index(end_marker, start) + len(end_marker) - 1
    block = text[start:end]
    for guard in (r"__v == (('\r' as c_char) as i32)",
                  r"__v == (('\t' as c_char) as i32)",
                  r"__v == (('\n' as c_char) as i32)",
                  "_ => {"):
        if block.count(guard) != 1:
            raise SystemExit(
                "patch_monoc_output: Print switch lost arm %r" % guard)
    return text[:start] + PRINT_SWITCH.rstrip("\n") + text[end:]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    if not RAW.is_file():
        raise SystemExit("patch_monoc_output: raw output not found at %s" % RAW)
    raw = RAW.read_text()

    for fn, replacement in (("MonoStub_Page_3", "crate::monoc_page"),
                            ("Text_String_5", "crate::monoc_text_string")):
        count = text.count(fn + "(")
        if count == 0:
            raise SystemExit(
                "patch_monoc_output: %s call sites are missing" % fn)
        text = text.replace(fn + "(", replacement + "(")
        if fn in text:
            raise SystemExit(
                "patch_monoc_output: %s survived the reroute" % fn)

    # The C wrappers' `new MonoClass()` lost its constructor call to
    # the normaliser's default-constructor strip; restore it at each
    # of the nine allocation sites.
    alloc = "let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));"
    if text.count(alloc) != 9:
        raise SystemExit(
            "patch_monoc_output: MonoClass allocation sites are not nine")
    text = text.replace(alloc, alloc + "\n                MonoClass::construct(__p);")

    for field in FIELDS:
        needle = "\n    %s: " % field
        if text.count(needle) != 1:
            raise SystemExit(
                "patch_monoc_output: MonoClass.%s is not exactly one" % field)
        text = text.replace(needle, "\n    pub %s: " % field, 1)

    if "construct(this" in text or "copy_assign(this" in text:
        raise SystemExit(
            "patch_monoc_output: a restored body already exists; the "
            "translation was not freshly normalised")
    text = rewrite_print_switch(text)

    block = restored_block(raw)
    marker = "impl MonoClass {"
    if text.count(marker) == 0:
        raise SystemExit("patch_monoc_output: MonoClass impl is missing")
    text = text.replace(marker, block + marker, 1)

    memmove_sites = text.count("::std::ptr::copy_nonoverlapping(")
    if memmove_sites != 5:
        raise SystemExit(
            "patch_monoc_output: memmove sites are not five (%d)"
            % memmove_sites)
    text = text.replace("::std::ptr::copy_nonoverlapping(",
                        "::std::ptr::copy(")

    dest.write_text(text)
    print(f"patch_monoc_output: wrote {dest} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
