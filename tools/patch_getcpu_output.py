#!/usr/bin/env python3
"""Check GETCPU's translated body and bind its three CPUID.ASM symbols."""
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    matches = list(re.finditer(r"pub unsafe fn Get_CPU_Type_\d+\s*\(", text))
    if len(matches) != 1:
        raise SystemExit("patch_getcpu_output: expected one Get_CPU_Type, found %d" % len(matches))
    start = matches[0].start()
    brace = text.find("{", matches[0].end())
    depth, end = 0, -1
    for i in range(brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if end < 0:
        raise SystemExit("patch_getcpu_output: Get_CPU_Type braces are unbalanced")
    body = text[start:end]
    for token in ("Detect_MMX_Availability", "CPUType", "VendorID", "strncpy", "vendor_id_length"):
        if token not in body:
            raise SystemExit("patch_getcpu_output: Get_CPU_Type lost " + token)
    if "Init_MMX" in text or "Get_CPU_Clock" in text:
        raise SystemExit("patch_getcpu_output: unrelated assembly closure survived")

    # cpp2rust drops the extern declarations and invents local LazyCells and a
    # suffixed function. Re-bind all three to CPUID.ASM's actual C symbols.
    text = text.replace("Detect_MMX_Availability_3()", "detect_mmx_availability()")
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut CPUType_\d+\)\)",
        "CPU_TYPE", text)
    text = re.sub(
        r"\(&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut VendorID_\d+\)\)\s*as \*mut c_char\)",
        "(&raw mut VENDOR_ID as *mut c_char)", text)
    text = re.sub(
        r"\(&mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut VendorID_\d+\)\)\[\s*\(?\d+\)?\s*as usize\]\s*as \*mut c_char\)",
        "(&raw mut VENDOR_ID as *mut c_char)", text)
    for stale in ("Detect_MMX_Availability_3", "CPUType_0", "VendorID_1", "LazyCell"):
        if stale in text:
            raise SystemExit("patch_getcpu_output: could not re-bind " + stale)

    if 'link_name = "Detect_MMX_Availability"' not in text:
        text += '''

// CPUID.ASM's closure, implemented by cnc_getcpu's Rust root on x86-64.
unsafe extern "C" {
    #[link_name = "Detect_MMX_Availability"]
    fn detect_mmx_availability() -> i32;
    #[link_name = "CPUType"]
    static mut CPU_TYPE: i8;
    #[link_name = "VendorID"]
    static mut VENDOR_ID: i8;
}
'''
    for bad in ("std::cell::LazyCell::", "libcc2rs::"):
        if bad in text:
            raise SystemExit("patch_getcpu_output: %s survived" % bad)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_getcpu_output: braces are unbalanced")
    dest.write_text(text)
    print("patch_getcpu_output: Get_CPU_Type shape pinned; CPUID.ASM closure bound -> %s" % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
