#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `object.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/OBJECT.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped TIBERIANDAWN/OBJECT.CPP`: **538
// own live lines**, classes reached `AbstractTypeClass`, `BuildingClass`,
// `FootClass`, `HouseClass`, `MixFileClass`, `ObjectClass`, `ObjectTypeClass`,
// `RadioClass`, `TechnoClass`, `TechnoTypeClass`.
//
// The two classes the module owns are `ObjectClass` (`OBJECT.H:58-261`,
// definition below, de-virtualised the way `technostub.h` de-virtualises it:
// the pure `Class_Of`/`Draw_It` become the `ClassOf` recorder pointer and the
// `Draw_It` recorder, and the three dispatch queries the bodies branch on --
// `Is_Techno`, `In_Which_Layer`, `What_Am_I` -- stay `virtual` here so a test
// subclass answers them on the C++ side while the translation answers them
// from the `*Override` recorder fields) and `ObjectTypeClass` (`TYPE.H:272`,
// narrowed to the reached surface, pure `Create_One_Of`/`Create_And_Place`
// dropped as `technostub.h` drops them).
//
// Everything else is a recorder for foreign runtime, in the `cnc_mission_td`
// pattern: `Map`, `Logic`, `CurrentObject`, the eight object vectors,
// `Special`, `LogicPage`, `PlayerPtr` and the game flags are plain state the
// harness sets and reads back; `Modify_Damage` (`COMBAT.CPP`), `Target_Legal`
// (`TARGET.CPP`), `MixFileClass::Retrieve`/`Hires_Retrieve` and
// `Map::Coord_To_Pixel` (`DISPLAY.CPP`) are knob recorders with the shipped
// identity/default answers. The coordinate helpers and `Cardinal_To_Fixed`
// are transcribed shipped bodies (`FUNCTION.H`, `CONST.CPP:155`,
// `COORD.CPP:313`).
#ifndef OBJECTSTUB_H
#define OBJECTSTUB_H

/* `DEFINES.H:88` defines `CHEAT_KEYS`; the shipped `Debug_Dump` body is
** live under it. */
#define CHEAT_KEYS 1

#include <stdint.h>
#include <string.h>

/* `DEFINES.H:1648-1651`; Win32 `unsigned long` pinned to four bytes. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t TARGET;
typedef int32_t cnc_long;

#define TARGET_NONE ((TARGET)0)
#define REFRESH_EOL 32767
#define MAX_PATH 260
#define CONQUER_PATH_MAX 9
#define MAP_CELL_W 64

/* `DEFINES.H:193-220`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE,
	RTTI_SMUDGETYPE, RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE, RTTI_OBJECT, RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:655-670`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:332-341`, verbatim. */
typedef enum MoveType : unsigned char {
	MOVE_OK, MOVE_CLOAK, MOVE_MOVING_BLOCK, MOVE_DESTROYABLE, MOVE_TEMP,
	MOVE_NO, MOVE_COUNT
} MoveType;

/* `DEFINES.H:2072-2086`, verbatim. */
typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;

/* `DEFINES.H:2118` Tiberian Dawn `DirType`, verbatim. */
typedef enum DirType : unsigned char {
	DIR_MIN=0, DIR_N=0, DIR_NE=1<<5, DIR_E=2<<5, DIR_SE=3<<5, DIR_S=4<<5,
	DIR_SW=5<<5, DIR_SW_X1=(5<<5)-8, DIR_SW_X2=(5<<5)-16, DIR_W=6<<5,
	DIR_NW=7<<5, DIR_MAX=254
} DirType;

/* `DEFINES.H:541-565`, verbatim. */
typedef enum ActionType : unsigned char {
	ACTION_NONE, ACTION_MOVE, ACTION_NOMOVE, ACTION_ENTER, ACTION_SELF,
	ACTION_ATTACK, ACTION_HARVEST, ACTION_SELECT, ACTION_TOGGLE_SELECT,
	ACTION_CAPTURE, ACTION_REPAIR, ACTION_SELL, ACTION_SELL_UNIT,
	ACTION_NO_SELL, ACTION_NO_REPAIR, ACTION_SABOTAGE, ACTION_ION,
	ACTION_NUKE_BOMB, ACTION_AIR_STRIKE, ACTION_GUARD_AREA,
	ACTION_TOGGLE_PRIMARY, ACTION_NO_DEPLOY, ACTION_COUNT
} ActionType;

/* `DEFINES.H:573-579`, verbatim. */
typedef enum ResultType : unsigned char {
	RESULT_NONE, RESULT_LIGHT, RESULT_HALF, RESULT_MAJOR, RESULT_DESTROYED
} ResultType;

/* `DEFINES.H:758-766`, verbatim. */
typedef enum LayerType : char {
	LAYER_NONE=-1, LAYER_GROUND, LAYER_AIR, LAYER_TOP, LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

/* `DEFINES.H:2041-2047`, verbatim. */
typedef enum MarkType : unsigned char {
	MARK_UP, MARK_DOWN, MARK_CHANGE, MARK_OVERLAP_DOWN, MARK_OVERLAP_UP
} MarkType;

/* `DEFINES.H:2055-2064`, verbatim. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU, WINDOW_SIDEBAR,
	WINDOW_EDITOR, WINDOW_CUSTOM, WINDOW_VIRTUAL
} WindowNumberType;

/* `DEFINES.H:2501-2508`, verbatim. */
typedef enum GameType : unsigned char {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:1599-1638`, verbatim. */
typedef enum RadioMessageType : unsigned char {
	RADIO_STATIC, RADIO_ROGER, RADIO_HELLO, RADIO_OVER_OUT, RADIO_PICK_UP,
	RADIO_ATTACH, RADIO_DELIVERY, RADIO_HOLD_STILL, RADIO_UNLOADED,
	RADIO_UNLOAD, RADIO_NEGATIVE, RADIO_BUILDING, RADIO_COMPLETE,
	RADIO_REDRAW, RADIO_DOCKING, RADIO_CAN_LOAD, RADIO_ARE_REFINERY,
	RADIO_TRYING_TO_LOAD, RADIO_MOVE_HERE, RADIO_NEED_TO_MOVE,
	RADIO_YEA_NOW_WHAT, RADIO_IM_IN, RADIO_BACKUP_NOW, RADIO_RUN_AWAY,
	RADIO_TETHER, RADIO_UNTETHER, RADIO_REPAIR, RADIO_PREPARED,
	RADIO_ATTACK_THIS, RADIO_RELOAD, RADIO_KICK, RADIO_PUNCH,
	RADIO_PREPARE_TO_BOX, RADIO_NEED_REPAIR, RADIO_ON_DEPOT, RADIO_COUNT
} RadioMessageType;

/* `DEFINES.H:485-513`, verbatim (the `cnc_mission_td` spelling). */
typedef enum MissionType : signed char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER,
	MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN,
	MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_TIMED_HUNT,
	MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:1781-1810`, verbatim. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1, WARHEAD_SA, WARHEAD_HE, WARHEAD_AP, WARHEAD_FIRE,
	WARHEAD_LASER, WARHEAD_PB, WARHEAD_FIST, WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT, WARHEAD_SPORE, WARHEAD_HEADBUTT, WARHEAD_FEEDME,
	WARHEAD_COUNT
} WarheadType;

/* `DEFINES.H:1849-1857`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE, ARMOR_WOOD, ARMOR_ALUMINUM, ARMOR_STEEL, ARMOR_CONCRETE,
	ARMOR_COUNT
} ArmorType;

/* `TRIGGER.H:40-58`, object events only; `EVENT_ATTACKED` is 2. */
typedef enum EventType : char {
	EVENT_NONE=-1, EVENT_PLAYER_ENTERED, EVENT_CELLFIRST=EVENT_PLAYER_ENTERED,
	EVENT_DISCOVERED, EVENT_OBJECTFIRST=EVENT_DISCOVERED, EVENT_ATTACKED,
	EVENT_DESTROYED, EVENT_ANY, EVENT_COUNT
} EventType;

/* `WWSTD.H:202-220` color enum; only `BLACK` (12) is named by the unit. */
typedef enum ColorType : int {
	TBLACK=0, PURPLE, CYAN, GREEN, LTGREEN, YELLOW, PINK, BROWN, RED,
	LTCYAN, LTBLUE, BLUE, BLACK, GREY, LTGREY, WHITE, COLOR_PADDING=0x1000
} ColorType;

/* `WWSTD.H` word spellings, verbatim. */
#define LOW_WORD(a) ((unsigned short)((cnc_long)(a) & 0x0000FFFFL))
#define HIGH_WORD(a) ((cnc_ulong)(a) >> 16)
#define MAKE_LONG(a,b) (((cnc_long)(a) << 16) | (cnc_long)((b)&0x0000FFFFL))

/* `FUNCTION.H:743-757`, bodies verbatim. */
inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}
inline int Cell_X(CELL cell) {return (int)(((unsigned)cell) & 0x3F);}
inline int Cell_Y(CELL cell) {return (int)(((unsigned)cell) >> 6);}
inline CELL XY_Cell(int x, int y) {return ((CELL)(((y)<<6)|(x)));}
inline COORDINATE XY_Coord(int x, int y) {return ((COORDINATE)MAKE_LONG(y, x));}
inline COORDINATE Cell_Coord(CELL cell) {return (COORDINATE) MAKE_LONG( (((cell & 0x0FC0)<<2)|0x80), ((((cell & 0x003F)<<1)+1)<<7) );}
inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2) {return (COORDINATE)MAKE_LONG((*((short*)(&coord1)+1) + *((short*)(&coord2)+1)), (*((short*)(&coord1)) + *((short*)(&coord2))));}
inline COORDINATE Coord_Snap(COORDINATE coord) {return (COORDINATE)MAKE_LONG((((*(((unsigned short *)&coord)+1))&0xFF00)|0x80), (((*((unsigned short *)&coord))&0xFF00)|0x80));}

/* `FUNCTION.H:199`'s commented C spelling of the MASM `Coord_Cell` -- the
** only in-tree body (the `cnc_abstract_td` spelling). */
inline CELL Coord_Cell(COORDINATE coord)
{
	return (CELL)(((*(((unsigned short *)&coord)+1) & 0xFF00) >> 2) | *(((unsigned char *)&coord)+1));
}

/* `CONST.CPP:144-165`, tables verbatim. */
static CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W), -(MAP_CELL_W-1), 1, MAP_CELL_W+1,
	MAP_CELL_W, MAP_CELL_W-1, -1, -(MAP_CELL_W+1)
};
static COORDINATE const AdjacentCoord[FACING_COUNT] = {
	0xFF000000L, 0xFF000100L, 0x00000100L, 0x01000100L,
	0x01000000L, 0x0100FF00L, 0x0000FF00L, 0xFF00FF00L
};

/* `FUNCTION.H:766-768`, bodies verbatim over the tables above. */
inline COORDINATE Adjacent_Cell(COORDINATE coord, FacingType dir) {return (Coord_Snap(Coord_Add(AdjacentCoord[dir & 0x07], coord)));}
inline CELL Adjacent_Cell(CELL cell, FacingType dir) {return (CELL)(cell + AdjacentCell[dir]);}

/* `COORD.CPP:313-324` (the `#ifdef OBSOLETE` C copy; the live body is
** `COORDA.ASM`'s `div`): `(cardinal << 8) / base` truncated to 16 bits,
** `0xFFFF` for a zero base. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base) {
		return (unsigned)(((uint32_t)cardinal << 8) / (uint32_t)base) & 0xFFFFu;
	}
	return (0xFFFFu);
}

/* `TYPE.H:232-264`, verbatim declaration; the four one-line bodies are
** `ABSTRACT.CPP`'s, transcribed inline. The constructor body is
** `ABSTRACT.CPP`'s and lives in `objectstub.cpp`. */
class AbstractTypeClass
{
	public:
		char IniName[9];
		int Name;
		AbstractTypeClass(void) {};
		AbstractTypeClass(int name, char const * ini);
		RTTIType What_Am_I(void) const {return RTTI_ABSTRACTTYPE;};
		COORDINATE Coord_Fixup(COORDINATE coord) const {return coord;}
		int Full_Name(void) const {return Name;};
		void Set_Name(char const *buf) const
		{
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};
		unsigned short Get_Ownable(void) const {return 0xffff;};
};

/* `ABSTRACT.H:48-126`, de-virtualised to the reached fields. The shipped
** inline `Owner` answers `HOUSE_NONE`; the recorder field `OwnerHouse`
** (default `HOUSE_NONE`) stands in for the derived-class override the game
** would supply, the `cnc_mission_td` AICalls pattern. `CanEnterResult`
** likewise knobs the shipped inline `Can_Enter_Cell` (`MOVE_OK`). */
class AbstractClass
{
	public:
		COORDINATE Coord;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;
		unsigned char SaveLoadPadding[8];
		HousesType OwnerHouse;
		MoveType CanEnterResult;
		AbstractClass(void) : Coord(0), IsActive(0), IsRecentlyCreated(0), OwnerHouse(HOUSE_NONE), CanEnterResult(MOVE_OK) {};
		virtual ~AbstractClass(void) {};
		virtual HousesType Owner(void) const {return OwnerHouse;};
		COORDINATE Center_Coord(void) const {return Coord;};
		COORDINATE Target_Coord(void) const {return Coord;};
		MoveType Can_Enter_Cell(CELL , FacingType = FACING_NONE) const {return CanEnterResult;};
		void AI(void) {};
		void Set_Active(void) {IsActive = true; IsRecentlyCreated = true;}
		HousesType Recorder_Owner(void) const {return OwnerHouse;};
};

/* `TYPE.H:272-387`, narrowed to the reached surface (the `technostub.h`
** spelling): the pure `Create_And_Place`/`Create_One_Of` are dropped. */
class ObjectTypeClass : public AbstractTypeClass
{
	public:
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsFlammable:1;
		unsigned IsSentient:1;
		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		void const * RadarIcon;
		ObjectTypeClass(	bool is_sentient,
								bool is_flammable,
								bool is_crushable,
								bool is_stealthy,
								bool is_selectable,
								bool is_legal_target,
								bool is_insignificant,
								bool is_immune,
								int fullname,
								char const *name,
								ArmorType armor,
								unsigned short strength);
		static void One_Time(void);
		int Max_Pips(void) const;
		void Dimensions(int &width, int &height) const;
		int Cost_Of(void) const;
		int Time_To_Build(HousesType house) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;
		class BuildingClass * Who_Can_Build_Me(bool, bool, HousesType) const;
		void const * Get_Cameo_Data(void) const;
		void const * Get_Image_Data(void) const {return ImageData;};
		void const * Get_Radar_Data(void) const {return RadarIcon;};
		static void const * SelectShapes;
		static void const * PipShapes;
};

/* `TYPE.H:395`, narrowed to the one reached field: the
** `((TechnoTypeClass const &)Class_Of()).IsLeader` cast in
** `ObjectClass::Set_Selected_By_Player`. */
class TechnoTypeClass : public ObjectTypeClass
{
	public:
		unsigned IsLeader:1;
		TechnoTypeClass(void) : ObjectTypeClass(false, false, false, false, true, true, false, false, 0, "", ARMOR_NONE, 0), IsLeader(0) {};
};

/* `TYPE.H:144`'s `House` field, narrowed. */
class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {};
};

class ObjectClass;
class RadioClass;
class MonoClass;
class TechnoClass;

/* `TRIGGER.H:128`, narrowed to the reached overload: a recorder. */
class TriggerClass {
	public:
		TriggerClass(void) : SpringCalls(0), LastEvent(EVENT_NONE), LastObject(0) {};
		bool Spring(EventType event, ObjectClass * object) { SpringCalls++; LastEvent = event; LastObject = object; return(true); };
		int SpringCalls;
		EventType LastEvent;
		ObjectClass * LastObject;
};

/* `HOUSE.H:58`, narrowed to the reached `Class->House` walk plus the
** `Detach` recorder `Detach_This_From_All` drives. */
class HouseClass {
	public:
		HouseClass(void) : Class(0), DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		HouseTypeClass const * Class;
		int DetachCalls;
		TARGET DetachTarget;
		int DetachAll;
};

/* Element recorders for the eight vectors `Detach_This_From_All` sweeps:
** each carries only the reached `Detach(TARGET, bool)` call. */
class TeamClass {
	public:
		TeamClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class UnitClass {
	public:
		UnitClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class InfantryClass {
	public:
		InfantryClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class AircraftClass {
	public:
		AircraftClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class BuildingClass {
	public:
		BuildingClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class BulletClass {
	public:
		BulletClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};
class AnimClass {
	public:
		AnimClass(void) : DetachCalls(0), DetachTarget(0), DetachAll(0) {};
		void Detach(TARGET target, bool all) { DetachCalls++; DetachTarget = target; DetachAll = all ? 1 : 0; };
		int DetachCalls; TARGET DetachTarget; int DetachAll;
};

/* The eight `DynamicVectorClass<T *>` globals `Detach_This_From_All`
** sweeps (`EXTERNS.H`), as fixed recorder arrays. */
class HouseVector { public: HouseClass * Items[16]; int n; HouseVector(void) : n(0) {} int Count(void) const {return n;} HouseClass * Ptr(int i) const {return Items[i];} };
class TeamVector { public: TeamClass * Items[16]; int n; TeamVector(void) : n(0) {} int Count(void) const {return n;} TeamClass * Ptr(int i) const {return Items[i];} };
class UnitVector { public: UnitClass * Items[16]; int n; UnitVector(void) : n(0) {} int Count(void) const {return n;} UnitClass * Ptr(int i) const {return Items[i];} };
class InfantryVector { public: InfantryClass * Items[16]; int n; InfantryVector(void) : n(0) {} int Count(void) const {return n;} InfantryClass * Ptr(int i) const {return Items[i];} };
class AircraftVector { public: AircraftClass * Items[16]; int n; AircraftVector(void) : n(0) {} int Count(void) const {return n;} AircraftClass * Ptr(int i) const {return Items[i];} };
class BuildingVector { public: BuildingClass * Items[16]; int n; BuildingVector(void) : n(0) {} int Count(void) const {return n;} BuildingClass * Ptr(int i) const {return Items[i];} };
class BulletVector { public: BulletClass * Items[16]; int n; BulletVector(void) : n(0) {} int Count(void) const {return n;} BulletClass * Ptr(int i) const {return Items[i];} };
class AnimVector { public: AnimClass * Items[16]; int n; AnimVector(void) : n(0) {} int Count(void) const {return n;} AnimClass * Ptr(int i) const {return Items[i];} };

/* `OBJECT.H:58-261`, de-virtualised (the `technostub.h` spelling): shipped
** fields in shipped order, then the recorder fields. `ClassOf` stands in for
** the pure `Class_Of`; `TechnoOverride`/`LayerOverride`/`RTTIOverride` stand
** in for the derived-class answers to the three virtual queries the bodies
** branch on (sentinels: techno 0 = false, layer `LAYER_NONE` never matches
** the shipped `LAYER_GROUND` answer so -2 = shipped, rtti -1 = shipped
** `RTTI_OBJECT`). `Draw_It` is the recorder the shipped pure virtual becomes.
** The bodies stay in `object.cpp`. */
/* `DEFINES.H:2858`, verbatim (the `technostub.h` spelling). */
typedef struct FireDataType {
	COORDINATE Center;
	int Distance;
} FireDataType;

class ObjectClass : public AbstractClass
{
	public:
		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned short IsSelectedMask;
		unsigned IsAnimAttached:1;
		ObjectClass * Next;
		TriggerClass * Trigger;
		short Strength;
		unsigned char SaveLoadPadding[16];
		ObjectTypeClass const * ClassOf;
		int TechnoOverride;
		int LayerOverride;
		int RTTIOverride;
		ObjectClass(void);
		~ObjectClass(void) {};
		virtual RTTIType What_Am_I(void) const;
		int operator < (ObjectClass const & object) const {return Sort_Y() < object.Sort_Y();};
		int operator > (ObjectClass const & object) const {return Sort_Y() > object.Sort_Y();};
		static void Init(void);
		ActionType What_Action(ObjectClass *) const;
		ActionType What_Action(CELL) const;
		virtual LayerType In_Which_Layer(void) const;
		bool Is_Infantry(void) const;
		virtual bool Is_Techno(void) const;
		unsigned char Get_Ownable(void) const;
		ObjectTypeClass const & Class_Of(void) const {return(*ClassOf);};
		int Full_Name(void) const;
		bool Can_Repair(void) const;
		bool Can_Demolish(void) const;
		bool Can_Demolish_Unit(void) const;
		bool Can_Capture(void) const;
		bool Can_Player_Fire(void) const;
		bool Can_Player_Move(void) const;
		COORDINATE Docking_Coord(void) const;
		COORDINATE Target_Coord(void) const;
		COORDINATE Center_Coord(void) const;
		COORDINATE Render_Coord(void) const;
		COORDINATE Sort_Y(void) const;
		FireDataType Fire_Data(int) const;
		COORDINATE Fire_Coord(int ) const;
		bool Limbo(void);
		bool Unlimbo(COORDINATE , DirType facing = DIR_N);
		void Detach(TARGET, bool) {};
		void Detach_All(bool all=true);
		static void Detach_This_From_All(TARGET target, bool all=true);
		void Record_The_Kill(TechnoClass * );
		void Do_Shimmer(void);
		int Exit_Object(TechnoClass *);
		bool Render(bool forced);
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;
		unsigned Health_Ratio(void) const;
		void Draw_It(int x, int y, WindowNumberType window);
		void Hidden(void);
		void Look(bool =false);
		bool Mark(MarkType);
		void Active_Click_With(ActionType , ObjectClass *);
		void Active_Click_With(ActionType , CELL );
		void Clicked_As_Target(HousesType house,int = 7);
		bool Select(bool allow_mixed = false);
		void Unselect(void);
		void Unselect_All_Players(void);
		void Unselect_All_Players_Except_Owner(void);
		bool Is_Selected_By_Player(HouseClass *player = NULL) const;
		void Set_Selected_By_Player(HouseClass *player = NULL);
		void Set_Unselected_By_Player(HouseClass *player = NULL);
		bool In_Range(COORDINATE , int=0) const;
		int Weapon_Range(int =0) const;
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source=0);
		TARGET As_Target(void) const;
		void Scatter(COORDINATE , bool=false, bool=false);
		bool Catch_Fire(void);
		void Fire_Out(void);
		int Value(void) const;
		MissionType Get_Mission(void) const;
		BuildingClass * Who_Can_Build_Me(bool intheory, bool legal) const;
		RadioMessageType Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param);
		bool Revealed(HouseClass * house);
		void Repair(int );
		void Sell_Back(int );
		void Code_Pointers(void);
		void Decode_Pointers(void);
		void Debug_Dump(MonoClass *mono) const;
		void Move(FacingType);
	private:
		void Mark_For_Redraw(void);
};


/* `TECHNO.H:51`, narrowed to the three reached members: the `IsALoaner`
** bitfield `Select` reads and the `Risk`/`Owner` answers `Mark` reads after
** the `(TechnoClass *)this` cast. */
class TechnoClass : public ObjectClass {
	public:
		TechnoClass(void) : IsALoaner(0), RiskValue(0), OwnerHouse(HOUSE_NONE) {};
		bool Is_Techno(void) const {return(true);};
		int Risk(void) const {return(RiskValue);};
		HousesType Owner(void) const {return(OwnerHouse);};
		unsigned IsALoaner:1;
		int RiskValue;
		HousesType OwnerHouse;
};

/* `FOOT.H:165,208`, narrowed to the reached path pair `Render` reads after
** the `(FootClass *)this` cast. */
class FootClass : public ObjectClass {
	public:
		FootClass(void) : HeadToCoord(0) { for (int i = 0; i < CONQUER_PATH_MAX; i++) Path[i] = FACING_NONE; };
		COORDINATE Head_To_Coord(void) const {return(HeadToCoord);};
		COORDINATE HeadToCoord;
		FacingType Path[CONQUER_PATH_MAX];
};

/* `MONOC.H:41`, narrowed to the three reached calls; a recorder defined in
** `objectstub.cpp` (the Rust side mirrors it in the patch raft). */
class MonoClass {
	public:
		void Printf(char const * fmt, ...);
		void Set_Cursor(int x, int y);
		void Text_Print(char const * text, int x, int y);
};

/* `CELL.H:254`, narrowed: the threat cell `Mark` adjusts. */
class CellClass {
	public:
		CellClass(void) : ThreatGood(0), ThreatBad(0), ThreatNeutral(0), AdjustCalls(0), LastHouse(HOUSE_NONE), LastThreat(0) {};
		void Adjust_Threat(HousesType house, int threat_value) { AdjustCalls++; LastHouse = house; LastThreat = threat_value; if (house == HOUSE_GOOD) ThreatGood += threat_value; else if (house == HOUSE_BAD) ThreatBad += threat_value; else if (house == HOUSE_NEUTRAL) ThreatNeutral += threat_value; };
		int ThreatGood;
		int ThreatBad;
		int ThreatNeutral;
		int AdjustCalls;
		HousesType LastHouse;
		int LastThreat;
};

/* `MAP.H:44`/`DISPLAY.H:174-177`, narrowed to the reached surface: a
** recorder. `Coord_To_Pixel` answers the knob `PixelOk` (default true) and
** the lepton-to-pixel spelling of `FUNCTION.H:769` over recorder offsets. */
class MapClass {
	public:
		MapClass(void) : PendingObject(0), PixelOk(1), PixelX(0), PixelY(0), RemoveCalls(0), RemoveLayer(LAYER_NONE), SubmitCalls(0), SubmitLayer(LAYER_NONE), DetachCalls(0), FlagCalls(0), FlagArg(0), OverlapUpCalls(0), OverlapDownCalls(0), LastCell(0) { for (int i = 0; i < 4096; i++) Cells[i] = CellClass(); };
		TechnoTypeClass const * PendingObject;
		int PixelOk;
		int PixelX;
		int PixelY;
		int RemoveCalls;
		LayerType RemoveLayer;
		int SubmitCalls;
		LayerType SubmitLayer;
		int DetachCalls;
		int FlagCalls;
		int FlagArg;
		int OverlapUpCalls;
		int OverlapDownCalls;
		CELL LastCell;
		CellClass Cells[4096];
		CellClass & operator[](CELL cell) { return(Cells[(unsigned short)cell]); };
		CellClass const & operator[](CELL cell) const { return(Cells[(unsigned short)cell]); };
		bool Coord_To_Pixel(COORDINATE coord, int & x, int & y) const { x = PixelX; y = PixelY; (void)coord; return(PixelOk != 0); };
		void Remove(ObjectClass const *, LayerType layer) { RemoveCalls++; RemoveLayer = layer; };
		void Submit(ObjectClass const *, LayerType layer) { SubmitCalls++; SubmitLayer = layer; };
		void Detach(ObjectClass *) { DetachCalls++; };
		void Flag_To_Redraw(bool redraw = true) { FlagCalls++; FlagArg = redraw ? 1 : 0; };
		void Overlap_Up(CELL cell, ObjectClass *) { OverlapUpCalls++; LastCell = cell; };
		void Overlap_Down(CELL cell, ObjectClass *) { OverlapDownCalls++; LastCell = cell; };
};

/* `LOGIC.H:44` (`LayerClass` submit/delete), narrowed to a recorder. */
class LogicClass {
	public:
		LogicClass(void) : SubmitCalls(0), DeleteCalls(0), LastSubmit(0), LastDelete(0) {};
		void Submit(ObjectClass * object) { SubmitCalls++; LastSubmit = object; };
		void Delete(ObjectClass * object) { DeleteCalls++; LastDelete = object; };
		int SubmitCalls;
		int DeleteCalls;
		ObjectClass * LastSubmit;
		ObjectClass * LastDelete;
};

/* `EXTERNS.H:160`'s `SelectedObjectsType`
** (`DynamicVectorArrayClass<ObjectClass *, HOUSE_COUNT, HOUSE_FIRST>`),
** narrowed to one flat recorder list: the house sublists collapse, which
** the harness observes only through membership and count. */
class SelectedObjectsType {
	public:
		SelectedObjectsType(void) : n(0) {};
		ObjectClass * Items[64];
		int n;
		int Count(void) const {return n;};
		ObjectClass * operator[](int i) const {return Items[i];};
		void Add(HousesType, ObjectClass * object) { if (n < 64) Items[n++] = object; };
		void Add_Head(HousesType, ObjectClass * object) { if (n < 64) { for (int i = n; i > 0; i--) Items[i] = Items[i-1]; Items[0] = object; n++; } };
		void Delete(HousesType, ObjectClass * object) { RemoveOne(object); };
		void Delete_All(ObjectClass * object) { RemoveOne(object); };
		void Delete_All_Except(ObjectClass * keep, HousesType) { int w = 0; for (int i = 0; i < n; i++) { if (Items[i] == keep) Items[w++] = Items[i]; } n = w; };
		void Clear_All(void) { n = 0; };
		void RemoveOne(ObjectClass * object) { for (int i = 0; i < n; i++) { if (Items[i] == object) { for (int j = i + 1; j < n; j++) Items[j-1] = Items[j]; n--; return; } } };
};

/* `SPECIAL.H`, narrowed to the reached `IsShowPath` bit. */
class SpecialClass {
	public:
		SpecialClass(void) : IsShowPath(0) {};
		unsigned IsShowPath:1;
};

/* `DISPLAY.H`'s viewport, narrowed to the reached `Draw_Line`. */
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void) : DrawLineCalls(0), LastX1(0), LastY1(0), LastX2(0), LastY2(0), LastColor(0) {};
		void Draw_Line(int x1, int y1, int x2, int y2, int color) { DrawLineCalls++; LastX1 = x1; LastY1 = y1; LastX2 = x2; LastY2 = y2; LastColor = color; };
		int DrawLineCalls;
		int LastX1;
		int LastY1;
		int LastX2;
		int LastY2;
		int LastColor;
};

/* `MIXFILE.H`, narrowed: `Retrieve` is a recorder (below). */
class MixFileClass {
	public:
		static void const * Retrieve(char const * name);
};

/* The globals the shipped bodies reach (`EXTERNS.H`/`GAME.H` spellings),
** defined in `objectstub.cpp`. */
extern MapClass Map;
extern LogicClass Logic;
extern SelectedObjectsType CurrentObject;
extern HouseVector Houses;
extern TeamVector Teams;
extern UnitVector Units;
extern InfantryVector Infantry;
extern AircraftVector Aircraft;
extern BuildingVector Buildings;
extern BulletVector Bullets;
extern AnimVector Anims;
extern SpecialClass Special;
extern GraphicViewPortClass * LogicPage;
extern HouseClass * PlayerPtr;
extern bool GameActive;
extern int ScenarioInit;
extern GameType GameToPlay;
extern bool Debug_Map;
extern bool Debug_Unshroud;

/* Foreign runtime the bodies call, as knob recorders defined in
** `objectstub.cpp`: `Modify_Damage` (`COMBAT.CPP:69`, identity by default),
** `Target_Legal` (`TARGET.CPP:399`, shipped first line by default),
** `Hires_Retrieve` (`DISPLAY.H` shape loader), `Unselect_All`
** (`CONQUER.CPP:2497`, transcribed loop over the recorder list). */
int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance);
bool Target_Legal(TARGET target);
void const * Hires_Retrieve(char const * name);
void Unselect_All(void);

/* The recorder register the harness drives on both sides. The C++ half
** lives in `objectstub.cpp`; the Rust half in the patch raft + `lib.rs`. */
extern "C" {
void CNC_ObjectCpp_World_Reset(void);
int CNC_ObjectCpp_DrawIt_Calls(void);
int CNC_ObjectCpp_DrawIt_X(void);
int CNC_ObjectCpp_DrawIt_Y(void);
int CNC_ObjectCpp_DrawIt_Window(void);
void CNC_ObjectCpp_Set_ModifyDamage(int value);
int CNC_ObjectCpp_ModifyDamage_Calls(void);
int CNC_ObjectCpp_ModifyDamage_LastDamage(void);
int CNC_ObjectCpp_ModifyDamage_LastDistance(void);
int CNC_ObjectCpp_ModifyDamage_LastWarhead(void);
int CNC_ObjectCpp_ModifyDamage_LastArmor(void);
void CNC_ObjectCpp_Set_TargetLegal(int value);
int CNC_ObjectCpp_TargetLegal_Calls(void);
int CNC_ObjectCpp_Retrieve_Calls(void);
int CNC_ObjectCpp_Retrieve_LastHash(void);
int CNC_ObjectCpp_Hires_Calls(void);
int CNC_ObjectCpp_Hires_LastHash(void);
int CNC_ObjectCpp_Mono_TextCalls(void);
int CNC_ObjectCpp_Mono_LastTextX(void);
int CNC_ObjectCpp_Mono_LastTextY(void);
const char * CNC_ObjectCpp_Mono_LastText(void);
int CNC_ObjectCpp_Mono_CursorX(void);
int CNC_ObjectCpp_Mono_CursorY(void);
const char * CNC_ObjectCpp_Mono_PrintfBuf(void);
void CNC_ObjectCpp_Mono_Reset(void);
int CNC_ObjectCpp_UnselectAll_Calls(void);
}

#endif
