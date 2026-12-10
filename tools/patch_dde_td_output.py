#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_dde_td. Usage: IN.rs OUT.rs

Asserts the shipped shape, then:

1. restores the destructor the normaliser dropped with cpp2rust's
   runtime trait (`Instance_Class::~Instance_Class` at
   TIBERIANDAWN/DDE.CPP:148-151: `DdeUninitialize(id_inst);`) as a
   plain `destruct` method the lib.rs ABI calls;
2. pins every Win32 `DWORD`-origin `u64` to `u32`: `id_inst`
   (`DDE.H:155`), `Poke_Server`'s length (`DDE.H:85`),
   `dde_callback`'s `dwData1`/`dwData2` (`DDE.H:145-146`) and the
   DDEML `idInst`/`cbDataSize`/`dwTimeout` parameters plus the
   recorder fields that mirror them. The C++ side is pinned in
   `prepare_dde_td.py`/`ddestub_td.h` (`DWORD` -> `uint32_t`), so
   cpp2rust may already emit `u32`; each replacement accepts either
   form and fails if neither is present.

Everything else in the generated code is published already:
`Instance_Class`'s fields are `pub`, and the three static members
(`id_inst_1`, `process_pokes_2`, `ascii_name_3`) carry their `pub`
get/get_mut accessors.
"""
import re
import sys
from pathlib import Path

DESTRUCT = """pub unsafe fn destruct(this: *mut Self) {
        (unsafe {
            DdeUninitialize_11((*id_inst_1_get_mut()))
        });
    }
"""

# (u64 form, u32 form) pairs for every DWORD-origin site. The C++ pin
# may already yield the u32 form; either is accepted, neither fails.
WIDTH_PINS = (
    ("pub UninitId: u64,", "pub UninitId: u32,"),
    ("pub ConnectId: u64,", "pub ConnectId: u32,"),
    ("pub TransactLen: u64,", "pub TransactLen: u32,"),
    ("pub TransactTimeout: u64,", "pub TransactTimeout: u32,"),
    ("UninitId: 0_u64,", "UninitId: 0_u32,"),
    ("ConnectId: 0_u64,", "ConnectId: 0_u32,"),
    ("TransactLen: 0_u64,", "TransactLen: 0_u32,"),
    ("TransactTimeout: 0_u64,", "TransactTimeout: 0_u32,"),
    ("DdeUninitialize_11(mut idInst: u64)", "DdeUninitialize_11(mut idInst: u32)"),
    ("mut idInst: u64,", "mut idInst: u32,"),
    ("mut cbDataSize: u64,", "mut cbDataSize: u32,"),
    ("mut dwTimeout: u64,", "mut dwTimeout: u32,"),
    ("mut pdwResult: *mut u64,", "mut pdwResult: *mut u32,"),
    ("let mut n: u64 = cbDataSize;", "let mut n: u32 = cbDataSize;"),
    ("mut poke_length: u64,", "mut poke_length: u32,"),
    ("mut _a6: u64,", "mut _a6: u32,"),
    ("mut _a7: u64,", "mut _a7: u32,"),
    ("id_inst_1_SyncCell(unsafe {  0_u64", "id_inst_1_SyncCell(unsafe {  0_u32"),
    ("-> &'static u64 {", "-> &'static u32 {"),
    ("-> &'static mut u64 {", "-> &'static mut u32 {"),
)


def pin_widths(text: str) -> str:
    for old, new in WIDTH_PINS:
        if old == new:
            continue
        if old in text:
            text = text.replace(old, new)
        elif new not in text:
            raise SystemExit(f"patch_dde_td: width pin neither form found: {old!r}")
    # SyncCell wrappers and the timeout cast vary with cpp2rust output.
    lt, gt = chr(60), chr(62)
    text = text.replace(f"id_inst_1_SyncCell{lt}u64{gt}", f"id_inst_1_SyncCell{lt}u32{gt}")
    text = text.replace("as u64", "as u32")
    if re.search(r"\b(?:u64|i64)\b", text):
        raise SystemExit("patch_dde_td: unpinned 64-bit width remains")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text = pin_widths(text)

    if "pub unsafe fn destruct(" in text:
        raise SystemExit("patch_dde_td: destruct already present")
    if text.count("pub unsafe fn DdeUninitialize_11(") != 1:
        raise SystemExit("patch_dde_td: DdeUninitialize_11 not found once")
    if text.count("pub unsafe fn Enable_Callback(") != 1:
        raise SystemExit("patch_dde_td: Enable_Callback not found once")
    if text.count("pub unsafe fn construct(") != 1:
        raise SystemExit("patch_dde_td: construct not found once")
    anchor = "pub unsafe fn Enable_Callback("
    text = text.replace(anchor, DESTRUCT + anchor, 1)

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
