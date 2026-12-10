#!/usr/bin/env python3
"""Post-cpp2rust fixes for the ``init`` extraction.

Asserts the shipped shape it relies on, then:
  * lowers the one `switch!` (Init_CDROM_Access) to a plain `match`;
  * maps the four `libc::` names onto the crate closure helpers
    (`cnc_strcasecmp`, `cnc_puts`, `cnc_time` -- the last is a fixed
    reading so `Init_Random`'s srand/rand path stays deterministic);
  * retargets `Map.SidebarClass::Activate(1)` (the translator drops the
    `SidebarClass` base from `DisplayClass`) onto `DisplayClass::Activate`
    and restores the base's `ActivateCount` field on the struct;
  * asserts the two extern globals (`UnitBuildPenalty`, `RandNumb` --
    extern "C" 32-bit long) are defined in the stub, so the normaliser
    emits their accessors.

Usage: patch_init_output.py IN OUT
"""
import re
import sys
from pathlib import Path


def sub_once(text, old, new, what):
    assert old in text, f"patch_init: missing {what}: {old[:60]!r}"
    return text.replace(old, new, 1)


def main() -> int:
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    # switch! -> match (single site, Init_CDROM_Access error switch).
    assert text.count("switch!(match error {") == 1, "patch_init: switch! count"
    text = text.replace("switch!(match error {", "match error {", 1)
    start = text.index("match error {")
    close = text.index("\n            });", start)
    text = text[:close] + "\n            }" + text[close + len("\n            });"):]

    # libc names onto the closure.
    assert "libc::strcasecmp(a, b)" in text
    text = text.replace("libc::strcasecmp(a, b)", "cnc_strcasecmp(a, b)")
    n = text.count("libc::puts(")
    assert n == 2, f"patch_init: puts sites {n}"
    text = text.replace("libc::puts(", "cnc_puts(")
    assert "libc::time(std::ptr::null_mut())" in text
    text = text.replace("libc::time(std::ptr::null_mut())", "cnc_time(std::ptr::null_mut())")
    assert "libc::" not in text, "patch_init: stray libc:: remains"

    # SidebarClass::Activate on Map -> DisplayClass::Activate.
    assert text.count("SidebarClass::Activate(") == 1
    text = text.replace("SidebarClass::Activate(", "DisplayClass::Activate(")
    assert "pub struct DisplayClass {\n" in text
    text = text.replace(
        "pub struct DisplayClass {\n",
        "pub struct DisplayClass {\n    pub ActivateCount: i32,\n",
        1,
    )

    # Extern globals are defined in initstub.cpp, so the normaliser emits
    # their OnceLock definitions and accessors directly.
    for needle in ("pub unsafe fn UnitBuildPenalty_205_get_mut",
                   "pub unsafe fn RandNumb_206_get_mut"):
        assert needle in text, f"patch_init: missing {needle}"

    # delete[] on SpeechBuffer: cpp2rust divides the usable size by
    # size_of::<()>() (zero) and panics; the allocation was
    # `new char[SPEECH_BUFFER_SIZE]`, so spell that length (the
    # patch_bfiofile precedent).
    old_free = ("cnc_malloc_usable_size(__p as *mut c_void)\n"
                "                                    / ::std::mem::size_of::<()>(),")
    assert text.count(old_free) == 1, "patch_init: delete[] site"
    text = text.replace(old_free, "50000usize,")

    # CRCEngine accumulation is 32-bit wrapping arithmetic (MSVC long);
    # spell it so debug builds match release instead of panicking.
    text, n = re.subn(
        r"\(\(\(unsafe \{ Init_Lrotl_0\(\(\(\*this\)\.CRC as u32\), 1\) \}\) as i32\)\s*\+ \(\(\*this\)\.StagingBuffer\.Composite\)\)",
        "((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32).wrapping_add((*this).StagingBuffer.Composite)",
        text,
    )
    assert n == 1, "patch_init: Value() add"
    text, n = re.subn(
        r"\(\(\(unsafe \{ Init_Lrotl_0\(\(\(\*this\)\.CRC as u32\), 1\) \}\) as i32\) \+ \(composite\)\)",
        "((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32).wrapping_add(composite)",
        text,
    )
    assert n == 1, "patch_init: buffer add"

    # Shape assertions: the shipped bodies the harness sweeps must survive.
    for needle in (
        "pub unsafe fn Obfuscate_",
        "pub unsafe fn Calculate_CRC_",
        "pub unsafe fn Parse_Command_Line_",
        "pub unsafe fn Init_Random_",
        "pub unsafe fn Save_Recording_Values_",
        "pub unsafe fn Load_Recording_Values_",
        "pub unsafe fn Init_Game_",
        "pub unsafe fn Select_Game_",
        "strtok_255",
        "sscanf_256",
        "isgraph_258",
        "srand_262",
        "rand_263",
        "strncasecmp_5",
    ):
        assert needle in text, f"patch_init: missing {needle}"
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
