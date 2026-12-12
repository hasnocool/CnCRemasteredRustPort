#!/usr/bin/env python3
"""Validate queue extraction (REDALERT/QUEUE.CPP). Idempotent."""
import json
import re
import subprocess, sys
from pathlib import Path
from class_hierarchy import scan_hierarchy
sys.path.insert(0, str(Path(__file__).resolve().parent))
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "queue"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination)",
           "bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination, SpeedType speed, MPHType maxspeed)",
           "bool Queue_Options(void)", "bool Queue_Exit(void)", "void Queue_AI(void)",
           "static void Queue_AI_Normal(void)", "static void Queue_AI_Multiplayer(void)",
           "static RetcodeType Wait_For_Players", "static void Generate_Timing_Event",
           "static void Generate_Real_Timing_Event", "static void Generate_Process_Time_Event",
           "static int Process_Send_Period", "static int Send_Packets", "static void Send_FrameSync",
           "static RetcodeType Process_Receive_Packet", "static RetcodeType Process_Serial_Packet",
           "static int Can_Advance", "static int Process_Reconnect_Dialog", "static int Handle_Timeout",
           "static void Stop_Game", "static int Build_Send_Packet",
           "int Add_Uncompressed_Events", "int Add_Compressed_Events",
           "static int Breakup_Receive_Packet", "int Extract_Uncompressed_Events",
           "int Extract_Compressed_Events", "static int Execute_DoList",
           "static void Clean_DoList", "static void Queue_Record", "static void Queue_Playback",
           "static void Compute_Game_CRC", "void Add_CRC", "static void Print_CRCs",
           "static void Init_Queue_Mono", "static void Update_Queue_Mono",
           "static void Print_Framesync_Values", "void Dump_Packet_Too_Late_Stuff", "void Check_Mirror"]
HOIST_ONLY_PAIRS = [
    ('TargetClass', 'xTargetClass'),
    ('InfantryClass', 'ObjectClass'),
    ('UnitClass', 'ObjectClass'),
    ('VesselClass', 'ObjectClass'),
    ('BuildingClass', 'ObjectClass'),
    ('AircraftClass', 'ObjectClass'),
    ('AnimClass', 'ObjectClass'),
    ('BulletClass', 'ObjectClass'),
    ('OverlayClass', 'ObjectClass'),
    ('SmudgeClass', 'ObjectClass'),
    ('TemplateClass', 'ObjectClass'),
    ('TerrainClass', 'ObjectClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "queue.h": (root / "queue.h").read_text(),
        "queuestub.h": (root / "queuestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `QUEUE.H:18-20` declares `EventClass`'s three flag members as one
    contiguous `unsigned` run: `Frame:26`, `ID:5`, `IsExecuted:1`. MSVC x86
    packs a contiguous same-type run into ONE unsigned allocation unit, so the
    three flags share a single 32-bit word (Frame in bits 0..25, ID in bits
    26..30, IsExecuted in bit 31) -- exactly one `unsigned` wide, putting
    `Data` at the shipped offset 8. The translator lowers each flag to a full
    `u32`, which inflates `EventClass` (Data at 16) and corrupts the event
    wire format the queue memcpy's; the shared `normalize_cpp2rust.py
    --bitfields` pass lowers the run back to one `pub Bits: u32` word with
    get_/set_ accessors (the cell/target/coord precedent), restoring the
    shipped layout.

    Most accesses live in free functions, so the manifest also declares the
    two receiver attributions normalize cannot see at its stage:

    * `call_returns`: `QueueClass<EventClass,...>::First()` and
      `operator[]` (generated `operator_index`) return `EventClass&`; the
      template and its `EventClass` externs are in this header. Their
      dereferenced-result receivers (`(*(unsafe { ...::First(...) }))`)
      are rewritten as EventClass receivers.
    * `other_roots`: globals/fields whose `.ID` is another type's, exempt
      from the residual scan -- `PlayerPtr` (`extern HouseClass
      *PlayerPtr`, queuestub.h) and the `Player` hop onto
      `NodeNameType.Player` (`SESSION.H:266-271`, whose `ID` is
      `HousesType`). Both statics are patch-defined at normalize stage, so
      their types are declared here instead.

    The manifest is scanned out of the module's own headers (the same files
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized event on the wire.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "queue.h")
    want = ["Frame", "ID", "IsExecuted"]
    event = [e for e in scanned
             if e.get("struct_name") == "EventClass"
             and [f["name"] for f in e["fields"]] == want]
    if (len(event) != 1 or event[0]["status"] != "ok"
            or event[0]["storage"] != "u32"
            or event[0]["total_bits"] != 32):
        raise SystemExit(
            "prepare_queue: expected one ok EventClass 32-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"])
                               for e in event])
    widths = [(f["name"], f["width"], f["offset"]) for f in event[0]["fields"]]
    if widths != [("Frame", 26, 0), ("ID", 5, 26), ("IsExecuted", 1, 31)]:
        raise SystemExit(
            "prepare_queue: EventClass flag widths moved: %s" % (widths,))
    entry = dict(event[0])
    # Call receivers: the QueueClass template's First/operator[] return T&.
    header = (root / "queue.h").read_text()
    if "QueueClass<EventClass" in header and "T & First(void);" in header:
        entry["call_returns"] = {"First": "EventClass",
                                 "operator_index": "EventClass"}
    # Other-type roots: class-pointer externs in the stub headers, plus
    # the NodeNameType.Player hop (SESSION.H:266-271).
    other_roots = {}
    for hdr in ("queuestub.h", "queue.h"):
        text = (root / hdr).read_text()
        for ty, gname in re.findall(
                r"extern\s+(\w+)\s*\*\s*(\w+)\s*;", text):
            if ty.endswith("Class") and ty != "EventClass":
                other_roots[gname] = ty
    session_h = REPO / "CnC_Remastered_Collection/REDALERT/SESSION.H"
    session = session_h.read_text(errors="replace")
    node = session.find("} NodeNameType;")
    window = session[max(0, node - 600):node] if node >= 0 else ""
    if "HousesType ID;" in window and "} Player;" in window:
        other_roots["Player"] = "NodeNameType"
    if other_roots:
        entry["other_roots"] = other_roots
    (root / "bitfields.json").write_text(json.dumps([entry], indent=2) + "\n")

def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "queue.cpp").read_text()
    assert '#include\t"queue.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/QUEUE.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include\t"queue.h"')
    expect = expect.replace(b'"WolapiOb.h"', b'"wolapiob.h"').replace(b'"WolDebug.h"', b'"woldebug.h"')
    # Pin-aware: regen's cnc_long pass rewrites queue.cpp in place, so
    # accept either the verbatim routing or its pinned form.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "queue.cpp").read_bytes()))
    assert any(ws_eq(clean_text(actual), without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    # Pin-aware stub edit: after pinning, `cnc_long max(cnc_long,cnc_long)`
    # duplicates `max(int,int)` (cnc_long == int32_t == int) and cpp2rust
    # rejects the redefinition (exit 134). Rename the long overload in
    # either spelling instead of deleting it, so cpp2rust's per-TU item
    # numbering (Frame_25, OutList_50, ...) is unchanged; queue.cpp's
    # max() calls take cnc_ulong arguments (ulong overload).
    stub = root / "queuestub.h"
    text = stub.read_text()
    new = re.sub(r"static inline ((?:cnc_long|long)) max\(", r"static inline \1 cnc_queue_max_long(", text)
    if new != text:
        stub.write_text(new)
    for tu in ["queue.cpp", "queuestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_queue_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    write_hierarchy(root)
    write_bitfield_manifest(root)
    print("prepare_queue: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
