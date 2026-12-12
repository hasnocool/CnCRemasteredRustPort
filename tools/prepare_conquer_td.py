#!/usr/bin/env python3
"""Validate conquer_td extraction (TIBERIANDAWN/CONQUER.CPP). Idempotent."""
import json
import subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "conquer_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["void Main_Game(int argc, char *argv[])", "void Keyboard_Process(KeyNumType &input)",
           "bool Color_Cycle(void)", "void Call_Back(void)", "char const *Language_Name(char const *basename)",
           "SourceType Source_From_Name(char const *name)", "char const *Name_From_Source(SourceType source)",
           "TheaterType Theater_From_Name(char const *name)", "FacingType KN_To_Facing(int input)",
           "bool Main_Loop()", "cnc_long MixFileHandler(VQAHandle *vqa, cnc_long action, void *buffer, cnc_long nbytes)",
           "void Play_Movie(char const * name, ThemeType theme, bool clrscrn)", "void Unselect_All(void)",
           "char const * Fading_Table_Name(char const * base, TheaterType theater)",
           "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)", "void Trap_Object(void)",
           "void Handle_Team(int team, int action)", "void Handle_View(int view, int action)",
           "int Get_CD_Index (int cd_drive, int timeout)", "bool Force_CD_Available(int cd)",
           "cnc_ulong Disk_Space_Available(void)", "void Validate_Error(char *name)",
           "void const * Hires_Retrieve(char *name)", "int Get_Resolution_Factor(void)",
           "void Blit_Hid_Page_To_Seen_Buff(void)", "void Shake_The_Screen(int shakes, HousesType house)"]
HOIST_ONLY_PAIRS = [
    ("TechnoClass", "ObjectClass"),
    ("FootClass", "TechnoClass"),
    ("BuildingClass", "TechnoClass"),
    ("UnitClass", "TechnoClass"),
    ("InfantryClass", "TechnoClass"),
    ("AircraftClass", "TechnoClass"),
    ("AnimClass", "ObjectClass"),
    ("BulletClass", "ObjectClass"),
    ("UnitTypeClass", "TechnoTypeClass"),
    ("BuildingTypeClass", "TechnoTypeClass"),
    ("InfantryTypeClass", "TechnoTypeClass"),
    ("AircraftTypeClass", "TechnoTypeClass"),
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
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    # Pin-aware (mirrors prepare_conquer.py): pin in-prepare so the
    # verbatim/member asserts below see the pinned forms regen produces.
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    # Pinning makes TARGET == cnc_long == int, so the stub's
    # EventClass(EventType,int) house overload now collides with
    # EventClass(EventType,TARGET) (pre-pin TARGET was 64-bit long).
    # RA conquer's stub keeps these distinct via HousesType; mirror
    # that here and cast the one ALLY call site to match.
    stub_path = root / "conquer_tdstub.h"
    stub = stub_path.read_text(errors="replace")
    stub_new = stub.replace(
        "EventClass(EventType t, int h) : Type(t), Target(0), Mission(0), House(h) {}",
        "EventClass(EventType t, HousesType h) : Type(t), Target(0), Mission(0), House(h) {}")
    if stub_new != stub:
        stub_path.write_text(stub_new)
    cpp_path = root / "conquer_td.cpp"
    cpp_text = cpp_path.read_text(errors="replace")
    cpp_new = cpp_text.replace(
        "(int)CurrentObject[0]->Owner()", "(HousesType)CurrentObject[0]->Owner()")
    if cpp_new != cpp_text:
        cpp_path.write_text(cpp_new)
    cpp = (root / "conquer_td.cpp").read_text(errors="replace")
    assert '#include "conquer_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/CONQUER.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include\t"function.h"', b'#include "conquer_td.h"', 1).decode("utf-8", "surrogateescape")).replace("(int)CurrentObject[0]->Owner()", "(HousesType)CurrentObject[0]->Owner()").encode("utf-8", "surrogateescape")
    assert ws_eq((root / "conquer_td.cpp").read_bytes(), expect), "not verbatim apart from routing"
    h = (root / "conquer_td.h").read_bytes()
    oh = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/CONQUER.H").read_bytes()
    assert h == pin_long((b'#include "conquer_tdstub.h"\n' + oh).decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape"), "conquer_td.h not verbatim apart from stub include"
    for tu in ["conquer_td.cpp", "conquer_tdstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_conquer_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    write_hierarchy(root)
    print("prepare_conquer_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
