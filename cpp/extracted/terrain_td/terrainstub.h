#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `terrain.cpp` (Tiberian Dawn) needs from the object model.
//
// `TIBERIANDAWN/TERRAIN.CPP` includes `function.h` (the umbrella) and
// `terrain.h`. Measured with `tools/measure_units.py --defines shipped`:
// 305 own live lines; class set includes TerrainTypeClass/TriggerClass.
//
// De-virtualised closure:
//   * `ObjectClass` flattened with `AbstractClass`/`StageClass` members the
//     unit reaches (ID/RTTI, IsActive/IsInLimbo, Coord, Strength, Height,
//     Stage/Rate/timer). `Fetch_Stage`/`Set_Stage`/`Set_Rate`/
//     `Graphic_Logic` keep the shipped `STAGE.H` bodies over a
//     Started/DelayTime timer pair (the CDTimerClass stored value).
//     `Mark`/`Limbo`/`Unlimbo`/`AI`/`Detach_All`/`Take_Damage` are recorders
//     in `terrainstub.cpp` with harness-configurable returns; `As_Target`
//     keeps `ABSTRACT.H:98` over TARGET_MANTISSA 24; `As_Coord` is a fixture
//     hook and `As_Cell` keeps `TARGET.CPP:496-499`.
//   * `Terrains` pool (`Allocate`/`Free`/`Free_All`/`ID`/`Count`/`Ptr`) over
//     16 static slots, recorder-counted. `Count` is the slot count; `Ptr`
//     returns NULL for a free slot, which is what `Write_INI`'s guards read.
//   * `Map`/`CellClass`: `Pick_Up`/`Place_Down`/`Refresh_Cells`/
//     `Zone_Reset` recorders; cell access goes through the `CNC_Terrain_Map_Cell`
//     hook; `Is_Clear_To_Build` (both overloads) and `Spread_Tiberium` are
//     configurable recorders; `Flag.Occupy.Monolith` is a real field.
//   * `TerrainTypeClass`/`TerrainTypes`: reached fields only (Type,
//     CenterBase, Theater, IsWaterBased, IsImmune, Armor, MaxStrength) plus
//     the image/radar data pointers `Get_Image_Data`/`Get_Radar_Data` read.
//     `Class` is a plain pointer here; the shipped `CCPtr<TerrainTypeClass>`
//     wrapper is spelled by `terrain.h`'s routed declaration (see
//     `tools/prepare_terrain.py`).
//   * `AnimClass` construction/`Attach_To`, `Shorten_Attached_Anims`,
//     `CC_Draw_Shape` (recording the IsTheaterShape value at call time) and
//     `Get_Build_Frame_Count` are recorders. `Rule.GrowthRate` is modelled
//     as its integral value (the shipped `fixed` converts to long in the
//     AI modulo), `Scen.Theater`, `GameActive`, `Debug_Map`, `Frame` and
//     `IsTheaterShape` are plain globals.
//   * `CCINIClass`: entry table registered by the harness; `Entry_Count`/
//     `Get_Entry`/`Get_TerrainType` read it, `Clear`/`Put_TerrainType`
//     record into the log the differential compares.
//   * Coordinate helpers keep the shipped forms: `XY_Coord`/`Coord_X/Y`
//     (`FUNCTION.H`), `Coord_Cell` (`COORD.CPP:69-77` over the 7-bit
//     CELL_COMPOSITE), `Cell_X`/`Cell_Y` (`INLINE.H:336-360`), `Coord_Add`
//     (`FUNCTION.H:753`).
//
// Widths are the shipped Win32 ones: CELL i16, COORDINATE u32, TARGET u32,
// TerrainType/WarheadType/SpeedType/FacingType signed char, DirType int
// (the shipped RA enum carries no underlying type), Strength i16.
#ifndef TERRAINSTUB_H
#define TERRAINSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <assert.h>

#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)
#define REFRESH_EOL 32767
#define TARGET_MANTISSA 24
#define KIND_TERRAIN 5

typedef int16_t CELL;
typedef uint32_t COORDINATE;
typedef uint32_t TARGET;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL,
	RTTI_ABSTRACTTYPE,
	RTTI_CELL=31
} RTTIType;

/* `DEFINES.H` TerrainType (Tiberian Dawn), verbatim. */
typedef enum TerrainType : char {
	TERRAIN_NONE=-1,
	TERRAIN_TREE1,
	TERRAIN_TREE2,
	TERRAIN_TREE3,
	TERRAIN_TREE4,
	TERRAIN_TREE5,
	TERRAIN_TREE6,
	TERRAIN_TREE7,
	TERRAIN_TREE8,
	TERRAIN_TREE9,
	TERRAIN_TREE10,
	TERRAIN_TREE11,
	TERRAIN_TREE12,
	TERRAIN_TREE13,
	TERRAIN_TREE14,
	TERRAIN_TREE15,
	TERRAIN_TREE16,
	TERRAIN_TREE17,
	TERRAIN_TREE18,
	TERRAIN_BLOSSOMTREE1,
	TERRAIN_BLOSSOMTREE2,
	TERRAIN_CLUMP1,
	TERRAIN_CLUMP2,
	TERRAIN_CLUMP3,
	TERRAIN_CLUMP4,
	TERRAIN_CLUMP5,
	TERRAIN_ROCK1,
	TERRAIN_ROCK2,
	TERRAIN_ROCK3,
	TERRAIN_ROCK4,
	TERRAIN_ROCK5,
	TERRAIN_ROCK6,
	TERRAIN_ROCK7,
	TERRAIN_COUNT,
	TERRAIN_FIRST=0
} TerrainType;

typedef enum WarheadType : char {
	WARHEAD_NONE=-1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_LASER,
	WARHEAD_PB,
	WARHEAD_FIST,
	WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_SPORE,
	WARHEAD_HEADBUTT,
	WARHEAD_FEEDME,
	WARHEAD_COUNT
} WarheadType;

typedef enum ResultType : unsigned char {
	RESULT_NONE,
	RESULT_LIGHT,
	RESULT_HALF,
	RESULT_MAJOR,
	RESULT_DESTROYED
} ResultType;

typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,
	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

typedef enum SpeedType : char {
	SPEED_NONE=-1,
	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,
	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_CHANGE_REDRAW,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

typedef enum DirType {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,
	DIR_SW_X2=(5<<5)-16,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;

typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1=0,
	ANIM_SMOKE_M=51,
	ANIM_BURN_MED=53,
	ANIM_BURN_BIG=54
} AnimType;

typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR
} WindowNumberType;

typedef enum ShapeFlags_Type : unsigned short {
	SHAPE_NORMAL 			= 0x0000,
	SHAPE_HORZ_REV 		= 0x0001,
	SHAPE_VERT_REV 		= 0x0002,
	SHAPE_SCALING 			= 0x0004,
	SHAPE_VIEWPORT_REL 	= 0x0010,
	SHAPE_WIN_REL 			= 0x0010,
	SHAPE_CENTER 			= 0x0020,
	SHAPE_BOTTOM			= 0x0040,
	SHAPE_FADING 			= 0x0100,
	SHAPE_PREDATOR 		= 0x0200,
	SHAPE_COMPACT 			= 0x0400,
	SHAPE_PRIORITY 		= 0x0800,
	SHAPE_GHOST				= 0x1000,
	SHAPE_SHADOW			= 0x2000,
	SHAPE_PARTIAL  		= 0x4000,
	SHAPE_COLOR 			= 0x8000
} ShapeFlags_Type;

inline ShapeFlags_Type operator|(ShapeFlags_Type a, ShapeFlags_Type b)
{
	return static_cast<ShapeFlags_Type>(static_cast<int>(a) | static_cast<int>(b));
}

#define MZONE_NORMAL 0
#define MZONE_CRUSHER 1
#define MZONE_DESTROYER 2
#define MZONE_WATER 3
#define MZONEF_NORMAL (1<<MZONE_NORMAL)
#define MZONEF_CRUSHER (1<<MZONE_CRUSHER)
#define MZONEF_DESTROYER (1<<MZONE_DESTROYER)
#define MZONEF_WATER (1<<MZONE_WATER)

/* Stub globals (`terrainstub.cpp` defines; the Rust side mirrors). */
extern bool GameActive;
extern bool Debug_Map;
extern bool IsTheaterShape;
extern cnc_long Frame;

inline COORDINATE XY_Coord(int x, int y)
{
	return (COORDINATE)(((uint32_t)(uint16_t)(y) << 16) | (uint32_t)(uint16_t)(x));
}
inline int Coord_X(COORDINATE coord) { return (int16_t)(coord & 0xFFFFu); }
inline int Coord_Y(COORDINATE coord) { return (int16_t)((coord >> 16) & 0xFFFFu); }
inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2)
{
	return (COORDINATE)(((uint32_t)(uint16_t)(Coord_X(coord1) + Coord_X(coord2)))
		| ((uint32_t)(uint16_t)(Coord_Y(coord1) + Coord_Y(coord2)) << 16));
}
inline CELL Coord_Cell(COORDINATE coord)
{
	int xcell = ((uint16_t)Coord_X(coord) >> 8) & 0x7F;
	int ycell = ((uint16_t)Coord_Y(coord) >> 8) & 0x7F;
	return (CELL)(xcell | (ycell << 7));
}
inline int Cell_X(CELL cell) { return ((uint16_t)cell) & 0x7F; }
inline int Cell_Y(CELL cell) { return (((uint16_t)cell) >> 7) & 0x7F; }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x7F) | ((y & 0x7F) << 7)); }
inline COORDINATE Cell_Coord(CELL cell)
{
	return XY_Coord(Cell_X(cell) << 8, Cell_Y(cell) << 8);
}

/* Fixture hooks supplied by `terrainstub.cpp`. */
COORDINATE As_Coord(TARGET target);
inline CELL As_Cell(TARGET target) { return Coord_Cell(As_Coord(target)); }
inline TARGET Build_Target(int kind, int value)
{
	return (TARGET)(((unsigned)kind << TARGET_MANTISSA) | (unsigned)value);
}

class NoInitClass {
};

class TechnoClass {
};

typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

class ObjectTypeClass {
	public:
		virtual ~ObjectTypeClass(void) {}
};

class TerrainTypeClass : public ObjectTypeClass {
	public:
		TerrainType Type;
		COORDINATE CenterBase;
		int Theater;
		unsigned IsWaterBased;
		unsigned IsImmune;
		ArmorType Armor;
		unsigned short MaxStrength;
		unsigned IsFlammable;
		unsigned IsTransformable;
		char IniName[32];
		void const * ImageData;
		void const * RadarData;
		void const * Get_Image_Data(void) const { return ImageData; }
		void const * Get_Radar_Data(void) const { return RadarData; }
		static TerrainTypeClass const & As_Reference(TerrainType type);
		static TerrainType From_Name(char const * name);
		short const * Overlap_List(void) const;
		short const * Occupy_List(void) const;
};

class TriggerClass {
	public:
		char Name[32];
		int AttachCount;
		char const * Get_Name(void) const { return Name; }
		static TriggerClass * As_Pointer(char const * name);
};

class TerrainTypeTable {
	public:
		TerrainTypeClass const * Ptr(int index);
};

extern TerrainTypeTable TerrainTypes;

class TerrainClass;

class StageClass {
	public:
		unsigned Stage;
		int Rate;
		cnc_long TimerStarted;
		cnc_long TimerDelay;

		StageClass(void) : Stage(0), Rate(0), TimerStarted(Frame), TimerDelay(0) {}
		int Fetch_Stage(void) const { return (int)Stage; }
		int Fetch_Rate(void) const { return Rate; }
		void Set_Stage(int stage) { Stage = (unsigned)stage; }
		void Set_Rate(int rate) {
			TimerStarted = Frame;
			TimerDelay = rate;
			Rate = rate;
		}
		cnc_long Timer_Time(void) const {
			cnc_long remain = TimerDelay - (Frame - TimerStarted);
			if (remain < 0) remain = 0;
			return remain;
		}
		bool Graphic_Logic(void) {
			if (Timer_Time() == 0 && Rate != 0) {
				Stage++;
				TimerStarted = Frame;
				TimerDelay = Rate;
				return true;
			}
			return false;
		}
};

class AbstractClass {
	public:
		void * _pad[2];
};

class ObjectClass : public StageClass {
	public:
		int ID;
		RTTIType RTTI;
		unsigned IsActive;
		unsigned IsInLimbo;
		COORDINATE Coord;
		short Strength;
		int Height;
		TriggerClass * Trigger;

		ObjectClass(void);
		ObjectClass(RTTIType rtti, int id);
		ObjectClass(NoInitClass const & x);
		virtual ~ObjectClass(void) {}

		void Set_Active(void) { IsActive = 1; }
		TARGET As_Target(void) const { return Build_Target((int)RTTI, ID); }
		operator RTTIType(void) const { return RTTI; }

		bool Mark(MarkType mark);
		bool Limbo(void);
		bool Unlimbo(COORDINATE coord, DirType dir);
		void AI(void);
		void Detach_All(void);
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source);
		void const * Get_Image_Data(void) const;
		bool Is_Selected_By_Player(void) const;
		short const * Overlap_List(bool refresh = false) const;
		short const * Occupy_List(void) const;
		virtual COORDINATE Sort_Y(void) const { return Coord; }
		virtual COORDINATE Center_Coord(void) const { return Coord; }
};

inline ObjectClass::ObjectClass(RTTIType rtti, int id) : StageClass()
{
	ID = id;
	RTTI = rtti;
	IsInLimbo = 1;
	Coord = 0xFFFFFFFFu;
	Strength = 255;
	Height = 0;
}

inline ObjectClass::ObjectClass(NoInitClass const & x) : StageClass()
{
	(void)x;
	ID = 0;
	RTTI = RTTI_NONE;
	IsActive = 0;
	IsInLimbo = 0;
	Coord = 0;
	Strength = 0;
	Height = 0;
	Stage = 0;
	Rate = 0;
	TimerStarted = Frame;
	TimerDelay = 0;
}

inline ObjectClass::ObjectClass(void) : StageClass()
{
	ID = 0;
	RTTI = RTTI_NONE;
	IsInLimbo = 1;
	Coord = 0xFFFFFFFFu;
	Strength = 255;
	Height = 0;
	Trigger = NULL;
	Stage = 0;
	Rate = 0;
	TimerStarted = Frame;
	TimerDelay = 0;
}

class CellClass {
	public:
		struct OccupyFlags {
			bool Monolith;
		};
		struct FlagStruct {
			OccupyFlags Occupy;
		};
		FlagStruct Flag;
		bool Is_Clear_To_Build(void);
		bool Is_Clear_To_Build(SpeedType speed);
		bool Is_Generally_Clear(void);
		void Spread_Tiberium(bool flag);
};

CellClass & CNC_Terrain_Map_Cell(CELL cell);

class MapClass {
	public:
		int Theater;
		unsigned char FadingLight[256];
		unsigned char UnitShadow[256];
		CellClass & operator[](CELL cell) { return CNC_Terrain_Map_Cell(cell); }
		void Pick_Up(CELL cell, ObjectClass * object);
		void Place_Down(CELL cell, ObjectClass * object);
		void Refresh_Cells(CELL cell, short const * list);
		void Zone_Reset(int flags);
};

extern MapClass Map;

struct RuleStub {
	cnc_long GrowthRate;
};
extern RuleStub Rule;

struct ScenStub {
	int Theater;
};
extern ScenStub Scen;

class AnimClass {
	public:
		int Type;
		COORDINATE Coord;
		int Duration;
		AnimClass(AnimType type, COORDINATE coord);
		AnimClass(AnimType type, COORDINATE coord, int duration);
		void Attach_To(TerrainClass * terrain);
};

void Shorten_Attached_Anims(TerrainClass * terrain);
void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata);
unsigned short Get_Build_Frame_Count(void const * dataptr);

class TerrainPool {
	public:
		int ID(TerrainClass const * ptr);
		void * Allocate(void);
		void Free(TerrainClass * ptr);
		void Free_All(void);
		int Count(void);
		TerrainClass * Ptr(int index);
};

extern TerrainPool Terrains;


struct OptionsStub {
	int Normalize_Delay(int delay);
};
extern OptionsStub Options;
extern cnc_long ShapeBufferSize;

int Random(void);
int IRandom(int minval, int maxval);
inline int Random_Picky(int a, int b, char * sfile, int line) { (void)sfile; (void)line; return IRandom(a, b); }
void Explosion_Damage(COORDINATE coord, unsigned strength, TechnoClass * source, WarheadType warhead);
char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile);

#endif
