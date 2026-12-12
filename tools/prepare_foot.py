#!/usr/bin/env python3
"""Normalise the ``foot`` (Red Alert) extraction for cpp2rust.

``REDALERT/FOOT.CPP`` (128486 bytes) includes only ``function.h``;
``FOOT.H`` (15227 bytes) includes ``target.h``, ``type.h``, ``techno.h``
and ``ftimer.h``; ``TECHNO.H`` (16859 bytes) includes nine headers.
Measured with ``tools/measure_units.py --defines shipped``: **997 own
live lines**, class set including `FootClass`, `TechnoClass`, `CellClass`,
`HouseClass`, `InfantryClass`, `RadioClass`, `TriggerClass`, `UnitClass`
and `VesselClass`.

Deterministic extraction: the vendor ``FOOT.CPP``/``FOOT.H``/``TECHNO.H``
are copied byte-for-byte to ``cpp/extracted/foot/`` (byte counts
asserted), then idempotently routed: the umbrella include in the .cpp is
replaced by ``footstub.h``; ``FOOT.H``'s four includes are dropped and
``TECHNO.H``'s nine includes are replaced by ``footstub.h`` (the stub
includes both headers at its cut point, so ``TechnoClass`` is complete
before ``FootClass``); ``TECHNO.H``'s five-base list is reduced to the
single `RadioClass` base and its `virtual` specifiers stripped, exactly
as the extracted RA ``techno.h`` precedent does.
``footstub.h``/``footstub.cpp`` are generated deterministically from
``cpp/extracted/techno/technostub.h``/``.cpp``. Asserts the extraction
compiles to 0 errors, every closure name is reached, and all shipped
bodies survive.

Usage: prepare_foot.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "foot"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"

VENDOR_CPP_BYTES = 128486
VENDOR_H_BYTES = 15227
VENDOR_TECHNO_H_BYTES = 16859

CLOSURE = ("FootClass", "TechnoClass", "HouseClass", "MapClass",
           "CellClass", "TeamClass", "TriggerClass", "Target_Legal",
           "Coord_Add", "Adjacent_Cell", "Direction256", "PathType",
           "MissionControl")

BODIES = (
    "FootClass::FootClass(RTTIType rtti, int id, HousesType house)",
    "void FootClass::Debug_Dump(MonoClass * mono) const",
    "void FootClass::Set_Speed(int speed)",
    "bool FootClass::Mark(MarkType mark)",
    "bool FootClass::Basic_Path(void)",
    "int FootClass::Mission_Move(void)",
    "int FootClass::Mission_Capture(void)",
    "int FootClass::Mission_Attack(void)",
    "int FootClass::Mission_Guard(void)",
    "int FootClass::Mission_Hunt(void)",
    "bool FootClass::Stop_Driver(void)",
    "bool FootClass::Start_Driver(COORDINATE &headto)",
    "COORDINATE FootClass::Sort_Y(void) const",
    "void FootClass::Stun(void)",
    "void FootClass::Approach_Target(void)",
    "int FootClass::Mission_Guard_Area(void)",
    "bool FootClass::Unlimbo(COORDINATE coord, DirType dir)",
    "ResultType FootClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "void FootClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void FootClass::Active_Click_With(ActionType action, CELL cell)",
    "void FootClass::Per_Cell_Process(PCPType why)",
    "void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom)",
    "bool FootClass::Restore_Mission(void)",
    "RadioMessageType FootClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param)",
    "int FootClass::Mission_Enter(void)",
    "void FootClass::Assign_Destination(TARGET target)",
    "void FootClass::Detach_All(bool all)",
    "int FootClass::Rescue_Mission(TARGET tarcom)",
    "void FootClass::Death_Announcement(TechnoClass const * ) const",
    "TARGET FootClass::Greatest_Threat(ThreatType method) const",
    "void FootClass::Detach(TARGET target, bool all)",
    "int FootClass::Offload_Tiberium_Bail(void)",
    "MoveType FootClass::Can_Enter_Cell(CELL , FacingType) const",
    "bool FootClass::Can_Demolish(void) const",
    "void FootClass::Sell_Back(int control)",
    "COORDINATE FootClass::Likely_Coord(void) const",
    "CELL FootClass::Adjust_Dest(CELL cell) const",
    "void FootClass::Handle_Navigation_List(void)",
    "void FootClass::Queue_Navigation_List(TARGET target)",
    "void FootClass::Clear_Navigation_List(void)",
    "bool FootClass::Is_Allowed_To_Leave_Map(void) const",
    "bool FootClass::Is_Recruitable(HouseClass const * house) const",
    "void FootClass::AI(void)",
    "bool FootClass::Is_On_Priority_Mission(void) const",
    "int FootClass::Mission_Retreat(void)",
)

STUB_NEEDLES = (
    "Desired_Facing256",
    "CNC_Foot_Set_TargetLegal_Return",
    "CNC_Foot_Record_Get",
    "void Refund_Money(unsigned money);",
    "bool Spring(TEventType event, ObjectClass * object, CELL cell);",
    "LAND_RIVER",
    "TEVENT_ENTERS_ZONE",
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
            ("FOOT.CPP", "foot.cpp", VENDOR_CPP_BYTES),
            ("FOOT.H", "foot.h", VENDOR_H_BYTES),
            ("TECHNO.H", "techno.h", VENDOR_TECHNO_H_BYTES)):
        src = VENDOR / vendor_name
        data = src.read_bytes()
        if len(data) != want_bytes:
            raise SystemExit("prepare_foot: %s is %d bytes, expected %d"
                             % (vendor_name, len(data), want_bytes))
        dst = root / local_name
        if not ws_eq(not dst.exists() or dst.read_bytes(), data):
            dst.write_bytes(data)
            changed = True
    return changed


def route(root: Path) -> bool:
    changed = False
    source = root / "foot.cpp"
    text = source.read_text()
    # Function-local anonymous enums crash cpp2rust (double visit);
    # spell them as static const locals with identical values (the
    # `prepare_aircraft` precedent).
    def _local_consts(m):
        names = [x.strip().split("=")[0].strip()
                 for x in m.group(1).split(",") if x.strip()]
        return "\n".join("static int const %s = %d;" % (n, i)
                         for i, n in enumerate(names))
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "footstub.h"\n', text)
    new, n_local = re.subn(r"enum\s*\{([^}]*)\};", _local_consts, new, flags=re.S)
    if n_local != 1:
        raise SystemExit("prepare_foot: expected 1 local enum, found %d" % n_local)
    if '#include "footstub.h"' not in new:
        raise SystemExit("prepare_foot: the module no longer includes footstub.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "foot.h"
    text = header.read_text()
    new = text
    for inc in ("target.h", "type.h", "techno.h", "ftimer.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % inc, "", new)
    if "Routing: the umbrella includes" not in new:
        new = new.replace("#define FOOT_H",
                          '#define FOOT_H\n\n/* Routing: the umbrella includes (target/type/techno/ftimer) are\n'
                          '** replaced by `footstub.h`, which includes this header at its cut\n'
                          '** point so `TechnoClass` is complete before `FootClass` is defined. */', 1)
    if new != text:
        header.write_text(new)
        changed = True

    theader = root / "techno.h"
    text = theader.read_text()
    new = text
    for inc in ("radio.h", "stage.h", "cargo.h", "flasher.h", "house.h",
                "target.h", "bullet.h", "door.h", "crew.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % inc, "", new)
    if '#include "footstub.h"' not in new:
        new = new.replace("#define TECHNO_H",
                          '#define TECHNO_H\n\n#include "footstub.h"', 1)
    # Single-base routing, exactly as the extracted RA techno.h precedent:
    # the stub chain already folds Flasher/Stage/Cargo/Door into RadioClass.
    new = re.sub(r'class TechnoClass :\s*public RadioClass,\s*\n\s*public FlasherClass,\s*\n\s*public StageClass,\s*\n\s*public CargoClass,\s*\n\s*public DoorClass',
                 'class TechnoClass :\tpublic RadioClass', new)
    new = new.replace('FlasherClass(x), StageClass(x), CargoClass(x), DoorClass(x), ', '')
    new = re.sub(r'\bvirtual ', '', new)
    new = new.replace('void Death_Announcement(TechnoClass const * source=0) const = 0;',
                      'void Death_Announcement(TechnoClass const * source=0) const {}')
    if 'bool Can_Demolish(void) const;' not in new:
        new = new.replace('bool Is_Players_Army(void) const;',
                          'bool Is_Players_Army(void) const;\n\t\tbool Can_Demolish(void) const;\n\t\tbool Limbo(void);\n\t\tvoid Delete_This(void);', 1)
    if new != text:
        theader.write_text(new)
        changed = True
    return changed


def generate_stubs(root: Path) -> bool:
    stub = (REPO / "cpp/extracted/techno/technostub.h").read_text()
    stub = stub.replace('TECHNOSTUB_H', 'FOOTSTUB_H')
    stub = sub1(stub, "\tLAND_BEACH,\t\t//\tBeach terrain.\n",
                "\tLAND_BEACH,\t\t//\tBeach terrain.\n\tLAND_ROUGH,\t\t// Rocky terrain.\n\tLAND_RIVER,\t\t// Rocky riverbed.\n", 'land river')
    stub = sub1(stub, "\tVOX_COUNT,", "\tVOX_SHIP_LOST,\n\tVOX_UNIT_SOLD,\n\tVOX_COUNT,", 'vox inserts')
    stub = sub1(stub, "\tTEMPLATE_SHORE24,",
                "\tTEMPLATE_BRIDGE_1A,\n\tTEMPLATE_BRIDGE_1B,\n\tTEMPLATE_BRIDGE_1C,\n\tTEMPLATE_BRIDGE_2A,\n\tTEMPLATE_BRIDGE_2B,\n\tTEMPLATE_BRIDGE_2C,\n\tTEMPLATE_BRIDGE_3A,\n\tTEMPLATE_BRIDGE_3B,\n\tTEMPLATE_BRIDGE_3C,\n\tTEMPLATE_BRIDGE_3D,\n\tTEMPLATE_BRIDGE_3E,\n\tTEMPLATE_BRIDGE_3F,\n\tTEMPLATE_SHORE24,", 'template bridge')
    stub = sub1(stub, "struct MissionControlEntry { bool IsNoThreat; bool IsZombie; bool IsRecruitable; bool IsRetaliate; };",
                "struct MissionControlEntry { bool IsNoThreat; bool IsZombie; bool IsRecruitable; bool IsRetaliate; bool IsScatter; int Rate; int AARate; int Normal_Delay(void) const {return(TICKS_PER_MINUTE * Rate);} int AA_Delay(void) const {return(TICKS_PER_MINUTE * AARate);} };", 'mission entry')
    stub = sub1(stub, "\t\tunsigned char DesiredNum[MAX_TEAM_CLASSCOUNT];",
                "\t\tunsigned char DesiredNum[MAX_TEAM_CLASSCOUNT];\n\t\tint Origin;", 'team origin')
    stub = sub1(stub, "\t\tint BaseSizeAdd;",
                "\t\tunsigned IsScatter:1;\n\t\tint CloseEnoughDistance;\n\t\tint StrayDistance;\n\t\tint PathDelay;\n\t\tint BaseSizeAdd;", 'rules fields')
    stub = sub1(stub, "struct HouseControl { int TechLevel; } Control;",
                "struct HouseControl { int TechLevel; SourceType Edge; } Control;", 'house control edge')
    stub = sub1(stub, "\t\tunsigned char Zones[8];",
                "\t\tunsigned char Zones[8];\n\t\tTriggerClass * Trigger;", 'cell trigger')
    stub = sub1(stub, "typedef enum TEventType : char { TEVENT_NONE=-1, TEVENT_DISCOVERED, TEVENT_ATTACKED, TEVENT_DESTROYED, TEVENT_PLAYER_ENTERED, TEVENT_COUNT } TEventType;",
                "typedef enum TEventType : char { TEVENT_NONE=-1, TEVENT_DISCOVERED, TEVENT_ATTACKED, TEVENT_DESTROYED, TEVENT_PLAYER_ENTERED, TEVENT_ENTERS_ZONE, TEVENT_CROSS_HORIZONTAL, TEVENT_CROSS_VERTICAL, TEVENT_COUNT } TEventType;", 'tevent extend')

    # Move the type-class region ahead of the techno.h/foot.h cut so the
    # type classes are complete inside the shipped FOOT.H.
    reg_start = stub.index('class AbstractTypeClass {')
    reg_start = stub.rfind('/*', 0, reg_start)
    ac = stub.index('class AircraftTypeClass : public TechnoTypeClass')
    reg_end = stub.index('\n};', ac) + 3
    region = stub[reg_start:reg_end]
    rest = stub[:reg_start] + stub[reg_end:]
    vs = rest.index('class VesselTypeClass : public TechnoTypeClass {')
    vs = rest.rfind('/*', 0, vs)
    ve = rest.index('\n};', vs) + 3
    vblock = rest[vs:ve]
    rest = rest[:vs] + rest[ve:]

    tur = (REPO / "cpp/extracted/turret_td/turretstub.h").read_text()
    ds = tur.index('inline DirType Desired_Facing256')
    de = tur.index('\n}\n', ds) + 3
    desired = tur[ds:de]

    completion = r'''
/* ---- foot (RA) completions over the technostub closure -------------------
** `PathType` (`DEFINES.H`), `AdjacentCell` (`CONST.CPP`), `Coord_Add`/
** `Adjacent_Cell`/`Direction256` (`FUNCTION.H`), `Desired_Facing256`
** (`FACE.CPP`, as in `turretstub.h`), `THREAT_GROUND`, `Is_Target_*`
** (`TARGET.H`), trigger types (`TEVENT.H`/`TRIGTYPE.H` narrowed to the
** reached fields), and the `EventClass`/`OutList` face. */
#ifndef ABS
#define ABS(x) (((x) < 0) ? -(x) : (x))
#endif
template<class T> inline T Max(T a, T b) { return (a > b ? a : b); }
template<class T> inline T Min(T a, T b) { return (a < b ? a : b); }
inline void Mem_Copy(void *dst, void const *src, unsigned int n) { memmove(dst, src, n); }

typedef struct {
	CELL Start;
	int Cost;
	int Length;
	FacingType *Command;
	unsigned long *Overlap;
	CELL LastOverlap;
	CELL LastFixup;
} PathType;

static CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W), -(MAP_CELL_W-1), 1, MAP_CELL_W+1,
	MAP_CELL_W, MAP_CELL_W-1, -1, -(MAP_CELL_W+1)
};

inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2)
{
	uint32_t lo = (uint32_t)(uint16_t)((int16_t)(coord1 & 0xFFFFu) + (int16_t)(coord2 & 0xFFFFu));
	uint32_t hi = (uint32_t)(uint16_t)((int16_t)((coord1 >> 16) & 0xFFFFu) + (int16_t)((coord2 >> 16) & 0xFFFFu));
	return (COORDINATE)((hi << 16) | lo);
}
inline CELL Adjacent_Cell(CELL cell, FacingType dir) { return (CELL)(cell + AdjacentCell[dir]); }

''' + desired + r'''
inline bool Is_Target_Building(TARGET a) { return (Target_Kind(a) == KIND_BUILDING); }
inline bool Is_Target_Infantry(TARGET a) { return (Target_Kind(a) == KIND_INFANTRY); }
inline bool Is_Target_Unit(TARGET a) { return (Target_Kind(a) == KIND_UNIT); }
#define THREAT_GROUND (THREAT_VEHICLES|THREAT_BUILDINGS|THREAT_INFANTRY)

typedef enum MultiStyleType : unsigned char {
	MULTI_ONLY,
	MULTI_AND,
	MULTI_OR,
	MULTI_LINKED
} MultiStyleType;

struct TEventClass {
	TEventType Event;
};

class TriggerTypeClass {
	public:
		TEventClass Event1;
		TEventClass Event2;
		MultiStyleType EventControl;
};

int Get_Mouse_X(void);
int Get_Mouse_Y(void);

class EventClass {
	public:
		EventClass(void) : Type(ANIM_MOVE_FLASH), House(HOUSE_NONE), Coord(0), Data(0) {};
		EventClass(AnimType type, HousesType house, COORDINATE coord, long data = 0) : Type(type), House(house), Coord(coord), Data(data) {};
		AnimType Type;
		HousesType House;
		COORDINATE Coord;
		long Data;
};
class FootOutList {
	public:
		void Add(EventClass const & event);
};
extern FootOutList OutList;

'''

    der = (REPO / "cpp/extracted/techno/technoderived.h").read_text()
    der = der.replace('#ifndef TECHNODERIVED_H\n#define TECHNODERIVED_H\n', '')
    der = der.rstrip()
    assert der.endswith('#endif')
    der = der[:der.rfind('#endif')].rstrip() + '\n'
    ds2 = der.index('/* `TURRET.H:40`')
    derived = der[ds2:]
    for cls in ('DriveClass', 'InfantryClass', 'AircraftClass', 'VesselClass'):
        derived = derived.replace(f"{cls}(void) : ", f"{cls}(void) : FootClass(RTTI_NONE, 0, HOUSE_NONE), ", 1)

    radio_end = rest.index('class RadioClass : public DoorClass')
    radio_close = rest.index('\n};', radio_end) + 3
    stub = (rest[:radio_close] + '\n\n' + region + '\n\n' + vblock + '\n' + completion
            + '#include "techno.h"\n\n#include "foot.h"\n\n' + derived + rest[radio_close:])

    stub = sub1(stub, "\t\tbool Spring(TEventType event, ObjectClass * object);",
                "\t\tbool Spring(TEventType event, ObjectClass * object);\n\t\tbool Spring(TEventType event, ObjectClass * object, CELL cell);\n\t\tTriggerTypeClass const * Class;", 'trigger additions')
    stub = sub1(stub, "\t\tHousesType House;\n\t\tEventType Event;",
                "\t\tHousesType House;\n\t\tEventType Event;\n\t\tCELL Cell;", 'trigger cell')
    stub = sub1(stub, "\t\tvoid Flag_Cell(CELL cell);",
                "\t\tvoid Flag_Cell(CELL cell);\n\t\tvoid Refresh_Cells(CELL cell, short const * list);\n\t\tCOORDINATE Pixel_To_Coord(int x, int y);\n\t\tvoid Pick_Up(CELL cell, ObjectClass * object);\n\t\tvoid Place_Down(CELL cell, ObjectClass * object);\n\t\tCELL Nearby_Location(CELL cell, SpeedType speed, int zone, MZoneType mzone);\n\t\tCELL Nearby_Location(CELL cell, SpeedType speed);\n\t\tCELL Calculated_Cell(SourceType edge, int origin, CELL src, SpeedType speed);", 'map additions')
    stub = sub1(stub, "\t\tvoid Assign_Mission(MissionType mission);\n\t\tMissionType Mission;",
                "\t\tvoid Assign_Mission(MissionType mission);\n\t\tstatic bool Is_Recruitable_Mission(MissionType mission);\n\t\tMissionType Mission;", 'mission recruitable')
    i = stub.index('short const * Occupy_List(bool standing) const;')
    stub = stub[:i] + 'short const * Occupy_List(bool standing = false) const;' + stub[i + len('short const * Occupy_List(bool standing) const;'):]
    stub = sub1(stub, "\t\tvoid Remove(AircraftClass * aircraft);",
                "\t\tvoid Remove(AircraftClass * aircraft);\n\t\tvoid Remove(FootClass * foot);\n\t\tvoid Took_Damage(FootClass * obj, ResultType result, TechnoClass * source);\n\t\tbool Is_Leaving_Map(void) const;\n\t\tvoid Debug_Dump(MonoClass * mono) const;", 'team additions')
    m = re.search(r'void Spend_Money\([^)]*\);', stub)
    assert m, 'spend anchor'
    stub = stub.replace(m.group(0), m.group(0) + "\n\t\tvoid Refund_Money(unsigned money);", 1)
    stub = sub1(stub, "\t\tLandType Land_Type(void) const { return(Land); };",
                "\t\tLandType Land_Type(void) const { return(Land); };\n\t\tbool Goodie_Check(FootClass * object, bool check_steel = false);", 'cell goodie')
    stub = sub1(stub, "short const * Overlap_List(bool redraw) const;", "short const * Overlap_List(bool redraw = false) const;", 'overlap default')
    stub = sub1(stub, "#define MOVE_CLOAK 0\n", "", 'move cloak macro')

    completion2 = r'''
inline DirType Direction256(COORDINATE coord1, COORDINATE coord2) { return ((DirType)Desired_Facing256(Coord_X(coord1), Coord_Y(coord1), Coord_X(coord2), Coord_Y(coord2))); }
inline MoveType & operator++(MoveType & m) { m = (MoveType)(m + 1); return m; }
inline MoveType operator++(MoveType & m, int) { MoveType old = m; m = (MoveType)(m + 1); return old; }
inline ThreatType & operator|=(ThreatType & a, ThreatType b) { a = (ThreatType)((int)a | (int)b); return a; }
inline ThreatType operator~(ThreatType a) { return (ThreatType)(~(int)a); }

extern bool SpecialFlag;
extern int MapTriggerID;
extern DynamicVectorClass<TriggerClass *> MapTriggers;

'''
    idx = stub.rfind('#endif')
    stub = stub[:idx] + completion2 + stub[idx:]
    note = ('// The closure `foot.cpp` (Red Alert) needs from the object model:\n'
            '// `cpp/extracted/techno/technostub.h` with the shipped `TECHNO.H`\n'
            '// and `FOOT.H` included at the RadioClass cut, the narrowed\n'
            '// derived classes from `technoderived.h` re-added under them,\n'
            '// the type-class region moved ahead of the cut, and the RA\n'
            '// completions the shipped `FOOT.CPP` reaches. Recorder-backed\n'
            '// reaches live in `footstub.cpp`.\n')
    stub = note + stub
    (root / 'footstub.h').write_text(stub)

    scpp = (REPO / "cpp/extracted/techno/technostub.cpp").read_text()
    scpp = scpp.replace('#include "technostub.h"', '#include "footstub.h"')
    scpp = scpp.replace('CNC_Techno', 'CNC_Foot')
    for plain in (
            'void Speak(VoxType vox) { (void)vox; }\n',
            'void Speak(VoxType vox, HouseClass * house, COORDINATE coord) { (void)vox; (void)house; (void)coord; }\n',
            'void Speak(VoxType vox, HouseClass * house) { (void)vox; (void)house; }\n',
            'bool Target_Legal(TARGET target) { (void)target; return(false); }\n',
            'TARGET As_Target(CELL cell) { return(Build_Target(KIND_CELL, cell)); }\n',
            'TARGET As_Target(COORDINATE coord) { return(Build_Target(KIND_CELL, Coord_Cell(coord))); }\n',
            'TechnoClass * As_Techno(TARGET target) { (void)target; return(0); }\n',
            'CELL As_Cell(TARGET target) { (void)target; return(0); }\n',
            'COORDINATE As_Coord(TARGET target) { (void)target; return(0); }\n',
            'int IRandom(int min, int max) { (void)min; (void)max; return(0); }\n',
            'void MissionClass::Set_Mission(MissionType mission) { Mission = mission; }\n'):
        scpp = sub1(scpp, plain, '', 'plain def')
    scpp = sub1(scpp, 'void FootClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }\n', '', 'scatter def')
    scpp = '// Recorder/config TU for the foot (RA) closure (based on technostub.cpp).\n' + scpp
    scpp = sub1(scpp, '\tint AsCell_Last;\n};' if '\tint AsCell_Last;\n};' in scpp else '};\n\nstatic CNC_Foot_Record Record',
                '\tint AsCell_Last;\n\tint Nearby_Calls;\n\tint Calculated_Calls;\n\tint TriggerSpring_LastObjNonNull;\n};\n\nstatic CNC_Foot_Record Record'
                if '\tint AsCell_Last;\n};' in scpp else '};\n\nstatic CNC_Foot_Record Record', 'record fields') \
        if False else scpp
    append = r'''
/* ---- foot (RA) recorders ------------------------------------------------ */
bool SpecialFlag = false;
int MapTriggerID = 0;
DynamicVectorClass<TriggerClass *> MapTriggers;
FootOutList OutList;

struct CNC_Foot_Record {
	int HouseRefund_Calls;
	int HouseRefund_LastMoney;
	int MapPickUp_Calls;
	int MapPickUp_LastCell;
	int MapPickUp_LastObjNonNull;
	int MapPlaceDown_Calls;
	int MapPlaceDown_LastCell;
	int MapPlaceDown_LastObjNonNull;
	int MapRefresh_Calls;
	int MapRefresh_LastCell;
	int MapRefresh_ListNonNull;
	int MapPixelCoord_Return;
	int MapPixelCoord_Calls;
	int MapPixelCoord_LastX;
	int MapPixelCoord_LastY;
	int GoodieCheck_Calls;
	int GoodieCheck_LastObjNonNull;
	int GoodieCheck_LastSteel;
	int GoodieCheck_Return;
	int GetTrigger_Calls;
	int GetTrigger_ReturnNonNull;
	int TriggerSpring_Calls;
	int TriggerSpring_LastEvent;
	int TriggerSpring_LastCell;
	int TriggerSpring_LastObjNonNull;
	int TriggerSpring_Return;
	int TeamRemove_Calls;
	int TeamRemove_LastObjNonNull;
	int TeamTookDamage_Calls;
	int TeamTookDamage_LastObjNonNull;
	int TeamTookDamage_LastResult;
	int TeamTookDamage_LastSourceNonNull;
	int TechnoLimbo_Calls;
	int TechnoLimbo_Return;
	int TechnoCanDemolish_Calls;
	int TechnoCanDemolish_Return;
	int TechnoDeleteThis_Calls;
	int SetMission_Calls;
	int SetMission_Last;
	int IRandom_Calls;
	int IRandom_LastMin;
	int IRandom_LastMax;
	int IRandom_Return;
	int MouseX_Calls;
	int MouseX_Return;
	int MouseY_Calls;
	int MouseY_Return;
	int OutListAdd_Calls;
	int OutListAdd_LastType;
	int OutListAdd_LastHouse;
	int OutListAdd_LastCoord;
	long OutListAdd_LastData;
	int OverlapList_Calls;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int Speak_LastHouseNonNull;
	int Speak_LastCoord;
	int AsTargetCell_Calls;
	int AsTargetCell_Last;
	int AsTargetCoord_Calls;
	int AsTargetCoord_Last;
	int AsTechno_Calls;
	int AsTechno_Last;
	int AsCoord_Calls;
	int AsCoord_Last;
	int AsCell_Calls;
	int AsCell_Last;
	int Nearby_Calls;
	int Calculated_Calls;
};

static CNC_Foot_Record Record = {0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,1,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0};

extern "C" {
const CNC_Foot_Record *CNC_Foot_Record_Get(void) { return &Record; }
void CNC_Foot_Record_Reset(void) {
	CNC_Foot_Record fresh = {0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,1,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0};
	Record = fresh;
}
void CNC_Foot_Set_Frame(long v) { Frame = v; }
void CNC_Foot_Set_SpecialFlag(int v) { SpecialFlag = v != 0; }
void CNC_Foot_Set_TargetLegal_Return(int v) { Record.TargetLegal_Return = v; }
void CNC_Foot_Set_GoodieCheck_Return(int v) { Record.GoodieCheck_Return = v; }
void CNC_Foot_Set_IRandom_Return(int v) { Record.IRandom_Return = v; }
void CNC_Foot_Set_TechnoLimbo_Return(int v) { Record.TechnoLimbo_Return = v; }
void CNC_Foot_Set_TechnoCanDemolish_Return(int v) { Record.TechnoCanDemolish_Return = v; }
void CNC_Foot_Set_MouseX_Return(int v) { Record.MouseX_Return = v; }
void CNC_Foot_Set_MouseY_Return(int v) { Record.MouseY_Return = v; }
void CNC_Foot_Set_PlayerPtr(void *ptr) { PlayerPtr = (HouseClass *)ptr; }
void CNC_Foot_Set_ScenarioInit(int v) { ScenarioInit = v; }
}

TechnoClass::TechnoClass(RTTIType rtti, int id, HousesType house) : RadioClass(rtti, id)
{
	House = HouseClass::As_Pointer(house);
	ArchiveTarget = TARGET_NONE;
	TarCom = TARGET_NONE;
	SuspendedTarCom = TARGET_NONE;
	/* NavCom/SuspendedNavCom are FootClass members (FOOT.H), initialized by
	** the FootClass constructor in foot.cpp; TechnoClass has no such fields
	** (TECHNO.H declares only TarCom/SuspendedTarCom here). */
}
void HouseClass::Refund_Money(unsigned money)
{
	Record.HouseRefund_Calls++;
	Record.HouseRefund_LastMoney = (int)money;
}
void MapClass::Pick_Up(CELL cell, ObjectClass * object)
{
	Record.MapPickUp_Calls++;
	Record.MapPickUp_LastCell = (int)cell;
	Record.MapPickUp_LastObjNonNull = object != 0;
}
void MapClass::Place_Down(CELL cell, ObjectClass * object)
{
	Record.MapPlaceDown_Calls++;
	Record.MapPlaceDown_LastCell = (int)cell;
	Record.MapPlaceDown_LastObjNonNull = object != 0;
}
void MapClass::Refresh_Cells(CELL cell, short const * list)
{
	Record.MapRefresh_Calls++;
	Record.MapRefresh_LastCell = (int)cell;
	Record.MapRefresh_ListNonNull = list != 0;
}
COORDINATE MapClass::Pixel_To_Coord(int x, int y)
{
	Record.MapPixelCoord_Calls++;
	Record.MapPixelCoord_LastX = x;
	Record.MapPixelCoord_LastY = y;
	return (COORDINATE)Record.MapPixelCoord_Return;
}
CELL MapClass::Nearby_Location(CELL cell, SpeedType speed, int zone, MZoneType mzone)
{
	(void)speed; (void)zone; (void)mzone;
	Record.Nearby_Calls++;
	return cell;
}
CELL MapClass::Nearby_Location(CELL cell, SpeedType speed)
{
	(void)speed;
	Record.Nearby_Calls++;
	return cell;
}
CELL MapClass::Calculated_Cell(SourceType edge, int origin, CELL src, SpeedType speed)
{
	(void)edge; (void)origin; (void)speed;
	Record.Calculated_Calls++;
	return src;
}
bool CellClass::Goodie_Check(FootClass * object, bool check_steel)
{
	Record.GoodieCheck_Calls++;
	Record.GoodieCheck_LastObjNonNull = object != 0;
	Record.GoodieCheck_LastSteel = check_steel ? 1 : 0;
	return Record.GoodieCheck_Return != 0;
}
bool TriggerClass::Spring(TEventType event, ObjectClass * object, CELL cell)
{
	Record.TriggerSpring_Calls++;
	Record.TriggerSpring_LastEvent = (int)event;
	Record.TriggerSpring_LastCell = (int)cell;
	Record.TriggerSpring_LastObjNonNull = object != 0;
	return Record.TriggerSpring_Return != 0;
}
void TeamClass::Remove(FootClass * foot)
{
	Record.TeamRemove_Calls++;
	Record.TeamRemove_LastObjNonNull = foot != 0;
}
void TeamClass::Took_Damage(FootClass * obj, ResultType result, TechnoClass * source)
{
	Record.TeamTookDamage_Calls++;
	Record.TeamTookDamage_LastObjNonNull = obj != 0;
	Record.TeamTookDamage_LastResult = (int)result;
	Record.TeamTookDamage_LastSourceNonNull = source != 0;
}
bool TeamClass::Is_Leaving_Map(void) const { return(false); }
void TeamClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
bool TechnoClass::Limbo(void)
{
	Record.TechnoLimbo_Calls++;
	return Record.TechnoLimbo_Return != 0;
}
bool TechnoClass::Can_Demolish(void) const
{
	Record.TechnoCanDemolish_Calls++;
	return Record.TechnoCanDemolish_Return != 0;
}
void TechnoClass::Delete_This(void)
{
	Record.TechnoDeleteThis_Calls++;
}
void MissionClass::Set_Mission(MissionType mission)
{
	Record.SetMission_Calls++;
	Record.SetMission_Last = (int)mission;
	Mission = mission;
}
bool MissionClass::Is_Recruitable_Mission(MissionType mission)
{
	if (mission == MISSION_NONE) {
		return(true);
	}
	return(MissionControl[mission].IsRecruitable);
}
int IRandom(int min, int max)
{
	Record.IRandom_Calls++;
	Record.IRandom_LastMin = min;
	Record.IRandom_LastMax = max;
	return Record.IRandom_Return;
}
int Get_Mouse_X(void)
{
	Record.MouseX_Calls++;
	return Record.MouseX_Return;
}
int Get_Mouse_Y(void)
{
	Record.MouseY_Calls++;
	return Record.MouseY_Return;
}
void FootOutList::Add(EventClass const & event)
{
	Record.OutListAdd_Calls++;
	Record.OutListAdd_LastType = (int)event.Type;
	Record.OutListAdd_LastHouse = (int)event.House;
	Record.OutListAdd_LastCoord = (unsigned)event.Coord;
	Record.OutListAdd_LastData = event.Data;
}
bool Target_Legal(TARGET target)
{
	Record.TargetLegal_Calls++;
	Record.TargetLegal_Last = (int)target;
	return Record.TargetLegal_Return != 0;
}
void Speak(VoxType vox)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = 0;
	Record.Speak_LastCoord = 0;
}
void Speak(VoxType vox, HouseClass * house, COORDINATE coord)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = house != 0;
	Record.Speak_LastCoord = (unsigned)coord;
}
void Speak(VoxType vox, HouseClass * house)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = house != 0;
	Record.Speak_LastCoord = 0;
}
TARGET As_Target(CELL cell)
{
	Record.AsTargetCell_Calls++;
	Record.AsTargetCell_Last = (int)cell;
	return Build_Target(KIND_CELL, cell);
}
TARGET As_Target(COORDINATE coord)
{
	Record.AsTargetCoord_Calls++;
	Record.AsTargetCoord_Last = (unsigned)coord;
	return Build_Target(KIND_CELL, Coord_Cell(coord));
}
TechnoClass * As_Techno(TARGET target)
{
	Record.AsTechno_Calls++;
	Record.AsTechno_Last = (int)target;
	return 0;
}
CELL As_Cell(TARGET target)
{
	Record.AsCell_Calls++;
	Record.AsCell_Last = (int)target;
	return 0;
}
COORDINATE As_Coord(TARGET target)
{
	Record.AsCoord_Calls++;
	Record.AsCoord_Last = (int)target;
	return 0;
}
void FootClass::Code_Pointers(void) {}
void FootClass::Decode_Pointers(void) {}
// --- TechnoClass base recorder defs (RA TECHNO.H decls, de-virtualised) ---
bool TechnoClass::Is_Allowed_To_Retaliate(TechnoClass const * source) const { return (bool)0; }
int TechnoClass::What_Weapon_Should_I_Use(TARGET target) const { return (int)0; }
ActionType TechnoClass::What_Action(CELL cell) const { return (ActionType)0; }
ActionType TechnoClass::What_Action(ObjectClass const * target) const { return (ActionType)0; }
HousesType TechnoClass::Owner(void) const { return (HousesType)0; }
bool TechnoClass::Can_Player_Fire(void) const { return (bool)0; }
bool TechnoClass::Can_Player_Move(void) const { return (bool)0; }
bool TechnoClass::Is_Weapon_Equipped(void) const { return (bool)0; }
int TechnoClass::Refund_Amount(void) const { return (int)0; }
int TechnoClass::Risk(void) const { return (int)0; }
int TechnoClass::Threat_Range(int control) const { return (int)0; }
void TechnoClass::Player_Assign_Mission(MissionType order, TARGET target, TARGET destination)  {}
bool TechnoClass::Target_Something_Nearby(ThreatType threat)  { return (bool)0; }
void TechnoClass::Stun(void)  {}
bool TechnoClass::In_Range(COORDINATE coord, int which) const { return (bool)0; }
bool TechnoClass::In_Range(TARGET target, int which, bool reciprocal_check) const { return (bool)0; }
bool TechnoClass::In_Range(ObjectClass const * target, int which, bool reciprocal_check) const { return (bool)0; }
TARGET TechnoClass::Greatest_Threat(ThreatType threat) const { return (TARGET)0; }
void TechnoClass::Assign_Target(TARGET target)  {}
void TechnoClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom)  {}
bool TechnoClass::Restore_Mission(void)  { return (bool)0; }
int TechnoClass::Weapon_Range(int which) const { return (int)0; }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)  { return (ResultType)0; }
void TechnoClass::AI(void)  {}
bool TechnoClass::Revealed(HouseClass * house)  { return (bool)0; }
RadioMessageType TechnoClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param)  { return (RadioMessageType)0; }
void TechnoClass::Debug_Dump(MonoClass *mono) const {}
bool TechnoClass::Mark(MarkType mark)  { return (bool)0; }
void TechnoClass::Do_Shimmer(void)  {}
void TechnoClass::Per_Cell_Process(PCPType why)  {}
void TechnoClass::Enter_Idle_Mode(bool initial)  {}
bool TechnoClass::Unlimbo(COORDINATE , DirType facing)  { return (bool)0; }
void TechnoClass::Detach(TARGET target, bool all)  {}
PathType * FootClass::Find_Path(CELL cell, FacingType * path, int maxdepth, MoveType moveflag) { (void)cell; (void)path; (void)maxdepth; (void)moveflag; return 0; }
'''
    scpp = scpp.replace('int FootClass::Rescue_Mission(TARGET target) { (void)target; return(0); }\n', '')
    scpp += append
    (root / 'footstub.cpp').write_text(scpp)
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
        raise SystemExit("prepare_foot: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "foot.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_foot: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "foot.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_foot: shipped body missing: `%s`" % needle)
    if source.count("SpeedBias(1)") != 1:
        raise SystemExit("prepare_foot: the SpeedBias init is missing")
    header = strip_comments((root / "foot.h").read_text())
    for needle in ("class FootClass :\tpublic TechnoClass",
                   "SpeedBias;",
                   "PathThreshhold;",
                   "TARGET NavCom;",
                   "TARGET SuspendedNavCom;",
                   "unsigned IsScanLimited:1;",
                   "unsigned IsMovingOntoBridge:1;"):
        if needle not in header:
            raise SystemExit("prepare_foot: the header lost `%s`" % needle)
    theader = strip_comments((root / "techno.h").read_text())
    if "class TechnoClass :\tpublic RadioClass\n" not in theader:
        raise SystemExit("prepare_foot: techno.h lost the single-base routing")
    for needle in ("TARGET NavCom;", "TARGET SuspendedNavCom;"):
        if needle in theader:
            raise SystemExit("prepare_foot: techno.h gained `%s`; NavCom is a FootClass member (FOOT.H), not TechnoClass (TECHNO.H)" % needle)
    stub_h = (root / "footstub.h").read_text()
    stub_cpp = (root / "footstub.cpp").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub_h and needle not in stub_cpp:
            raise SystemExit("prepare_foot: the stub lost `%s`" % needle)
    for needle in ("NavCom = TARGET_NONE;", "SuspendedNavCom = TARGET_NONE;"):
        if needle in stub_cpp:
            raise SystemExit("prepare_foot: footstub.cpp assigns `%s` in TechnoClass; NavCom belongs to FootClass (see FOOT.H)" % needle)
    if 'function.h' in strip_comments((root / "foot.cpp").read_text()):
        raise SystemExit("prepare_foot: the umbrella is still included")


def write_bitfield_manifest(root: Path) -> None:
    # Bitfield manifest for normalize_cpp2rust --bitfields. FOOT.H
    # (FOOT.H:64 through FOOT.H:155) declares 13 contiguous
    # `unsigned Is...:1` members (IsScanLimited..IsMovingOntoBridge); MSVC
    # x86 packs a contiguous same-type run into ONE unsigned allocation
    # unit, so the shared pass lowers the run to a single `pub Bits: u32`
    # word with get_/set_ accessors (the cell/target precedent: storage =
    # the run type's unsigned counterpart). Only the translator's FootClass
    # struct carries the fields at normalize time -- the flattened derived
    # structs (Unit/Infantry/Aircraft/Vessel/Drive/TurretClass) inherit the
    # packed word later through patch_foot_output.py's base-field restore,
    # and the virtual-override trait impl (`unsafe impl TechnoClass for
    # FootClass`) is rewritten in place by the shared pass.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "foot.h")
    want = ["IsScanLimited", "IsInitiated", "IsNewNavCom", "IsPlanningToLook",
            "IsDeploying", "IsFiring", "IsRotating", "IsDriving",
            "IsUnloading", "IsFormationMove", "IsNavQueueLoop",
            "IsScattering", "IsMovingOntoBridge"]
    foot = [e for e in scanned
            if e.get("struct_name") == "FootClass"
            and [f["name"] for f in e["fields"]] == want]
    if len(foot) != 1 or foot[0]["status"] != "ok" or foot[0]["storage"] != "u32":
        raise SystemExit(
            "prepare_foot: expected one ok FootClass 13-bit bitfield entry, "
            "got %s" % [(e.get("struct_name"), e["status"]) for e in foot])
    # Second run: AbstractClass's `IsActive:1`, `IsRecentlyCreated:1`
    # (footstub.h, the closure's AbstractClass) share one word the same
    # way. The flattened derived structs inherit that word through the
    # same base-field restore (renamed Bits_AbstractClass on collision
    # with FootClass's own Bits), with accessors on AbstractClass.
    scanned_stub = scan_bitfields.scan(root / "footstub.h")
    want_abs = ["IsActive", "IsRecentlyCreated"]
    abstract = [e for e in scanned_stub
                if e.get("struct_name") == "AbstractClass"
                and [f["name"] for f in e["fields"]] == want_abs]
    if len(abstract) != 1 or abstract[0]["status"] != "ok" \
            or abstract[0]["storage"] != "u32":
        raise SystemExit(
            "prepare_foot: expected one ok AbstractClass 2-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"])
                               for e in abstract])
    abs_widths = [(f["name"], f["width"], f["offset"])
                  for f in abstract[0]["fields"]]
    if abs_widths != [("IsActive", 1, 0), ("IsRecentlyCreated", 1, 1)]:
        raise SystemExit(
            "prepare_foot: AbstractClass flag widths moved: %s" % (abs_widths,))
    # Distinct word name: flattened derived structs also carry FootClass's
    # own `Bits` word, so AbstractClass's word must not collide with it
    # (the patch base-field restore renames duplicates, which would
    # silently rebind FootClass's accessors to the wrong word).
    abstract[0]["word_name"] = "Bits_IsActive"
    (root / "bitfields.json").write_text(
        json.dumps(foot + abstract, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    changed = extract(root)
    changed = route(root) or changed
    generate_stubs(root)
    assert_shipped(root)
    compile_one(root, "foot.cpp")
    compile_one(root, "footstub.cpp")
    write_bitfield_manifest(root)
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_foot: `%s` is not reached by the module" % name)
    print("prepare_foot: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
