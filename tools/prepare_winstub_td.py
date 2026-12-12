#!/usr/bin/env python3
"""Prepare the `winstub_td` extraction for cpp2rust.

`TIBERIANDAWN/WINSTUB.CPP` includes `function.h` (umbrella),
`tcpip.h`, and `filepcx.h` mid-file: 210 own live lines under
the shipped defines (TRUE_FALSE_DEFINED, ENGLISH, WIN32, NDEBUG --
the TD unit carries no `Assert_Failure` at all).
All includes route at `winstubstub.h`; the stub closure (focus/sound
recorders, message-box/mouse/keyboard hooks, PCX file/buffer types,
palette interpolation tables) is translated with the unit from
`winstubstub.cpp`. Asserts every live member is present and compiles
both TUs under the shipped flags.

Usage: prepare_winstub.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "winstub_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "WINSTUB.CPP"

DEFINES = ["-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG"]

MEMBERS = (
    "void output(short,short)",
    "unsigned long CCFocusMessage = WM_USER+50;",
    "void Focus_Loss(void)",
    "void Focus_Restore(void)",
    "void Check_For_Focus_Loss(void)",
    "HANDLE DebugFile = INVALID_HANDLE_VALUE;",
    "void CCDebugString (char *string)",
    "bool InDebugger = false;",
    "bool ReadyToQuit = false;",
    "ThemeType OldTheme = THEME_NONE;",
    "int ShowCommand;",
    "void Create_Main_Window ( HANDLE instance ,int command_show , int width , int height )",
    "void Window_Dialog_Box(HANDLE  hinst, LPCTSTR  lpszTemplate, HWND  hwndOwner, DLGPROC  dlgprc)",
    "int\tDebugColour=1;",
    "void Colour_Debug (int call_number)",
    "BOOL Any_Locked (void)",
    "unsigned char\t*VQPalette;",
    "void Flag_To_Set_Palette(unsigned char *palette,long numbytes,unsigned long slowpal)",
    "void Check_VQ_Palette_Set(void)",
    "void __cdecl SetPalette(unsigned char *palette,long,unsigned long)",
    "void Memory_Error_Handler(void)",
    "void Load_Title_Screen(char *name, GraphicViewPortClass *video_page, unsigned char *palette)",
    "GraphicBufferClass* Read_PCX_File(char* name, char* palette, void *Buff, long Size)",
)


def derive_cpp(text: str) -> str:
    routes = (
        '#include\t"function.h"',
        '#include "tcpip.h"',
        '#include "filepcx.h"',
    )
    for inc in routes:
        if text.count(inc) != 1:
            raise SystemExit(f"prepare_winstub_td: include {inc!r} not found once")
        text = text.replace(inc, '#include "winstubstub.h"', 1)
    return text


WIDTH_PINS = (
    "typedef uint32_t WPARAM;",
    "typedef int32_t LPARAM;",
    "typedef void *DLGPROC;",
    'static_assert(sizeof(WPARAM) == 4, "WPARAM must be Win32 32-bit");',
    'static_assert(sizeof(LPARAM) == 4, "LPARAM must be Win32 32-bit");',
    'static_assert(sizeof(DLGPROC) == sizeof(void *), "DLGPROC must be pointer-sized");',
)


def check_winstub_widths(root: Path):
    """Win32 width pins in the stub header: WPARAM (UINT_PTR) and LPARAM
    (LONG_PTR) are 32-bit on Win32; DLGPROC is pointer-sized. Fail loudly
    if the header drifted back to the host's 64-bit widths."""
    header = root / "winstubstub.h"
    text = header.read_text()
    for pin in WIDTH_PINS:
        if pin not in text:
            raise SystemExit(f"prepare_winstub_td: {header} lost the Win32 width pin {pin!r}")
    for bad in ("typedef uintptr_t WPARAM;", "typedef intptr_t LPARAM;",
                "typedef intptr_t DLGPROC;"):
        if bad in text:
            raise SystemExit(f"prepare_winstub_td: {header} still carries the 64-bit {bad!r}")


def compile_check(root: Path):
    check_winstub_widths(root)
    for src in ("winstubstub.cpp", "winstub.cpp"):
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            *DEFINES, "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / src), "-o", "/tmp/cnc_winstub_td_prepare.o",
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(f"prepare_winstub_td: compile check failed for {src}\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    text = derive_cpp(PRISTINE_CPP.read_bytes().decode("latin-1"))
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_winstub_td: missing body {member!r}")
    for bad in ('"function.h"', '"tcpip.h"', '"filepcx.h"'):
        if bad in text:
            raise SystemExit(f"prepare_winstub_td: umbrella survived {bad!r}")
    dest = root / "winstub.cpp"
    dest.write_bytes(text.encode("latin-1"))
    compile_check(root)
    print(f"prepare_winstub_td: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
