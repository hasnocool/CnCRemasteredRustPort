#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_dde_td. Usage: IN.rs OUT.rs

Asserts the shipped shape, then restores the destructor the normaliser
dropped with cpp2rust's runtime trait (`Instance_Class::~Instance_Class`
at TIBERIANDAWN/DDE.CPP:148-151: `DdeUninitialize(id_inst);`) as a plain `destruct`
method the lib.rs ABI calls. Everything else in the generated code is
published already: `Instance_Class`'s fields are `pub`, and the three
static members (`id_inst_1`, `process_pokes_2`, `ascii_name_3`) carry
their `pub` get/get_mut accessors.
"""
import sys
from pathlib import Path

DESTRUCT = """pub unsafe fn destruct(this: *mut Self) {
        (unsafe {
            DdeUninitialize_11((*id_inst_1_get_mut()))
        });
    }
"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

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
