#!/usr/bin/env python3
"""Normalise the ``drive_td`` extraction for cpp2rust.

``TIBERIANDAWN/DRIVE.CPP`` (92282 bytes, 2298 lines) includes only
``function.h``; ``DRIVE.H`` (8967 bytes) includes ``foot.h``; ``FOOT.H``
(12150 bytes) includes ``target.h``, ``type.h``, ``techno.h`` and
``ftimer.h``. Measured with ``tools/measure_units.py --defines shipped``:
**1275 own live lines**, class set ``['BuildingClass', 'CellClass',
'DriveClass', 'FootClass', 'ObjectClass', 'ObjectTypeClass',
'OverlayClass', 'OverlayTypeClass', 'TechnoClass', 'TechnoTypeClass',
'UnitClass', 'UnitTypeClass']``.

Deterministic extraction: the vendor ``DRIVE.CPP``/``DRIVE.H``/``FOOT.H``
are copied byte-for-byte to ``cpp/extracted/drive_td/`` (byte counts
asserted), then idempotently routed: the umbrella include in the .cpp is
replaced by ``drivestub.h``, the header's ``foot.h`` include is replaced
by ``drivestub.h``, and ``FOOT.H``'s four includes are dropped (the stub
includes ``FOOT.H`` at its cut point, so ``TechnoClass`` is complete
before ``FootClass``). ``drivestub.h``/``drivestub.cpp`` are generated
deterministically from ``cpp/extracted/foot_td/footstub.h``/
``footstub.cpp`` (the type-class region moved ahead of the cut, the
narrowed stub ``DriveClass`` replaced by the shipped ``DRIVE.H``).
Asserts the extraction compiles to 0 errors, every closure name is
reached, and all shipped bodies survive.

Usage: prepare_drive_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "drive_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"

VENDOR_CPP_BYTES = 92282
VENDOR_H_BYTES = 8967
VENDOR_FOOT_H_BYTES = 12150

CLOSURE = ("DriveClass", "FootClass", "TechnoClass", "HouseClass",
           "MapClass", "CellClass", "UnitTypeClass", "Target_Legal",
           "TrackControl", "PathType", "Ground")

BODIES = (
    "DriveClass::DriveClass(void)",
    "void DriveClass::Do_Turn(DirType dir)",
    "void DriveClass::Force_Track(int track, COORDINATE coord)",
    "int DriveClass::Tiberium_Load(void) const",
    "void DriveClass::Approach_Target(void)",
    "void DriveClass::Overrun_Square(CELL cell, bool threaten)",
    "DriveClass::DriveClass(UnitType classid, HousesType house)",
    "void DriveClass::Debug_Dump(MonoClass *mono) const",
    "void DriveClass::Exit_Map(void)",
    "COORDINATE DriveClass::Smooth_Turn(COORDINATE adj, DirType *dir)",
    "void DriveClass::Assign_Destination(TARGET target)",
    "bool DriveClass::While_Moving(void)",
    "void DriveClass::Per_Cell_Process(bool center)",
    "bool DriveClass::Start_Of_Move(void)",
    "void DriveClass::AI(void)",
    "void DriveClass::Fixup_Path(PathType *path)",
    "void DriveClass::Lay_Track(void)",
    "void DriveClass::Mark_Track(COORDINATE headto, MarkType type)",
    "int DriveClass::Offload_Tiberium_Bail(void)",
    "bool DriveClass::Ok_To_Move(DirType ) const",
    "ObjectTypeClass const & DriveClass::Class_Of(void) const",
    "DriveClass::TrackType const DriveClass::Track1[24]",
    "DriveClass::RawTrackType const DriveClass::RawTracks[13]",
    "DriveClass::TurnTrackType const DriveClass::TrackControl[67]",
)

STUB_NEEDLES = (
    "Desired_Facing256",
    "XYP_COORD(x,y)",
    "class OverlayClass",
    "CNC_DriveTd_Set_Scenario",
    "CNC_DriveTd_Record_Get",
    "FootClass::Start_Driver",
    "bool Is_Infantry(void) const",
    "GroundType const Ground[LAND_COUNT]",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def sub1(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old))
    return text.replace(old, new, 1)


def extract(root: Path) -> bool:
    changed = False
    for vendor_name, local_name, want_bytes in (
            ("DRIVE.CPP", "drive.cpp", VENDOR_CPP_BYTES),
            ("DRIVE.H", "drive.h", VENDOR_H_BYTES),
            ("FOOT.H", "foot.h", VENDOR_FOOT_H_BYTES)):
        src = VENDOR / vendor_name
        data = src.read_bytes()
        if len(data) != want_bytes:
            raise SystemExit("prepare_drive_td: %s is %d bytes, expected %d"
                             % (vendor_name, len(data), want_bytes))
        dst = root / local_name
        if not ws_eq(not dst.exists() or dst.read_bytes(), data):
            dst.write_bytes(data)
            changed = True
    return changed


def route(root: Path) -> bool:
    changed = False
    source = root / "drive.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "drivestub.h"\n', text)
    if '#include "drivestub.h"' not in new:
        raise SystemExit("prepare_drive_td: the module no longer includes drivestub.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "drive.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"foot\.h"\s*\n', "", text)
    if '#include "drivestub.h"' not in new:
        new = new.replace("#define DRIVE_H", '#define DRIVE_H\n\n#include "drivestub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    fheader = root / "foot.h"
    text = fheader.read_text()
    new = text
    for inc in ("target.h", "type.h", "techno.h", "ftimer.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % inc, "", new)
    if "Routing: the umbrella includes" not in new:
        new = new.replace("#define FOOT_H",
                          '#define FOOT_H\n\n/* Routing: the umbrella includes (target/type/techno/ftimer) are\n'
                          '** replaced by `drivestub.h`, which includes this header at its cut\n'
                          '** point so `TechnoClass` is complete before `FootClass` is defined. */', 1)
    if new != text:
        fheader.write_text(new)
        changed = True
    return changed


def generate_stubs(root: Path) -> bool:
    stub = (REPO/'cpp/extracted/foot_td/footstub.h').read_text()
    stub = stub.replace('FOOTSTUB_H', 'DRIVESTUB_H')
    stub = stub.replace('CNC_FootTd', 'CNC_DriveTd')
    stub = stub.replace('footstub', 'drivestub')
    stub = stub.replace('foot_td', 'drive_td')

    # --- move type-class region (AbstractTypeClass .. AircraftTypeClass end)
    # before the completions block so UnitTypeClass is complete when the
    # shipped DRIVE.H (included at the foot.h cut) spells `Class->Type`.
    reg_start = stub.index('class AbstractTypeClass {')
    reg_start = stub.rfind('/*', 0, reg_start)
    ac = stub.index('class AircraftTypeClass : public TechnoTypeClass')
    reg_end = stub.index('\n};', ac) + 3
    region = stub[reg_start:reg_end]
    rest = stub[:reg_start] + stub[reg_end:]
    ins = rest.index('/* ---- drive_td completions')
    stub = rest[:ins] + region + '\n\n' + rest[ins:]

    # --- replace narrowed DriveClass with shipped DRIVE.H + Turret/TarCom stubs
    ds = stub.index('/* `TURRET.H:40`')
    turret_start = stub.index('class TurretClass : public DriveClass')
    unit_start = stub.index('/* `UNIT.H:50`', turret_start)
    turret_block = stub[turret_start:unit_start]
    stub = stub[:ds] + '#include "drive.h"\n\n' + turret_block + stub[unit_start:]

    # --- member additions ---
    stub = sub1(stub, '\t\tSpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0), IsSmartDefense(0), IsScatter(0) {};',
        '\t\tSpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0), IsSmartDefense(0), IsScatter(0), IsThreePoint(0) {};', 'special ctor')
    stub = sub1(stub, '\t\tunsigned IsScatter:1;',
        '\t\tunsigned IsScatter:1;\n\t\tunsigned IsThreePoint:1;', 'special field')
    stub = sub1(stub, '\t\tfloat ROFBias;\n\t\tunsigned CurUnits;',
        '\t\tfloat ROFBias;\n\t\tfloat GroundspeedBias;\n\t\tunsigned CurUnits;', 'house groundspeed')
    stub = sub1(stub, '\t\tbool Goodie_Check(FootClass * object, bool check_steel = false);',
        '\t\tbool Goodie_Check(FootClass * object, bool check_steel = false);\n\t\tLandType Land_Type(void) const {return((OverrideLand != LAND_COUNT) ? OverrideLand : Land);};\n\t\tObjectClass * Cell_Object(int x=0, int y=0) const;\n\t\tvoid Shimmer(void);\n\t\tvoid Incoming(COORDINATE threat=0, bool forced = false, bool nokidding = false);', 'cell additions')
    stub = sub1(stub, '\t\tshort const * Overlap_List(void) const;\n\t\tbool Revealed(HouseClass * house);',
        '\t\tshort const * Overlap_List(void) const;\n\t\tvoid Record_The_Kill(TechnoClass * source);\n\t\tbool Limbo(void);\n\t\tbool Revealed(HouseClass * house);', 'object additions')
    stub = sub1(stub, '\t\tbool Is_Owned_By_Player(HouseClass *player = NULL) const;',
        '\t\tbool Is_Owned_By_Player(HouseClass *player = NULL) const;\n\t\tbool Is_Infantry(void) const {return (What_Am_I() == RTTI_INFANTRY);};', 'techno is_infantry')
    stub = sub1(stub, '\t\tUnitClass(void) : Flagged(HOUSE_NONE), TiberiumUnloadRefinery(0) { RTTI = RTTI_UNIT; };',
        '\t\tUnitClass(void) : Class(0), Flagged(HOUSE_NONE), TiberiumUnloadRefinery(0) { RTTI = RTTI_UNIT; };', 'unit ctor')
    stub = sub1(stub, '\t\tbool Flag_Remove(void);\n\t\tHousesType Flagged;',
        '\t\tbool Flag_Remove(void);\n\t\tUnitTypeClass const * Class;\n\t\tHousesType Flagged;', 'unit class field')

    completion = r'''
    /* ---- drive_td completions over the footstub closure ----------------------
    ** `DISPLAY.H:44-52` lepton/pixel constants, `XYP_COORD`
    ** (`FUNCTION.H:738`), `Lepton_To_Cell`/`Lepton_To_Pixel`/
    ** `Pixel_To_Lepton` (`FUNCTION.H:742,769-770`), `FacingType` operators
    ** (`DEFINES.H:2088-2110`), `movmem` (WWLIB), `Is_Target_Unit`/
    ** `Is_Target_Infantry` (`TARGET.H:71,75`), `GroundType`/`Ground`
    ** (`DEFINES.H:2460`, `EXTERNS.H:348`), `Scenario` (`EXTERNS.H:201`) and
    ** the `OverlayClass` face (`OVERLAY.H:46`), recorder-backed below. */
    #define ICON_PIXEL_W 24
    #define ICON_PIXEL_H 24
    #define ICON_LEPTON_W 256
    #define ICON_LEPTON_H 256
    #define CELL_PIXEL_W ICON_PIXEL_W
    #define CELL_PIXEL_H ICON_PIXEL_H
    #define CELL_LEPTON_W ICON_LEPTON_W
    #define CELL_LEPTON_H ICON_LEPTON_H
    #define PIXEL_LEPTON_W (ICON_LEPTON_W/ICON_PIXEL_W)
    #define PIXEL_LEPTON_H (ICON_LEPTON_H/ICON_PIXEL_H)
    #define XYP_COORD(x,y) (unsigned long)(((x)*ICON_LEPTON_W)/CELL_PIXEL_W + ((((y)*ICON_LEPTON_H)/CELL_PIXEL_H)<<16))
    inline int Lepton_To_Cell(int lepton) {return ((unsigned)(lepton + 0x0080))>>8;}
    inline int Lepton_To_Pixel(int lepton) {return ((lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W;}
    inline int Pixel_To_Lepton(int pixel) {return ((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2) - ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_LEPTON_W;}
    inline FacingType operator + (FacingType f1, FacingType f2)
    {
    	return (FacingType)(((int)f1 + (int)f2) & 0x07);
    }
    inline FacingType operator + (FacingType f1, int f2)
    {
    	return (FacingType)(((int)f1 + (int)f2) & 0x07);
    }
    inline FacingType operator - (FacingType f1, FacingType f2)
    {
    	return (FacingType)(((int)f1 - (int)f2) & 0x07);
    }
    inline FacingType operator - (FacingType f1, int f2)
    {
    	return (FacingType)(((int)f1 - (int)f2) & 0x07);
    }
    inline FacingType operator += (FacingType & f1, FacingType f2)
    {
    	f1 = (FacingType)(((int)f1 + (int)f2) & 0x07);
    	return(f1);
    }
    inline void movmem(void *dst, void const *src, unsigned int n) { memmove(dst, src, n); }
    inline bool Is_Target_Infantry(TARGET a) {return (Target_Kind(a) == KIND_INFANTRY);}
    inline bool Is_Target_Unit(TARGET a) {return (Target_Kind(a) == KIND_UNIT);}

    typedef struct {
    	int Color;
    	unsigned char Cost[SPEED_COUNT];
    	bool Build;
    } GroundType;
    extern GroundType const Ground[LAND_COUNT];
    extern unsigned Scenario;

    class OverlayClass : public ObjectClass {
    	public:
    		OverlayClass(OverlayType type, CELL pos=-1, HousesType house = HOUSE_NONE);
    		~OverlayClass(void) {};
    		operator OverlayType(void) const {return ((OverlayTypeClass const &)Class_Of()).Type;};
    };

    '''
    idx = stub.rfind('#endif')
    stub = stub[:idx] + completion + stub[idx:]
    note = ('// The closure `drive.cpp` (Tiberian Dawn) needs from the object model:\n'
     '// `cpp/extracted/foot_td/footstub.h` with its narrowed stub `DriveClass`\n'
     '// replaced by the shipped `DRIVE.H` (included below at the foot.h cut), the\n'
     '// narrowed derived classes re-added under it, the type-class region moved\n'
     '// ahead of the cut, and the `drive_td` completions the shipped `DRIVE.CPP`\n'
     '// reaches. Recorder-backed reaches live in `drivestub.cpp`.\n')
    stub = note + stub
    (root/'drivestub.h').write_text(stub)

    # drivestub.cpp from footstub.cpp
    scpp = (REPO/'cpp/extracted/foot_td/footstub.cpp').read_text()
    scpp = scpp.replace('#include "footstub.h"', '#include "drivestub.h"')
    scpp = scpp.replace('#include "foot.h"\n', '')
    scpp = scpp.replace('CNC_FootTd', 'CNC_DriveTd')
    # record fields
    scpp = sub1(scpp, '\tint AsCell_Last;\n};',
        '\tint AsCell_Last;\n\tint CellObject_Calls;\n\tint Shimmer_Calls;\n\tint Incoming_Calls;\n\tunsigned Incoming_LastThreat;\n\tint Incoming_LastForced;\n\tint RecordKill_Calls;\n\tint RecordKill_LastObjNonNull;\n\tint ObjLimbo_Calls;\n\tint OverlayCreate_Calls;\n\tint OverlayCreate_LastType;\n\tint OverlayCreate_LastCell;\n\tint FootApproach_Calls;\n};', 'drive record fields')
    scpp = scpp.replace('0,0, 0,0, 0,0, 0,0, 0,0 };', '0,0, 0,0, 0,0, 0,0, 0,0, 0,0,0,0,0, 0,0, 0, 0,0,0, 0 };')
    assert scpp.count('0,0, 0,0, 0,0, 0,0, 0,0, 0,0,0,0,0, 0,0, 0, 0,0,0, 0 };') == 2
    append = r'''
    /* ---- drive_td recorders ------------------------------------------------- */
    unsigned Scenario = 0;
    GroundType const Ground[LAND_COUNT] = {};

    ObjectClass * CellClass::Cell_Object(int x, int y) const
    {
    	(void)x; (void)y;
    	Record.CellObject_Calls++;
    	return OccupierPtr;
    }
    void CellClass::Shimmer(void)
    {
    	Record.Shimmer_Calls++;
    }
    void CellClass::Incoming(COORDINATE threat, bool forced, bool nokidding)
    {
    	(void)nokidding;
    	Record.Incoming_Calls++;
    	Record.Incoming_LastThreat = (unsigned)threat;
    	Record.Incoming_LastForced = forced ? 1 : 0;
    }
    void ObjectClass::Record_The_Kill(TechnoClass * source)
    {
    	Record.RecordKill_Calls++;
    	Record.RecordKill_LastObjNonNull = source != 0;
    }
    bool ObjectClass::Limbo(void)
    {
    	Record.ObjLimbo_Calls++;
    	IsInLimbo = 1;
    	return true;
    }
    OverlayClass::OverlayClass(OverlayType type, CELL pos, HousesType house)
    {
    	(void)house;
    	Record.OverlayCreate_Calls++;
    	Record.OverlayCreate_LastType = (int)type;
    	Record.OverlayCreate_LastCell = (int)pos;
    	RTTI = RTTI_OVERLAY;
    }
    extern "C" void CNC_DriveTd_Set_Scenario(unsigned v) { Scenario = v; }
    /* FootClass foreign reaches: shipped FOOT.CPP bodies for the simple
    ** drivers (mirrored in lib.rs), recorders for the rest. */
    FootClass::FootClass(void) : Speed(0)
    {
    	IsDriving = false;
    	IsInitiated = false;
    	IsPlanningToLook = false;
    	IsDeploying = false;
    	IsNewNavCom = false;
    	IsFiring = false;
    	IsRotating = false;
    	IsUnloading = false;
    	NavCom = TARGET_NONE;
    	SuspendedNavCom = TARGET_NONE;
    	Path[0] = FACING_NONE;
    	HeadToCoord = NULL;
    	Member = 0;
    	Team = 0;
    	PathDelay = 0;
    	TryTryAgain = PATH_RETRY;
    	if (House) {
    		House->CurUnits++;
    	}
    	Group = -1;
    }
    FootClass::~FootClass(void)
    {
    	if (GameActive && House) {
    		House->CurUnits--;
    	}
    }
    FootClass::FootClass(HousesType house) : TechnoClass(house), Speed(0)
    {
    	Member = 0;
    	Team = 0;
    	Path[0] = FACING_NONE;
    	NavCom = TARGET_NONE;
    	SuspendedNavCom = TARGET_NONE;
    	IsUnloading = false;
    	IsDriving = false;
    	IsInitiated = false;
    	IsRotating = false;
    	IsFiring = false;
    	IsDeploying = false;
    	IsNewNavCom = false;
    	IsPlanningToLook = false;
    	HeadToCoord = 0L;
    	PathDelay = 0;
    	Group = -1;
    	TryTryAgain = PATH_RETRY;
    	House->CurUnits++;
    }
    void FootClass::Set_Speed(int speed)
    {
    	speed &= 0xFF;
    	((unsigned char &)Speed) = speed;
    }
    bool FootClass::Stop_Driver(void)
    {
    	if (HeadToCoord) {
    		HeadToCoord = NULL;
    		Set_Speed(0);
    		IsDriving = false;
    		return(true);
    	}
    	return(false);
    }
    bool FootClass::Start_Driver(COORDINATE &headto)
    {
    	Stop_Driver();
    	if (headto) {
    		HeadToCoord = headto;
    		IsDriving = true;
    		if (Map[Coord_Cell(headto)].Goodie_Check(this)) {
    			return(true);
    		}
    		HeadToCoord = NULL;
    		IsDriving = false;
    	}
    	return(false);
    }
    void FootClass::Assign_Destination(TARGET target)
    {
    	NavCom = target;
    }
    bool FootClass::Mark(MarkType mark)
    {
    	if (TechnoClass::Mark(mark)) {
    		return(true);
    	}
    	return(false);
    }
    void FootClass::Approach_Target(void)
    {
    	Record.FootApproach_Calls++;
    }
    void FootClass::Per_Cell_Process(bool center)
    {
    	TriggerClass * trigger = Map[Coord_Cell(Coord)].Get_Trigger();
    	if (Cloak != CLOAKED && trigger && trigger->House == Owner()) {
    		trigger->Spring(EVENT_PLAYER_ENTERED, Coord_Cell(Coord));
    	}
    	Map[Coord_Cell(Coord)].Goodie_Check(this, true);
    	TechnoClass::Per_Cell_Process(center);
    }
    void TechnoClass::Do_Uncloak(void) {}
void TechnoClass::AI(void) {}
bool FootClass::Basic_Path(void) { return(false); }
int FootClass::Optimize_Moves(PathType *path, MoveType threshhold) { (void)path; (void)threshhold; return(0); }
int FootClass::Mission_Move(void) { return(0); }
int FootClass::Mission_Capture(void) { return(0); }
int FootClass::Mission_Attack(void) { return(0); }
int FootClass::Mission_Guard(void) { return(0); }
int FootClass::Mission_Hunt(void) { return(0); }
int FootClass::Mission_Timed_Hunt(void) { return(0); }
int FootClass::Mission_Enter(void) { return(0); }
int FootClass::Mission_Guard_Area(void) { return(0); }
MoveType FootClass::Can_Enter_Cell(CELL, FacingType) const { return(MOVE_OK); }
void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { SuspendedNavCom = NavCom; TechnoClass::Override_Mission(mission, tarcom, navcom); Assign_Destination(navcom); }
bool FootClass::Restore_Mission(void) { return(false); }
RadioMessageType FootClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param) { (void)from; (void)message; (void)param; return(RADIO_STATIC); }
bool FootClass::Can_Demolish(void) const { return(false); }
COORDINATE FootClass::Sort_Y(void) const { if (IsUnloading) { return(Coord_Add(Coord, 0x01000000L)); } return(Coord_Add(Coord, 0x00300000L)); }
COORDINATE FootClass::Likely_Coord(void) const { if (Head_To_Coord()) { return(Head_To_Coord()); } return(Target_Coord()); }
bool FootClass::Unlimbo(COORDINATE coord, DirType dir) { if (TechnoClass::Unlimbo(coord, dir)) { Path[0] = FACING_NONE; return(true); } return(false); }
bool FootClass::Limbo(void) { if (!IsInLimbo && Team) { Team->Remove(this); } return(TechnoClass::Limbo()); }
void FootClass::Active_Click_With(ActionType action, ObjectClass * object) { (void)action; (void)object; }
void FootClass::Active_Click_With(ActionType action, CELL cell) { (void)action; (void)cell; }
void FootClass::Stun(void) { Assign_Destination(TARGET_NONE); Path[0] = FACING_NONE; Stop_Driver(); }
ResultType FootClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source) { (void)damage; (void)distance; (void)warhead; (void)source; return(RESULT_NONE); }
void FootClass::Death_Announcement(TechnoClass const * source) const { (void)source; }
void FootClass::Sell_Back(int control) { (void)control; }
TARGET FootClass::Greatest_Threat(ThreatType method) const { (void)method; return(TARGET_NONE); }
void FootClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
void FootClass::Detach_All(bool all) { (void)all; }
void FootClass::Assign_Mission(MissionType order) { Path[0] = FACING_NONE; TechnoClass::Assign_Mission(order); }
int FootClass::Offload_Tiberium_Bail(void) { return(0); }
void DriveClass::Code_Pointers(void) {}
void DriveClass::Decode_Pointers(void) {}
void FootClass::Debug_Dump(MonoClass *mono) const { (void)mono; }

    '''
    scpp += append
    (root/'drivestub.cpp').write_text(scpp)

    return True


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_drive_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "drive.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_drive_td: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "drive.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_drive_td: shipped body missing: `%s`" % needle)
    if source.count("Class(&UnitTypeClass::As_Reference(classid))") != 1:
        raise SystemExit("prepare_drive_td: the Class_Of reference init is missing")
    header = strip_comments((root / "drive.h").read_text())
    for needle in ("class DriveClass : public FootClass",
                   "UnitTypeClass const * const Class;",
                   "static TurnTrackType const TrackControl[67];"):
        if needle not in header:
            raise SystemExit("prepare_drive_td: the header lost `%s`" % needle)
    fheader = strip_comments((root / "foot.h").read_text())
    if "class FootClass :	public TechnoClass" not in fheader:
        raise SystemExit("prepare_drive_td: foot.h lost the FootClass declaration")
    stub_h = (root / "drivestub.h").read_text()
    stub_cpp = (root / "drivestub.cpp").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub_h and needle not in stub_cpp:
            raise SystemExit("prepare_drive_td: the stub lost `%s`" % needle)
    if 'function.h' in strip_comments((root / "drive.cpp").read_text()):
        raise SystemExit("prepare_drive_td: the umbrella is still included")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    changed = extract(root)
    changed = route(root) or changed
    generate_stubs(root)
    assert_shipped(root)
    compile_one(root, "drive.cpp")
    compile_one(root, "drivestub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, DriveClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "DriveClass",
        leaf_fields=[('IsHarvesting', 1), ('IsReturning', 1), ('IsTurretLockedDown', 1), ('IsOnShortTrack', 1)])
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_drive_td: `%s` is not reached by the module" % name)
    print("prepare_drive_td: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
