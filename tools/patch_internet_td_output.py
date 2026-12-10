#!/usr/bin/env python3
"""Semantic fixes the INTERNET.CPP translation needs. Usage: IN.rs OUT.rs

1. **`atol` / `strrchr`**: the normaliser leaves `atol_50` undefined
   and `libc::strrchr` in `Just_Path`; both reroute to the crate's
   `cnc_internet_atol` / `cnc_internet_strrchr` helpers (`lib.rs`),
   over the same leading-integer / last-separator semantics.
2. **Default constructor**: cpp2rust drops `RawFileClass`'s
   default constructor (the `RawFileClass wchat_file;` local in
   `Check_From_WChat` is zeroed without a call); it is restored as
   `construct` and called at the declaration site.
3. **Bit-field truncation**: cpp2rust expands `SpecialClass`'s
   one-bit fields to full `u32`s, so the two INI writes
   (`IsShadowGrow`, `IsCaptureTheFlag`) mask back to one bit, as the
   shipped bit fields do. The remaining writes are literals 0/1.
"""
import sys
from pathlib import Path


def sub(text: str, old: str, new: str, label: str, count: int = 1) -> str:
    n = text.count(old)
    if n != count:
        raise SystemExit(f"patch_internet_td: {label}: expected {count}, got {n}")
    return text.replace(old, new)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_internet_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    text = sub(text, "atol_91(", "cnc_internet_atol(", "atol reroute")
    text = sub(text, "libc::strrchr(", "cnc_internet_strrchr(", "strrchr reroute")

    text = sub(
        text,
        "(*Special_1_get_mut()).IsCaptureTheFlag = ((unsafe {",
        "(*Special_1_get_mut()).IsCaptureTheFlag = (((unsafe {",
        "IsCaptureTheFlag open",
    )
    text = sub(
        text,
        "    }) as u32);\n    (*PlanetWestwoodGameID_82_get_mut())",
        "    }) as u32) & 1);\n    (*PlanetWestwoodGameID_82_get_mut())",
        "IsCaptureTheFlag close",
    )

    text = sub(
        text,
        "impl RawFileClass {\npub unsafe fn construct_1(",
        "impl RawFileClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (*this).FileName[0] = 0;\n"
        "        (*record_8_get_mut()).RawCtorCalls.postfix_inc();\n"
        "    }\n"
        "pub unsafe fn construct_1(",
        "RawFileClass default ctor",
    )
    text = sub(
        text,
        "let mut wchat_file: RawFileClass = std::mem::zeroed();",
        "let mut wchat_file: RawFileClass = std::mem::zeroed();\n"
        "    (unsafe { RawFileClass::construct(&raw mut wchat_file) });",
        "RawFileClass default ctor call",
    )

    # Text_String's snprintf: single "%d" site in the stub TU.
    if "cnc_snprintf(" not in text:
        raise SystemExit("patch_internet_td: cnc_snprintf call site missing")
    text += """
/// `snprintf` for the stub TU's single `"%d"` site (Text_String).
pub unsafe fn cnc_snprintf(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg: i32,
) -> i32 {
    unsafe {
        if dst.is_null() || size == 0 {
            return 0;
        }
        let text = format!("{}", arg);
        let bytes = text.as_bytes();
        let n = bytes.len().min(size - 1);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, n);
        *dst.add(n) = 0;
        n as i32
    }
}
"""

    if "libc::" in text:
        raise SystemExit("patch_internet_td: a libc:: reference survived")

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
