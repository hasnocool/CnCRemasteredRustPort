#!/usr/bin/env python3
"""Semantic fixes the TD MonoClass translation needs. Usage: IN.rs OUT.rs

The normaliser drops cpp2rust's runtime-trait bodies. This post-step:

1. restores the default constructor, destructor and copy-assignment
   from the raw cpp2rust output (`cpp/extracted/monoc_td/monoc.raw.rs`),
   rewritten into the normalised dialect (`PageUsage_2_get_mut()`,
   inherent `destroy`), including the shipped `delete this` when all
   16 pages are taken;
2. reroutes the one harness input: `MonoStub_Page_4(0)` ->
   `crate::monoc_segment()` (the RAM backing store `MonoSegment`
   points at instead of physical `0xB0000`);
3. makes `MonoClass`'s fields `pub` for the wrapper;
4. restores `memmove` (`copy`, not `copy_nonoverlapping`) at every
   lowered site: the copy-assignment's ranges can coincide on
   self-assignment, and `Scroll` shifts rows onto themselves;
5. restores the `MonoClass::construct(__p)` call the normaliser's
   default-constructor strip removed from the eight `new MonoClass()`
   sites in the C wrappers;
6. promotes the private `Scroll` to `pub` for the wrapper (the
   shipped TD header keeps it private; the RA header had it public);
7. widens the `MonoSegment` pointer arithmetic from the pinned
   `cnc_long` (`i32`) back to `usize`: the shipped cast through
   `long` carried the full pointer on the LP64 translation host,
   and truncating it to 32 bits faults on first RAM access.

The declared-but-never-defined copy constructor (`MONOC.H`, raw
body `unreachable!()`) is deliberately not restored: the shipped
code defines no body for it either. The `Print(int)`,
`Printf(int,...)`, `Text_Print(int,...)` and `Mono_Printf(int,...)`
overloads are inside `#ifdef NEVER` in the shipped TD source and
never reach the translation.

Every replacement is asserted. Usage: IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "cpp" / "extracted" / "monoc_td" / "monoc.raw.rs"

FIELDS = ("X", "Y", "Attrib", "Page")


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
            "patch_monoc_td_output: the raw %s body is missing" % name)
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
                "patch_monoc_td_output: %r survived in a restored body" % bad)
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
            "patch_monoc_td_output: copy_assign memmove is not exactly one")
    assign = assign.replace(
        needle, "::std::ptr::copy(", 1)
    for needle in ("MonoClass_MonoClassPortEnums_DEFAULT_ATTRIBUTE",
                   "MonoClass_MonoClassPageEnums_MAX_MONO_PAGES",
                   "MonoClass::destroy(__p);"):
        if needle not in ctor:
            raise SystemExit(
                "patch_monoc_td_output: constructor lost %r" % needle)
    if "std::ptr::null_mut();" not in dtor:
        raise SystemExit("patch_monoc_td_output: destructor body looks wrong")
    if "MonoClass::Set_Cursor(this, _x, _y)" not in assign:
        raise SystemExit("patch_monoc_td_output: copy_assign body looks wrong")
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
        "    /// translation. NOTE the shipped TD argument order: the\n"
        "    /// `memcpy` destination is `src`'s page, so the copy runs\n"
        "    /// this -> src, not src -> this (`MONOC.CPP:583`).\n"
        "    pub unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {\n"
        + assign + "\n"
        "    }\n"
        "}\n"
    )


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    if not RAW.is_file():
        raise SystemExit("patch_monoc_td_output: raw output not found at %s" % RAW)
    raw = RAW.read_text()

    stub = "MonoStub_Page_4(0)"
    if text.count(stub) != 1:
        raise SystemExit(
            "patch_monoc_td_output: MonoStub_Page_4(0) sites are not one (%d)"
            % text.count(stub))
    text = text.replace(stub, "crate::monoc_segment()")
    if "MonoStub_Page" in text:
        raise SystemExit(
            "patch_monoc_td_output: MonoStub_Page survived the reroute")

    # The C wrappers' `new MonoClass()` lost its constructor call to
    # the normaliser's default-constructor strip; restore it at each
    # of the eight allocation sites.
    alloc = "let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));"
    if text.count(alloc) != 8:
        raise SystemExit(
            "patch_monoc_td_output: MonoClass allocation sites are not eight")
    text = text.replace(alloc, alloc + "\n                MonoClass::construct(__p);")

    for field in FIELDS:
        needle = "\n    %s: " % field
        if text.count(needle) != 1:
            raise SystemExit(
                "patch_monoc_td_output: MonoClass.%s is not exactly one" % field)
        text = text.replace(needle, "\n    pub %s: " % field, 1)

    # TD keeps Scroll private in the header; promote for the wrapper.
    scroll = "\nunsafe fn Scroll("
    if text.count(scroll) != 1:
        raise SystemExit(
            "patch_monoc_td_output: private Scroll is not exactly one")
    text = text.replace(scroll, "\npub unsafe fn Scroll(", 1)

    if "construct(this" in text or "copy_assign(this" in text:
        raise SystemExit(
            "patch_monoc_td_output: a restored body already exists; the "
            "translation was not freshly normalised")

    block = restored_block(raw)
    marker = "impl MonoClass {"
    if text.count(marker) == 0:
        raise SystemExit("patch_monoc_td_output: MonoClass impl is missing")
    text = text.replace(marker, block + marker, 1)

    memmove_sites = text.count("::std::ptr::copy_nonoverlapping(")
    if memmove_sites != 5:
        raise SystemExit(
            "patch_monoc_td_output: memmove sites are not five (%d)"
            % memmove_sites)
    text = text.replace("::std::ptr::copy_nonoverlapping(",
                        "::std::ptr::copy(")

    # Pinning `long` to `cnc_long` (i32) truncated the MonoSegment
    # pointer cast in every RAM access: `(ptr as i32) + Offset(...)`
    # sign-extends a 32-bit fragment, not the backing-store address.
    # Widen both operands to usize (Offset values are page/cell
    # offsets, always small and non-negative).
    seg = "((*MonoSegment_0_get_mut()) as i32)"
    if text.count(seg) != 8:
        raise SystemExit(
            "patch_monoc_td_output: MonoSegment i32 casts are not eight (%d)"
            % text.count(seg))
    text = text.replace(seg, "((*MonoSegment_0_get_mut()) as usize)")
    offset_pat = re.compile(
        r"\+ \(unsafe \{ MonoClass::Offset\(((?:[^()]|\([^()]*\))*)\) \}\)")
    text, n_offset = offset_pat.subn(
        r"+ ((unsafe { MonoClass::Offset(\1) }) as usize)", text)
    if n_offset != 8:
        raise SystemExit(
            "patch_monoc_td_output: MonoSegment Offset sites are not eight (%d)"
            % n_offset)

    dest.write_text(text)
    print(f"patch_monoc_td_output: wrote {dest} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
