// The closure `TIBERIANDAWN/ODATA.CPP` needs from the object model.
//
// Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/ODATA.CPP`: 642 own live lines and the `*Class` set
// `['HouseClass', 'MixFileClass', 'ObjectClass', 'ObjectTypeClass',
// 'OverlayClass', 'OverlayTypeClass']`.
//
// `OverlayTypeClass` is the module. `AbstractTypeClass` and
// `ObjectTypeClass` are its foreign bases, carried with the shipped
// constructor bodies (`ABSTRACT.CPP:96-102`, `OBJECT.CPP:113-135`).
// `MixFileClass::Retrieve` is the archive seam, recorded rather than read.
// `ObjectClass`/`OverlayClass` are the concrete object the two factory
// methods allocate; the constructor is a recorder, because the shipped
// `OverlayClass` body lives in `OVERLAY.CPP`, not this unit.
// `Theaters`, `Map`, `Get_Radar_Icon`, `CC_Draw_Shape`, `IsTheaterShape`,
// `_makepath` and `stricmp` are the remaining reached collaborators.
#ifndef ODataSTUB_TD_H
#define ODataSTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#define _MAX_FNAME 256
#define _MAX_EXT 256

/* `DEFINES.H:279`, `:1648-1649`. */
#define REFRESH_EOL 32767
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `DISPLAY.H:42-47`. */
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24

/* `WIN32LIB/SHAPE.H:67-86`. */
typedef enum ShapeFlags_Type {
	SHAPE_NORMAL = 0x0000,
	SHAPE_WIN_REL = 0x0010,
	SHAPE_CENTER = 0x0020,
	SHAPE_GHOST = 0x1000
} ShapeFlags_Type;

inline ShapeFlags_Type operator|(ShapeFlags_Type a, ShapeFlags_Type b)
{
	return (ShapeFlags_Type)((int)a | (int)b);
}

/* `DEFINES.H:2055-2064`. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_TACTICAL,
	WINDOW_LAST
} WindowNumberType;

/* `DEFINES.H:655-680`, narrowed to the sentinel the signatures name. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_FIRST=0
} HousesType;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,

	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_CONCRETE,			// Concrete.
	OVERLAY_SANDBAG_WALL,	// Piled sandbags.
	OVERLAY_CYCLONE_WALL,	// Chain-link fence.
	OVERLAY_BRICK_WALL,		// Solid concrete wall.
	OVERLAY_BARBWIRE_WALL,	// Barbed-wire wall.
	OVERLAY_WOOD_WALL,		// Wooden fence.
	OVERLAY_TIBERIUM1,		// Tiberium patch.
	OVERLAY_TIBERIUM2,		// Tiberium patch.
	OVERLAY_TIBERIUM3,		// Tiberium patch.
	OVERLAY_TIBERIUM4,		// Tiberium patch.
	OVERLAY_TIBERIUM5,		// Tiberium patch.
	OVERLAY_TIBERIUM6,		// Tiberium patch.
	OVERLAY_TIBERIUM7,		// Tiberium patch.
	OVERLAY_TIBERIUM8,		// Tiberium patch.
	OVERLAY_TIBERIUM9,		// Tiberium patch.
	OVERLAY_TIBERIUM10,		// Tiberium patch.
	OVERLAY_TIBERIUM11,		// Tiberium patch.
	OVERLAY_TIBERIUM12,		// Tiberium patch.
	OVERLAY_ROAD,				// Road/concrete piece.
	OVERLAY_SQUISH,			// Squish mark for overran infantry.
	OVERLAY_V12,				// Haystacks
	OVERLAY_V13,				// Haystack
	OVERLAY_V14,				// Wheat field
	OVERLAY_V15,				// Fallow field
	OVERLAY_V16,				//	Corn field
	OVERLAY_V17,				// Celery field
	OVERLAY_V18,				// Potato field
	OVERLAY_FLAG_SPOT,		// Flag start location.
	OVERLAY_WOOD_CRATE,		// Wooden goodie crate.
	OVERLAY_STEEL_CRATE,		//	Steel goodie crate.

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,	// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,	// Vulnerable to HE and AP.

	ARMOR_COUNT
} ArmorType;

typedef enum LandType : unsigned char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.

	LAND_COUNT
} LandType;

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;


/* `CONQUER.H:82-85,145-151,179-186,254-256`. */
#define TXT_CONCRETE 163
#define TXT_SANDBAG_WALL 166
#define TXT_CYCLONE_WALL 167
#define TXT_BRICK_WALL 168
#define TXT_BARBWIRE_WALL 169
#define TXT_WOOD_WALL 170
#define TXT_TIBERIUM 66
#define TXT_SQUISH 69
#define TXT_CIV12 129
#define TXT_CIV13 130
#define TXT_CIV14 131
#define TXT_CIV15 132
#define TXT_CIV16 133
#define TXT_CIV17 134
#define TXT_CIV18 135
#define TXT_WOOD_CRATE 239
#define TXT_STEEL_CRATE 238
#define TXT_FLAG_SPOT 240

/* `CONST.CPP:282-287`'s `Theaters`; `TheaterDataType` is `DEFINES.H:2007-2011`. */
typedef struct {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

extern TheaterDataType const Theaters[THEATER_COUNT];

/* `TYPE.H:232-270`'s `AbstractTypeClass`, with the shipped constructor body
** from `ABSTRACT.CPP:96-102`. */
class AbstractTypeClass
{
	public:
		char IniName[9];
		int Name;

		AbstractTypeClass(int name, char const * ini)
		{
			Name = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name_Of(void) const {return(IniName);}
};

/* `TYPE.H:272-365`'s `ObjectTypeClass`, with the shipped constructor body
** from `OBJECT.CPP:113-135` and the virtuals the unit never dispatches
** dropped. */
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

		ObjectTypeClass(bool is_sentient,
							bool is_flammable,
							bool is_crushable,
							bool is_stealthy,
							bool is_selectable,
							bool is_legal_target,
							bool is_insignificant,
							bool is_immune,
							int name,
							char const * ini,
							ArmorType armor,
							unsigned short strength) :
			AbstractTypeClass(name, ini)
		{
			IsSentient = is_sentient;
			IsFlammable = is_flammable;
			IsCrushable = is_crushable;
			IsStealthy = is_stealthy;
			IsSelectable = is_selectable;
			IsLegalTarget = is_legal_target;
			IsInsignificant = is_insignificant;
			IsImmune = is_immune;
			Armor = armor;
			MaxStrength = strength;
			ImageData = NULL;
		};

		void const * Get_Image_Data(void) const {return(ImageData);};
		void const * Get_Radar_Data(void) const {return(RadarIcon);};
};

class ObjectClass;
class HouseClass;

/* `TYPE.H:1832-1922`'s `OverlayTypeClass`, byte for byte apart from the
** dropped virtuals. The unit defines every out-of-line member. */
class OverlayTypeClass : public ObjectTypeClass
{
	public:
		OverlayType Type;
		int FullName;
		LandType Land;
		int DamageLevels;
		int DamagePoints;

		unsigned IsTheater:1;
		unsigned IsWall:1;
		unsigned IsHigh:1;
		unsigned IsTiberium:1;
		unsigned IsWooden:1;
		unsigned IsCrate:1;
		unsigned IsRadarVisible:1;

		OverlayTypeClass(
			OverlayType iconset,
			char const * ininame,
			int fullname,
			LandType ground,
			int damagelevels,
			int damagepoints,
			bool isradarinvisible,
			bool iswooden,
			bool istarget,
			bool iscrushable,
			bool istiberium,
			bool high,
			bool theater,
			bool iswall,
			bool iscrate);

		static OverlayType From_Name(char const * name);
		static OverlayTypeClass const & As_Reference(OverlayType type) {
			return(*Pointers[type]);
		};
		static void Init(TheaterType);
		static void One_Time(void);
		static void Prep_For_Add(void);

		COORDINATE Coord_Fixup(COORDINATE coord) const {return(coord & 0xFF00FF00L);};
		bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		void Draw_It(int x, int y, int data) const;
		unsigned char * Radar_Icon(int data) const;

	private:
		static OverlayTypeClass const * const Pointers[OVERLAY_COUNT];
};

/* `OBJECT.H:55-...` and `OVERLAY.H:46-...`: the concrete object the two
** factory methods allocate. The shipped constructor lives in
** `OVERLAY.CPP`, not this unit, so this stand-in records the arguments. */
class ObjectClass {
	public:
		ObjectClass(void) {};
};

class OverlayClass : public ObjectClass {
	public:
		OverlayType Type;
		CELL Cell;

		OverlayClass(OverlayType type, CELL pos=-1, HousesType house=HOUSE_NONE);
};

/* `EXTERNS.H:349,387` and `GLOBALS.CPP`. */
extern TheaterType LastTheater;
extern bool IsTheaterShape;

/* `MAP.H:41-...`, narrowed to the fields `Draw_It` reads. */
class MapClass {
	public:
		MapClass(void) : TacPixelX(0), TacPixelY(0) {};
		int TacPixelX;
		int TacPixelY;
		unsigned char UnitShadow[256];
};

extern MapClass Map;

/* `FUNCTION.H:359`, `:360`. */
void const * Get_Radar_Icon(void const * shapefile, int shapenum, int frames,
	int zoomfactor);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata=0,
	void const * ghostdata=0);

/* `MIXFILE.H:41-56`'s static `Retrieve`, recorded. */
class MixFileClass {
	public:
		static void const * Retrieve(char const * filename);
};

/* MSVC's `<stdlib.h>` path helper. */
void _makepath(char * buffer, char const * drive, char const * dir,
	char const * fname, char const * ext);

/* The MSVC CRT `char` case-insensitive compare. */
int stricmp(char const * a, char const * b);

/* The observable record, shared with the differential harness. */
struct CNC_Overlay_Record {
	int RetrieveCalls;
	char RetrieveName[128];
	char RetrieveNames[32][128];
	int RadarIconCalls;
	int RadarShape;
	int RadarFrame;
	int RadarFrames;
	int RadarZoom;
	int DrawCalls;
	int DrawShape;
	int DrawFrame;
	int DrawX;
	int DrawY;
	int DrawFlags;
	int OverlayConstructed;
	int OverlayType;
	int OverlayCell;
};

extern "C" CNC_Overlay_Record const * CNC_Overlay_Record_Get(void);
extern "C" void CNC_Overlay_Record_Reset(void);

#endif
