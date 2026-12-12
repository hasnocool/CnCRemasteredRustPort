#!/usr/bin/env python3
"""Prepare the ``netdlg_td`` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/NETDLG.CPP` includes `function.h`, `tcpip.h` and
`ccdde.h`. Measured with `tools/measure_units.py --defines shipped
TIBERIANDAWN/NETDLG.CPP`: **2733 own live lines** reaching
ColorListClass, CountDownTimerClass, DDEServerClass, EditClass,
EventClass, GadgetClass, GaugeClass, HouseClass, IPXAddressClass,
IPXGlobalConnClass, ListClass, TextButtonClass and TimerClass.
Unlike the Red Alert twin (six `//PG` stubs over an `#if (0)` body),
the TD body is live under the shipped defines (PATCH defined,
GERMAN/FRENCH off), so the stub carries the whole reached slice:
the flattened gadget hierarchy over a scripted Input queue, the
IPX/TCPIP/DDE recorders over scripted global-packet queues, the
multiplayer globals with their GLOBALS.CPP values, MessageListClass
with its shipped Input/Manage semantics, and the window layer.

What the pre-pass does, deterministically from the pristine source:

1. derives `netdlg_td.cpp` from `TIBERIANDAWN/NETDLG.CPP`, routing
   `function.h` at `netdlg_td.h` and dropping the `tcpip.h`/`ccdde.h`
   includes (the stub carries TcpipManagerClass/Winsock and
   DDEServerClass/Send_Data_To_DDE_Server);
2. asserts the extraction is verbatim apart from that routing;
3. asserts the shipped constants the stub pins: the TXT_* ids
   (CONQUER.H), the TPF_* flags and BOXSTYLE_* order and limits
   (DEFINES.H), the KN_* codes (WIN32LIB/KEYBOARD.H), the
   NetCommandType order (SESSION.H), COMMAND_AND_CONQUER
   (IPXGCONN.H), PATCH (DEFINES.H:45) and the MPlayerCountMin/Max
   values (GLOBALS.CPP);
4. asserts every shipped definition survived and the stub carries
   exactly the closure;
5. compiles both translation units to 0 errors under the exact flags
   `regen_netdlg_td.sh` uses.

Usage: prepare_netdlg_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "netdlg_td"
TD = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"
PRISTINE = TD / "NETDLG.CPP"

MEMBERS = (
    "bool Init_Network (void)",
    "void Shutdown_Network (void)",
    "bool Process_Global_Packet(GlobalPacketType *packet, IPXAddressClass *address)",
    "void Destroy_Connection(int id, int error)",
    "bool Remote_Connect(void)",
    "bool Server_Remote_Connect(void)",
    "bool Client_Remote_Connect(void)",
    "static int Net_Join_Dialog(void)",
    "static void Clear_Game_List (ListClass *gamelist)",
    "static void Clear_Player_List (ListClass *playerlist)",
    "static int Request_To_Join (char *playername, int join_index, ListClass *playerlist,",
    "static void Send_Join_Queries(int curgame, int gamenow, int playernow)",
    "static JoinEventType Get_Join_Responses(JoinStateType *joinstate, ListClass *gamelist,",
    "static int Net_New_Dialog(void)",
    "static JoinEventType Get_NewGame_Responses(ColorListClass *playerlist)",
    "unsigned long Compute_Name_CRC(char *name)",
    "void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index,",
    "void Wait_For_Focus (void)",
    "static int Net_Fake_New_Dialog(void)",
    "static int Net_Fake_Join_Dialog(void)",
)

STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class EditClass : public ControlClass {",
    "class ListClass : public ControlClass {",
    "class ColorListClass : public ListClass {",
    "class GaugeClass : public ControlClass {",
    "class IPXManagerClass {",
    "extern IPXManagerClass Ipx;",
    "class TcpipManagerClass {",
    "extern TcpipManagerClass Winsock;",
    "class DDEServerClass {",
    "DDE_CONNECTION_FAILED",
    "class IPXGlobalConnClass {",
    "COMMAND_AND_CONQUER = 0xaa01",
    "class MessageListClass {",
    "extern MessageListClass Messages;",
    "class HouseClass {",
    "typedef struct GlobalPacketType {",
    "uint32_t NameCRC;",
    "typedef struct NodeNameType {",
    "IPXAddressClass Address;\n\tunion {",
    "\t} Game;\n\tstruct {",
    "void Stub_PushKey(int key);",
    "void Stub_PushGlobalPacket(GlobalPacketType const & packet, IPXAddressClass const & address);",
    "void Stub_ResetAll(void);",
    "unsigned long Compute_Name_CRC(char * name);",
    "bool Init_Network(void);",
    "void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, unsigned long timeval);",
    "#define PATCH 1",
    "#define TXT_GAMENAME_MUSTBE_UNIQUE 663",
    "#define TXT_CONNECTION_LOST 296",
    "#define MPLAYER_BUILD_LEVEL_MAX 7",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def compile_all(root):
    for name in ("netdlgstub_td.cpp", "netdlg_td.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_netdlg_td: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("ToggleClass", "ControlClass"),
    ("TextButtonClass", "ToggleClass"),
    ("EditClass", "ControlClass"),
    ("ListClass", "ControlClass"),
    ("ColorListClass", "ListClass"),
    ("GaugeClass", "ControlClass"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    pristine = PRISTINE.read_bytes().decode("latin-1")
    conquer = (TD / "CONQUER.H").read_text(errors="replace")
    defines = (TD / "DEFINES.H").read_text(errors="replace")
    session = (TD / "SESSION.H").read_text(errors="replace")
    keyboard = (TD / "WIN32LIB" / "KEYBOARD.H").read_text(errors="replace")
    ipxgconn = (TD / "IPXGCONN.H").read_text(errors="replace")
    globals_cpp = (TD / "GLOBALS.CPP").read_text(errors="replace")

    require(conquer, r"#define\s+TXT_CONNECTION_LOST\s+296", "TXT_CONNECTION_LOST 296 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_GAMENAME_MUSTBE_UNIQUE\s+663", "TXT_GAMENAME_MUSTBE_UNIQUE 663 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_CAPTURE_THE_FLAG_COLON\s+671", "TXT_CAPTURE_THE_FLAG_COLON 671 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_THATGUYS_GAME_BRACKET\s+278", "TXT_THATGUYS_GAME_BRACKET 278 (CONQUER.H)")
    require(defines, r"TPF_6PT_GRAD\s+=0x0006", "TPF_6PT_GRAD 6 (DEFINES.H)")
    require(defines, r"TPF_USE_GRAD_PAL\s+=0x4000", "TPF_USE_GRAD_PAL 0x4000 (DEFINES.H)")
    require(defines, r"#define\s+PATCH\b", "PATCH defined (DEFINES.H)")
    require(defines, r"BOXSTYLE_GREEN_BORDER,", "BOXSTYLE_GREEN_BORDER (DEFINES.H)")
    require(defines, r"#define\s+MAX_PLAYERS\s+6", "MAX_PLAYERS 6 (DEFINES.H)")
    require(defines, r"#define\s+MPLAYER_BUILD_LEVEL_MAX\s+7", "MPLAYER_BUILD_LEVEL_MAX 7 (DEFINES.H)")
    require(defines, r"#define\s+COMPAT_MESSAGE_LENGTH\s+28", "COMPAT_MESSAGE_LENGTH 28 (DEFINES.H)")
    require(defines, r"#define\s+MESSAGE_HEAD_MAGIC_NUMBER\s+0xFACE", "MESSAGE_HEAD_MAGIC_NUMBER 0xFACE (DEFINES.H)")
    require(session, r"NET_QUERY_GAME,", "NET_QUERY_GAME first (SESSION.H)")
    require(session, r"typedef struct NodeNameTag", "NodeNameType (SESSION.H)")
    require(session, r"typedef struct NodeNameTag \{[\s\S]*?union \{[\s\S]*?unsigned char IsOpen;[\s\S]*?unsigned long LastTime;", "NodeNameType union Game (SESSION.H)")
    require(keyboard, r"WWKEY_BTN_BIT\s+= 0x8000", "WWKEY_BTN_BIT 0x8000 (KEYBOARD.H)")
    require(keyboard, r"KN_ESC\s+= KA_ESC", "KN_ESC (KEYBOARD.H)")
    require(keyboard, r"KN_LMOUSE\s+= KA_LMOUSE", "KN_LMOUSE (KEYBOARD.H)")
    require(ipxgconn, r"COMMAND_AND_CONQUER\s*=\s*0xaa01", "COMMAND_AND_CONQUER 0xaa01 (IPXGCONN.H)")
    require(globals_cpp, r"MPlayerCountMin\[2\] = \{1,0\}", "MPlayerCountMin {1,0} (GLOBALS.CPP)")
    require(globals_cpp, r"MPlayerCountMax\[2\] = \{50,12\}", "MPlayerCountMax {50,12} (GLOBALS.CPP)")
    require(globals_cpp, r"MPlayerGColors\[MAX_MPLAYER_COLORS\] = \{\s*5,", "MPlayerGColors shipped values (GLOBALS.CPP)")

    derived = pristine
    for old, new in (('#include "function.h"', '#include "netdlg_td.h"'),
                     ('#include "tcpip.h"\n', ""),
                     ('#include "ccdde.h"\n', "")):
        if derived.count(old) != 1:
            raise SystemExit("prepare_netdlg_td: %s include not found once" % old)
        derived = derived.replace(old, new, 1)
    dest = root / "netdlg_td.cpp"
    # Pin-aware: the stub is pinned in place by regen's cnc_long pass, so
    # pin the derived TU too; otherwise the fresh unpinned TU mismatches
    # the pinned stub (MAX deduction, Compute_Name_CRC return type,
    # Add_CRC argument). MEMBERS below still check the unpinned text.
    from cnc_long import pin_long
    dest.write_text(pin_long(derived), encoding="latin-1")
    # Verbatim apart from the routing above (and the pin).
    expect = PRISTINE.read_bytes().decode("latin-1")
    for old, new in (('#include "function.h"', '#include "netdlg_td.h"'),
                     ('#include "tcpip.h"\n', ""),
                     ('#include "ccdde.h"\n', "")):
        expect = expect.replace(old, new, 1)
    assert dest.read_bytes().decode("latin-1") == pin_long(expect), "extraction is not verbatim apart from routing"
    for member in MEMBERS:
        if member not in derived:
            raise SystemExit("prepare_netdlg_td: missing body %r" % member)
    if '#include "function.h"' in derived:
        raise SystemExit("prepare_netdlg_td: umbrella include survived")

    stub = (root / "netdlgstub_td.h").read_text()
    # Pin-aware: regen's cnc_long pass rewrites the stub in place
    # (`unsigned long` -> `cnc_ulong`), so normalise pinned forms back
    # before checking the shipped spellings.
    stub_check = re.sub(r"\bcnc_ulong\b", "unsigned long", stub)
    stub_check = re.sub(r"\bcnc_long\b", "long", stub_check)
    for needle in STUB_REQUIRED:
        if needle not in stub_check:
            raise SystemExit("prepare_netdlg_td: stub missing %r" % needle)
    header = (root / "netdlg_td.h").read_text()
    if '#include "netdlgstub_td.h"' not in header:
        raise SystemExit("prepare_netdlg_td: netdlg_td.h does not route at the stub")
    compile_all(root)
    write_hierarchy(root)
    print("prepare_netdlg_td: wrote %s (%d bytes), compiles clean" % (dest, len(derived.encode("latin-1"))))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
