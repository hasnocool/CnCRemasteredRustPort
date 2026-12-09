#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``mpmgrd`` translation needs.

``REDALERT/MPMGRD.CPP`` is the shipped ``MPlayerManClass``: the private and
global packet queues over the MGen VxD, the connection bookkeeping and the
message routing. The normaliser drops everything cpp2rust put behind its
``DefaultConstructibleUnsafe`` trait, which for this unit is the shipped
constructor. The post-pass restores it verbatim (``MPMGRD.CPP:60-76``): the
``MGenGetMasterNode`` size check that ``exit(-234)``s, ``LPCGetMPAddr``, and
the ``CONNECT_MAX`` loop clearing the address/id/name tables.

The rest is the ABI boundary. The MGen/LPC entry points are not this unit's
storage; they are the synthetic queue model in ``mpmgrdstub.cpp`` and in the
crate's ``lib.rs``. cpp2rust emits them with a numeric suffix; the post-pass
routes every call at the crate's ``#[no_mangle]`` spelling.

Every assertion is a shape assertion read off the shipped source, and the
post-state is asserted after the rewrites.

Usage: patch_mpmgrd_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "    _myAddr: i32,",
    "    _Connections: [i32; 7],",
    "    _ID: [i32; 7],",
    "    _Names: [[c_char; 128]; 7],",
    "    _nConnections: i32,",
)

METHODS = (
    "Send_Private_Message",
    "Get_Private_Message",
    "Send_Global_Message",
    "Get_Global_Message",
    "Service",
    "Create_Connection",
    "Delete_Connection",
    "Connection_Name",
    "Connection_Address",
    "Num_Connections",
    "Connection_ID",
    "Connection_Index",
    "Global_Num_Send",
    "Global_Num_Receive",
    "Private_Num_Send",
    "Private_Num_Receive",
    "Reset_Response_Time",
    "Response_Time",
    "Set_Timing",
    "Configure_Debug",
    "Mono_Debug_Print",
    "Init",
    "Find_Num_Connections",
    "Flush_All",
)

# The queue numbers the shipped unit names (`MPMGRD.CPP:43-53`).
QUEUE_CALLS = (
    "MGenMoveTo_3(0, 1)",   # FREEQUEUE -> DOSWORKQUEUE
    "MGenMoveTo_3(1, 3)",   # DOSWORKQUEUE -> WINSENDQUEUE
    "MGenMoveTo_3(4, 1)",   # DOSPENDINGQUEUE -> DOSWORKQUEUE
    "MGenMoveTo_3(1, 0)",   # DOSWORKQUEUE -> FREEQUEUE
    "MGenMoveTo_3(1, 16)",  # DOSWORKQUEUE -> GWINSENDQUEUE
    "MGenMoveTo_3(17, 1)",  # GDOSPENDINGQUEUE -> DOSWORKQUEUE
    "MGenGetQueueCtr_6(17)",  # Global_Num_Receive
    "MGenGetQueueCtr_6(4)",   # Private_Num_Receive
    "MGenFlushNodes_8(4, 0)",
    "MGenFlushNodes_8(17, 0)",
)

REBINDS = (
    ("MGenMoveTo_3(", "crate::MGenMoveTo("),
    ("PostWindowsMessage_4(", "crate::PostWindowsMessage("),
    ("Yield_5(", "crate::Yield("),
    ("MGenGetQueueCtr_6(", "crate::MGenGetQueueCtr("),
    ("GetGameDef_7(", "crate::GetGameDef("),
    ("MGenFlushNodes_8(", "crate::MGenFlushNodes("),
)

CONSTRUCT = '''impl MPlayerManClass {
    /// `MPlayerManClass::MPlayerManClass` (`MPMGRD.CPP:60-76`): the VxD node
    /// size check, the LPC address, and the `CONNECT_MAX` clear loop.
    pub unsafe fn construct(this: *mut Self) {
        let mut size: u32 = 0;
        crate::MGenGetMasterNode(&raw mut size);
        if (size as usize) != ::std::mem::size_of::<RTQ_NODE>() {
            std::process::exit(-234);
        }
        (*this)._myAddr = crate::LPCGetMPAddr();
        (*this)._nConnections = 0;
        for i in 0..7 {
            (*this)._Connections[i as usize] = 0;
            cnc_strcpy((*this)._Names[i as usize].as_mut_ptr(), c"".as_ptr());
        }
    }
}
'''

DEFAULT = '''impl Default for MPlayerManClass {
    fn default() -> Self {
        unsafe {
            let mut __v: MPlayerManClass = std::mem::zeroed();
            MPlayerManClass::construct(&raw mut __v);
            __v
        }
    }
}
'''


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    # --- shape assertions, read off the shipped unit ---------------------
    for field in FIELDS:
        if field not in text:
            raise SystemExit("patch_mpmgrd: field `%s` is missing" % field.strip())
    for method in METHODS:
        if "fn %s(" % method not in text:
            raise SystemExit("patch_mpmgrd: method `%s` is missing" % method)
    for call in QUEUE_CALLS:
        if call not in text:
            raise SystemExit("patch_mpmgrd: queue call `%s` is missing" % call)
    if "ConnManClass_IPXConnTag_CONNECTION_NONE: ConnManClass_IPXConnTag = -1;" not in text:
        raise SystemExit("patch_mpmgrd: CONNECTION_NONE is not -1")
    if "(((160) * (60)) / (1000))" not in text:
        raise SystemExit("patch_mpmgrd: Response_Time arithmetic changed")
    if "pub struct RTQ_NODE" not in text or "pub rtqDatum: *mut c_void," not in text:
        raise SystemExit("patch_mpmgrd: the RTQ_NODE closure is missing")
    if "pub struct TGAMEDEF" not in text or "pub numPlayers: i32," not in text:
        raise SystemExit("patch_mpmgrd: the TGAMEDEF closure is missing")

    # --- the crate root reads the state through the generated fields -----
    pub_fields = tuple(field.replace("    ", "    pub ", 1) for field in FIELDS)
    for field in FIELDS:
        text = text.replace(field, field.replace("    ", "    pub ", 1))

    # --- the constructor the normaliser dropped --------------------------
    pattern = re.compile(
        r"impl Default for MPlayerManClass \{.*?\n\}\n", re.S)
    if not pattern.search(text):
        raise SystemExit("patch_mpmgrd: the normalised Default impl is missing")
    text = pattern.sub(CONSTRUCT + "\n" + DEFAULT, text, count=1)

    # --- the ABI boundary ------------------------------------------------
    for old, new in REBINDS:
        if old not in text:
            raise SystemExit("patch_mpmgrd: `%s` is missing" % old)
        text = text.replace(old, new)
    if re.search(r"MGen\w+_\d\(", text):
        raise SystemExit("patch_mpmgrd: a suffixed extern call survived")
    if "cpp2rust_exit" in text:
        raise SystemExit("patch_mpmgrd: cpp2rust_exit survived")

    # --- post-state assertions ------------------------------------------
    for field in pub_fields:
        if field not in text:
            raise SystemExit("patch_mpmgrd: field `%s` is not public" % field.strip())
    if "pub unsafe fn construct(this: *mut Self)" not in text:
        raise SystemExit("patch_mpmgrd: the constructor was not restored")
    if "crate::MGenGetMasterNode(&raw mut size)" not in text:
        raise SystemExit("patch_mpmgrd: the size check was not restored")
    if "std::process::exit(-234)" not in text:
        raise SystemExit("patch_mpmgrd: the exit code was not restored")
    for old, new in REBINDS:
        if new not in text:
            raise SystemExit("patch_mpmgrd: `%s` was not rebound" % new)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
