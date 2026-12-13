#!/usr/bin/env python3
"""Normalise the ``drive`` extraction for cpp2rust.

``REDALERT/DRIVE.CPP`` (93439 bytes, 2338 lines) includes only
``function.h``; ``DRIVE.H`` (8587 bytes) includes ``foot.h``;
``FOOT.H`` (15227 bytes) includes ``target.h``/``ftimer.h``;
``TECHNO.H`` (16859 bytes) is the base of the chain. Measured with
``tools/measure_units.py --defines shipped``: **1277 own live lines**.

Deterministic extraction: the vendor ``DRIVE.CPP``/``DRIVE.H`` are
copied byte-for-byte to ``cpp/extracted/drive/`` (byte counts
asserted); ``foot.h``/``techno.h`` are copied from the already-routed
RA foot extraction. Routing (idempotent): the umbrella include in
the .cpp is replaced by ``drivestub.h``, the header's ``foot.h``
include is dropped (the stub includes ``foot.h``/``techno.h`` at its
cut, so ``TechnoClass`` is complete before ``FootClass``), and the
shipped ``ID`` member spelling is routed to the stub's ``Id`` field.
``drivestub.h``/``drivestub.cpp`` are generated deterministically
from ``cpp/extracted/foot/footstub.h``/``footstub.cpp``: the narrowed
stub ``DriveClass`` is replaced by the shipped ``DRIVE.H`` included
at the same cut, RA completions are added (MissionControlEntry
``IsParalyzed``, UnitClass ``IsDumping``, `Direction8` over the
shipped `Desired_Facing8` from `FACE.CPP`, `Dir_Facing` returning
`FacingType`), and the TD drive completions block is carried over.
Asserts the extraction compiles to 0 errors, every closure name is
reached, and all shipped bodies survive.

Usage: prepare_drive.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "drive"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"
FOOT_EXTRACTED = REPO / "cpp" / "extracted" / "foot"

VENDOR_CPP_BYTES = 93439
VENDOR_H_BYTES = 8579
# Pinned: foot/techno.h come from the already-pinned foot extraction
# (cnc_long typedef injection adds 106 bytes each; pre-pin 15354/15950).
FOOT_H_BYTES = 15452
TECHNO_H_BYTES = 16048

CLOSURE = ("DriveClass", "FootClass", "TechnoClass", "HouseClass",
           "MapClass", "CellClass", "UnitTypeClass", "Target_Legal",
           "TrackControl", "PathType", "Ground")

BODIES = (
    "void DriveClass::Response_Select(void)",
    "void DriveClass::Response_Move(void)",
    "void DriveClass::Response_Attack(void)",
    "void DriveClass::Scatter(COORDINATE threat, bool forced, bool nokidding)",
    "bool DriveClass::Limbo(void)",
    "bool DriveClass::Stop_Driver(void)",
    "void DriveClass::Do_Turn(DirType dir)",
    "bool DriveClass::Teleport_To(CELL cell)",
    "void DriveClass::Force_Track(int track, COORDINATE coord)",
    "DriveClass::DriveClass(RTTIType rtti, int id, HousesType house)",
    "void DriveClass::Debug_Dump(MonoClass * mono) const",
    "COORDINATE DriveClass::Smooth_Turn(COORDINATE adj, DirType & dir)",
    "void DriveClass::Assign_Destination(TARGET target)",
    "bool DriveClass::While_Moving(void)",
    "void DriveClass::Per_Cell_Process(PCPType why)",
    "bool DriveClass::Start_Of_Move(void)",
    "void DriveClass::AI(void)",
    "void DriveClass::Fixup_Path(PathType * path)",
    "void DriveClass::Lay_Track(void)",
    "void DriveClass::Mark_Track(COORDINATE headto, MarkType type)",
    "bool DriveClass::Ok_To_Move(DirType ) const",
)

STUB_NEEDLES = (
    "Desired_Facing256",
    "Direction8",
    "Desired_Facing8",
    "CNC_Drive_Set_Scenario",
    "CNC_Drive_Record_Get",
    "IsParalyzed",
    "IsDumping",
    "#include \"drive.h\"",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def sub1(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old))
    return text.replace(old, new, 1)


def extract(root: Path) -> bool:
    changed = False
    for src_dir, vendor_name, local_name, want_bytes in (
            (VENDOR, "DRIVE.CPP", "drive.cpp", VENDOR_CPP_BYTES),
            (VENDOR, "DRIVE.H", "drive.h", VENDOR_H_BYTES),
            (FOOT_EXTRACTED, "foot.h", "foot.h", FOOT_H_BYTES),
            (FOOT_EXTRACTED, "techno.h", "techno.h", TECHNO_H_BYTES)):
        src = src_dir / vendor_name
        # Pinned: byte counts and the written copy are the cnc_long-pinned
        # form (idempotent for the already-pinned foot extraction).
        from cnc_long import pin_long, ws_eq
        data = pin_long(src.read_bytes().decode(
            "utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
        if len(data) != want_bytes:
            raise SystemExit("prepare_drive: %s is %d bytes, expected %d"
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
        raise SystemExit("prepare_drive: the module no longer includes drivestub.h")
    # Shipped RA spelling `ID` for the AbstractClass id field; the stub
    # closure names it `Id` (as in the RA foot unit).
    n_id = new.count("-(ID+1)")
    if n_id != 3:
        raise SystemExit("prepare_drive: expected 3 `-(ID+1)` sites, found %d" % n_id)
    new = new.replace("-(ID+1)", "-(Id+1)")
    if new != text:
        source.write_text(new)
        changed = True

    theader = root / "techno.h"
    text = theader.read_text()
    new = text.replace('#include "footstub.h"', '#include "drivestub.h"')
    if new != text:
        theader.write_text(new)
        changed = True

    header = root / "drive.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"foot\.h"\s*\n', "", text)
    if '#include "drivestub.h"' not in new:
        new = new.replace("#define DRIVE_H", '#define DRIVE_H\n\n#include "drivestub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def generate_stubs(root: Path) -> bool:
    stub = (REPO / 'cpp/extracted/foot/footstub.h').read_text()
    stub = stub.replace('FOOTSTUB_H', 'DRIVESTUB_H')
    stub = stub.replace('CNC_Foot', 'CNC_Drive')
    stub = stub.replace('footstub', 'drivestub')
    stub = stub.replace('foot (RA)', 'drive (RA)')
    stub = stub.replace('cpp/extracted/foot/', 'cpp/extracted/drive/')

    # --- replace narrowed DriveClass with shipped DRIVE.H at the cut ---
    ds = stub.index('class DriveClass : public FootClass {')
    de = stub.index('\n};', ds) + 3
    stub = stub[:ds] + '#include "drive.h"\n' + stub[de:]

    # --- Dir_Facing returns FacingType (shipped FUNCTION.H form) ---
    stub = sub1(stub, 'int Dir_Facing(DirType dir);',
                'FacingType Dir_Facing(DirType dir);', 'dir_facing dir')
    stub = sub1(stub, 'int Dir_Facing(int facing);',
                'FacingType Dir_Facing(int facing);', 'dir_facing int')

    stub = sub1(stub, 'int Desired_Facing8(int x1, int y1, int x2, int y2);',
                'DirType Desired_Facing8(int x1, int y1, int x2, int y2);', 'desired_facing8 decl')
    stub = sub1(stub, 'class TurretClass : public DriveClass {\n\tpublic:\n\t\tTCountDownTimerClass Reload;',
                'class TurretClass : public DriveClass {\n\tpublic:\n\t\tTurretClass(void) : DriveClass(RTTI_NONE, 0, HOUSE_NONE) {};\n\t\tTCountDownTimerClass Reload;', 'turret ctor')
    # ObjectClass stub ctors omit Height/Riser (shipped OBJECT.CPP:129-144
    # also leaves Height uninitialised); stack DriveClass objects in the
    # harness then read garbage Height and DriveClass::AI early-returns
    # at DRIVE.CPP:1294 (`Height > 0`), dropping the Target_Legal call
    # at DRIVE.CPP:1362 nondeterministically. Rust construct writes
    # Height/Riser = 0, so pin the C++ stub to the same deterministic 0.
    stub = sub1(stub, 'ObjectClass(void) : Next(0), Trigger(0), Strength(0), StoredType(0) {};',
                'ObjectClass(void) : Next(0), Trigger(0), Strength(0), StoredType(0), Height(0), Riser(0) {};', 'object height void')
    stub = sub1(stub, 'ObjectClass(RTTIType rtti, int id) : AbstractClass(rtti, id), Next(0), Trigger(0), Strength(0), StoredType(0) {};',
                'ObjectClass(RTTIType rtti, int id) : AbstractClass(rtti, id), Next(0), Trigger(0), Strength(0), StoredType(0), Height(0), Riser(0) {};', 'object height rtti')
    stub = sub1(stub, 'ObjectClass(NoInitClass const & x) : AbstractClass(x), Next(0), Trigger(0), Strength(0), StoredType(0) {};',
                'ObjectClass(NoInitClass const & x) : AbstractClass(x), Next(0), Trigger(0), Strength(0), StoredType(0), Height(0), Riser(0) {};', 'object height noinit')

    # --- RA completions over the footstub closure ---
    # UnitClass IsDumping field (shipped UNIT.H member reached by DRIVE.CPP)
    stub = sub1(stub, '\t\tHousesType Flagged;',
                '\t\tHousesType Flagged;\n\t\tunsigned IsDumping:1;', 'unit isdumping')

    stub = sub1(stub, '\t\tvoid Debug_Dump(MonoClass * mono) const;\n\t\tvoid Assign_Mission(MissionType mission, TARGET target);',
                '\t\tvoid Debug_Dump(MonoClass * mono) const;\n\t\tvoid Assign_Mission(MissionType mission, TARGET target);\n\t\tvoid Scan_Limit(void);', 'team scan_limit')
    stub = sub1(stub, 'typedef enum LandType : unsigned char {\n\tLAND_CLEAR,',
                'typedef enum LandType : char {\n\tLAND_NONE=-1,\n\tLAND_CLEAR,', 'land none')

    stub = sub1(stub, '\t\tvoid Assign_Mission(MissionType mission);',
                '\t\tvoid Assign_Mission(MissionType mission);\n\t\tvoid Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom);', 'mission override decl')

    stub = sub1(stub, '\t\tSpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0) {};',
                '\t\tSpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0), IsThreePoint(0) {};', 'special ctor')
    stub = sub1(stub, '\t\tunsigned IsEarlyWin:1;',
                '\t\tunsigned IsEarlyWin:1;\n\t\tunsigned IsThreePoint:1;', 'special three_point')

    stub = sub1(stub, 'bool IsScatter; int Rate;', 'bool IsScatter; bool IsParalyzed; int Rate;', 'mission isparalyzed')
    stub = sub1(stub, '\t\tunsigned IsScatter:1;\n\t\tint CloseEnoughDistance;',
                '\t\tunsigned IsScatter:1;\n\t\tunsigned IsChronoKill:1;\n\t\tint CloseEnoughDistance;', 'rules ischronokill')
    stub = sub1(stub, '\t\tbool Goodie_Check(FootClass * object, bool check_steel = false);',
                '\t\tbool Goodie_Check(FootClass * object, bool check_steel = false);\n\t\tvoid Shimmer(void);\n\t\tvoid Incoming(COORDINATE threat=0, bool forced = false, bool nokidding = false);\n\t\tObjectClass * Cell_Object(int x=0, int y=0) const;', 'cell additions')
    stub = sub1(stub, '\t\tvoid Refund_Money(unsigned money);',
                '\t\tvoid Refund_Money(unsigned money);\n\t\tbool Flag_Attach(CELL cell, bool set_home = false);\n\t\tbool Flag_Attach(UnitClass * object, bool set_home = false);', 'house flag_attach')

    completion = r'''
/* ---- drive completions over the footstub closure -------------------------
** `Desired_Facing8` (`FACE.CPP`, statement for statement) and
** `Direction8` (`INLINE.H:759`), `FacingType` operators
** (`DEFINES.H` spellings, as in the TD drive completions). */
inline DirType Desired_Facing8(int x1, int y1, int x2, int y2)
{
	int index = 0;
	int xdiff = x2 - x1;
	if (xdiff < 0) {
		index |= 0x00C0;
		xdiff = -xdiff;
	}
	int ydiff = y1 - y2;
	if (ydiff < 0) {
		index ^= 0x0040;
		ydiff = -ydiff;
	}
	unsigned bigger;
	unsigned smaller;
	if (xdiff < ydiff) {
		smaller = xdiff;
		bigger = ydiff;
	} else {
		smaller = ydiff;
		bigger = xdiff;
	}
	if (((bigger + 1) / 2) <= smaller) {
		index += 0x0020;
		return (DirType(index));
	}
	int frac = (int)((smaller * 32) / bigger);
	if (xdiff > ydiff) {
		index += 0x0020 - (frac >> 1);
	} else {
		index += 0x0040 + (frac >> 1);
	}
	return (DirType(index & 0x00FF));
}
inline DirType Direction8(COORDINATE coord1, COORDINATE coord2)
{
	return (Desired_Facing8((int)(coord1 & 0xFFFF), (int)((coord1 >> 16) & 0xFFFF), (int)(coord2 & 0xFFFF), (int)((coord2 >> 16) & 0xFFFF)));
}

/* `DISPLAY.H:42-53` icon/pixel/lepton constants. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define PIXEL_LEPTON_W (ICON_LEPTON_W/ICON_PIXEL_W)
#define PIXEL_LEPTON_H (ICON_LEPTON_H/ICON_PIXEL_H)

/* `DEFINES.H:3049-3081` FacingType operators, statement for statement. */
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
inline FacingType operator += (FacingType & f1, int f2)
{
	f1 = (FacingType)(((int)f1 + (int)f2) & 0x07);
	return(f1);
}
inline int operator * (FacingType f1, FacingType f2)
{
	return((int)f1 * (int)f2);
}

/* `TARGET.H:56-60` target-kind predicates over the stub Target_Kind. */
inline bool Is_Target_Vessel(TARGET a) {return (Target_Kind(a) == RTTI_VESSEL);}

/* DirType form of Adjacent_Cell (TD drive completions spelling). */
inline CELL Adjacent_Cell(CELL cell, DirType dir) { return (CELL)(cell + AdjacentCell[Dir_Facing(dir)]); }

/* Three-argument Sound_Effect form (AUDIBLE.H), recorder in drivestub.cpp. */
void Sound_Effect(int voc, int volume, int balance);
extern "C" void CNC_Drive_Set_Scenario(unsigned value);
extern "C" unsigned CNC_Drive_Get_Scenario(void);


#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H
#define CELL_LEPTON_W ICON_LEPTON_W
#define CELL_LEPTON_H ICON_LEPTON_H
#define XYP_COORD(x,y) (unsigned long)(((x)*ICON_LEPTON_W)/CELL_PIXEL_W + ((((y)*ICON_LEPTON_H)/CELL_PIXEL_H)<<16))

typedef struct {
	int Color;
	unsigned char Cost[SPEED_COUNT];
	bool Build;
} GroundType;
extern GroundType const Ground[LAND_COUNT];
extern unsigned Scenario;


/* `FOOT.CPP` bodies the drive unit reaches through inheritance, carried
** as stub inlines (the RA foot unit's own TU is not in this closure):
** Set_Speed/Stop_Driver/Start_Driver/Can_Enter_Cell statement for
** statement; Mark delegates to the TechnoClass recorder face. */
inline void FootClass::Set_Speed(int speed)
{
	assert(IsActive);
	Speed = speed & 0xFF;
}
inline bool FootClass::Stop_Driver(void)
{
	assert(IsActive);
	if (HeadToCoord) {
		HeadToCoord = NULL;
		Set_Speed(0);
		IsDriving = false;
		IsMovingOntoBridge = false;
		return(true);
	}
	return(false);
}
inline bool FootClass::Start_Driver(COORDINATE &headto)
{
	assert(IsActive);
	Stop_Driver();
	if (headto) {
		HeadToCoord = headto;
		IsDriving = true;
		CellClass * cellptr = &Map[headto];
		TemplateType ttype = cellptr->TType;
		IsMovingOntoBridge = (ttype >= TEMPLATE_BRIDGE1 && ttype <= TEMPLATE_BRIDGE2D) || (ttype >= TEMPLATE_BRIDGE_1A && ttype <= TEMPLATE_BRIDGE_3F);
		if (Map[headto].Goodie_Check(this)) {
			return(true);
		}
		if (!IsActive) return(false);
		HeadToCoord = NULL;
		IsDriving = false;
	}
	return(false);
}
inline MoveType FootClass::Can_Enter_Cell(CELL, FacingType) const
{
	assert(IsActive);
	return MOVE_OK;
}
inline bool FootClass::Mark(MarkType mark)
{
	return ((TechnoClass *)this)->Mark(mark);
}
inline void MissionClass::Override_Mission(MissionType mission, TARGET, TARGET)
{
	assert(IsActive);
	if (MissionQueue != MISSION_NONE) {
		SuspendedMission = MissionQueue;
	} else {
		SuspendedMission = Mission;
	}
	Assign_Mission(mission);
}


inline bool FootClass::Basic_Path(void)
{
	assert(IsActive);
	return(false);
}
inline bool FootClass::Is_On_Priority_Mission(void) const
{
	return Mission == MISSION_ENTER;
}


'''
    ins = stub.rindex('#endif')
    stub = stub[:ins] + completion + '\n' + stub[ins:]
    (root / 'drivestub.h').write_text(stub)

    scpp = (REPO / 'cpp/extracted/foot/footstub.cpp').read_text()
    scpp = scpp.replace('#include "footstub.h"', '#include "drivestub.h"')
    scpp = scpp.replace('CNC_Foot', 'CNC_Drive')
    scpp = scpp.replace('footstub', 'drivestub')
    scpp = '// Recorder/config TU for the drive (RA) closure (based on footstub.cpp).\n' + scpp
    # Dir_Facing recorder defs must match the FacingType return form.
    scpp = scpp.replace('int Dir_Facing(DirType dir)', 'FacingType Dir_Facing(DirType dir)')
    scpp = scpp.replace('int Dir_Facing(int facing)', 'FacingType Dir_Facing(int facing)')
    scpp = scpp.replace('FacingType Dir_Facing(DirType dir) { return((int)dir); }',
                        'FacingType Dir_Facing(DirType dir) { return((FacingType)(((int)dir >> 5) & 7)); }')
    scpp = scpp.replace('FacingType Dir_Facing(int facing) { return(facing); }',
                        'FacingType Dir_Facing(int facing) { return((FacingType)(facing & 7)); }')
    scpp = scpp.replace('int Desired_Facing8(int x1, int y1, int x2, int y2) { (void)x1; (void)y1; (void)x2; (void)y2; return(0); }\n', '')
    scpp += '''
void Sound_Effect(int voc, int volume, int balance) { (void)voc; (void)volume; (void)balance; }
void TeamClass::Scan_Limit(void) {}
bool HouseClass::Flag_Attach(CELL cell, bool set_home) { (void)cell; (void)set_home; return(false); }
bool HouseClass::Flag_Attach(UnitClass * object, bool set_home) { (void)object; (void)set_home; return(false); }
void CellClass::Shimmer(void) {}
void CellClass::Incoming(COORDINATE threat, bool forced, bool nokidding) { (void)threat; (void)forced; (void)nokidding; }
ObjectClass * CellClass::Cell_Object(int x, int y) const { (void)x; (void)y; return 0; }
int FootClass::Optimize_Moves(PathType * path, MoveType threshhold) { (void)path; (void)threshhold; return(0); }
bool TechnoClass::Is_In_Same_Zone(CELL cell) const { (void)cell; return(false); }
extern "C" void CNC_Drive_Set_Scenario(unsigned value) { Scenario = value; }
extern "C" unsigned CNC_Drive_Get_Scenario(void) { return(Scenario); }
GroundType const Ground[LAND_COUNT] = {};
unsigned Scenario = 0;
'''
    # FootClass virtuals the drive TU inherits but does not define:
    # recorder defaults (both harness sides share this stub TU).
    _foot_h = (FOOT_EXTRACTED / "foot.h").read_text()
    _fs = _foot_h.index("class FootClass")
    _fe = _foot_h.index("\n};", _fs)
    _fspan = _foot_h[_fs:_fe]
    _want = ("AI", "Active_Click_With", "Approach_Target", "Assign_Destination",
             "Can_Demolish", "Death_Announcement", "Debug_Dump", "Detach",
             "Detach_All", "Greatest_Threat", "Likely_Coord", "Mission_Attack",
             "Mission_Capture", "Mission_Enter", "Mission_Guard",
             "Mission_Guard_Area", "Mission_Hunt", "Mission_Move",
             "Mission_Retreat", "Offload_Tiberium_Bail", "Override_Mission", "Per_Cell_Process",
             "Receive_Message", "Restore_Mission", "Sell_Back", "Sort_Y",
             "Stun", "Take_Damage", "Unlimbo")
    _defs = []
    for _m in re.finditer(r"virtual\s+(.+?)\s+(\w+)\s*\(([^;{}]*)\)\s*(const)?\s*;", _fspan, re.S):
        _ret, _name, _args, _konst = " ".join(_m.group(1).split()), _m.group(2), re.sub(r"\s*=[^,)]+", "", " ".join(_m.group(3).split())), _m.group(4) or ""
        if _name not in _want:
            continue
        if _name == "Override_Mission":
            _defs.append("void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { MissionClass::Override_Mission(mission, tarcom, navcom); }")
        elif _name == "Assign_Destination":
            _defs.append("void FootClass::Assign_Destination(TARGET target) { NavCom = target; }")
        elif _ret == "void":
            _defs.append("%s FootClass::%s(%s) %s {}" % (_ret, _name, _args, _konst))
        else:
            _defs.append("%s FootClass::%s(%s) %s { return (%s)0; }" % (_ret, _name, _args, _konst, _ret))
    scpp += "\n// --- FootClass inherited recorder defs ---\n" + "\n".join(_defs) + "\n"
    scpp += """FootClass::FootClass(RTTIType rtti, int id, HousesType house) :
	TechnoClass(rtti, id, house),
	IsScanLimited(false), IsInitiated(false), IsNewNavCom(false),
	IsPlanningToLook(false), IsDeploying(false), IsFiring(false),
	IsRotating(false), IsDriving(false), IsUnloading(false),
	IsFormationMove(false), IsNavQueueLoop(false), IsScattering(false),
	IsMovingOntoBridge(false), Speed(0), SpeedBias(1),
	XFormOffset(0x80000000), YFormOffset(0x80000000),
	NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), Team(0),
	Group(255), Member(0), PathThreshhold(MOVE_CLOAK), PathDelay(0),
	TryTryAgain(PATH_RETRY), BaseAttackTimer(0),
	FormationSpeed(SPEED_FOOT), FormationMaxSpeed(MPH_IMMOBILE),
	HeadToCoord(0)
{
	IsSecondShot = false;
	Path[0] = FACING_NONE;
	for (int index = 0; index < 10; index++) NavQueue[index] = TARGET_NONE;
}
extern "C" void CNC_Drive_Set_GameActive(int) {}
void TechnoClass::Kill_Cargo(TechnoClass * source) { (void)source; }
void TechnoClass::Look(bool incremental) { (void)incremental; }
"""
    (root / 'drivestub.cpp').write_text(scpp)
    return True


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
             str(REPO / "cpp" / "win32shim"), "-c", name, "-o", out.name],
            cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit("prepare_drive: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
         str(REPO / "cpp" / "win32shim"), "-E", "drive.cpp"],
        cwd=root, capture_output=True, text=True, check=True)
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "drive.cpp").read_text())
    for body in BODIES:
        if body not in source:
            raise SystemExit("prepare_drive: shipped body missing: %s" % body)
    stub = (root / "drivestub.h").read_text() + (root / "drivestub.cpp").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub:
            raise SystemExit("prepare_drive: stub needle missing: %s" % needle)
    if '#include "function.h"' in source:
        raise SystemExit("prepare_drive: the umbrella is still included")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    changed = extract(root)
    changed = route(root) or changed
    changed = generate_stubs(root) or changed
    compile_one(root, "drive.cpp")
    compile_one(root, "drivestub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, DriveClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "DriveClass",
        leaf_fields=[('IsHarvesting', 1), ('IsMoebius', 1), ('IsTurretLockedDown', 1), ('IsOnShortTrack', 1)])
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_drive: %s is not reached by the module" % name)
    assert_shipped(root)
    print("prepare_drive: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "unchanged"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
