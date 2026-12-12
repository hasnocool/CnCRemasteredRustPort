#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for REDALERT/VORTEX.CPP (cnc_vortex): the reached
// slice of the object model -- coordinate helpers (INLINE.H
// formulas), the Map/Cell/Object tables, GraphicBuffer/ViewPort
// recorders, Palette/RGB fading math, CCFileClass remap staging,
// MFCD/template/smudge/overlay recorders, and the Straw/Pipe byte
// stores Load/Save run over. vortexstub.cpp is translated with the
// unit; lib.rs mirrors the record accessors.
#ifndef VORTEXSTUB_H
#define VORTEXSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef MAX
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#endif

typedef cnc_long TARGET;
typedef cnc_long COORDINATE;
typedef signed short LEPTON;
typedef signed short CELL;

#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define WINDOWX 0
#define WINDOWY 1
#define WINDOWWIDTH 2
#define WINDOWHEIGHT 3
#define WINDOW_MAIN 0
#define WINDOW_TACTICAL 2
#define SHAPE_CENTER 0x0001
#define SHAPE_WIN_REL 0x0002
#define SHAPE_GHOST 0x0004
#define SHAPE_FADING 0x0008
#define CYCLE_COLOR_START (6 * 16)
#define CYCLE_COLOR_COUNT 7
#define CC_PULSE_COLOR 255
#define CC_EMBER_COLOR (CYCLE_COLOR_START + CYCLE_COLOR_COUNT)
#define VOC_TESLA_ZAP 42
#define WARHEAD_TESLA 3
#define REMAP_NORMAL 0
#define TEMPLATE_NONE 255
#define TEMPLATE_CLEAR1 254
#define SMUDGE_NONE (-1)
#define OVERLAY_NONE (-1)
#define TARGET_NONE 0

inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return (COORDINATE)(((cnc_long)(unsigned short)y << 16) | (unsigned short)x);
}
inline LEPTON Coord_X(COORDINATE coord) { return (LEPTON)(short)(coord & 0xFFFF); }
inline LEPTON Coord_Y(COORDINATE coord) { return (LEPTON)(short)((coord >> 16) & 0xFFFF); }
inline int Lepton_To_Pixel(LEPTON lepton)
{
	return (((int)(signed short)lepton * ICON_PIXEL_W) + (256 / 2) - ((lepton < 0) ? (256 - 1) : 0)) / 256;
}
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return (LEPTON)(((pixel * 256) + (ICON_PIXEL_W / 2) - ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}
inline CELL Coord_XCell(COORDINATE coord) { return (CELL)(Coord_X(coord) / CELL_LEPTON_W); }
inline CELL Coord_YCell(COORDINATE coord) { return (CELL)(Coord_Y(coord) / CELL_LEPTON_H); }
inline COORDINATE Coord_Fraction(COORDINATE coord)
{
	return XY_Coord((LEPTON)(Coord_X(coord) & 0xFF), (LEPTON)(Coord_Y(coord) & 0xFF));
}
inline CELL XY_Cell(int x, int y)
{
	if (x < 0 || y < 0 || x >= MAP_CELL_W || y >= MAP_CELL_H) return -1;
	return (CELL)((y << 7) | x);
}
int Distance(COORDINATE coord1, COORDINATE coord2);

typedef enum TheaterType : char {
	THEATER_NONE = -1, THEATER_DESERT = 0, THEATER_JUNGLE, THEATER_TEMPERATE,
	THEATER_WINTER, THEATER_SNOW, THEATER_INTERIOR, THEATER_COUNT, THEATER_FIRST = 0
} TheaterType;

typedef enum LayerType : char {
	LAYER_NONE = -1, LAYER_SURFACE, LAYER_GROUND, LAYER_AIR, LAYER_TOP,
	LAYER_COUNT, LAYER_FIRST = 0
} LayerType;

typedef enum StructType : char {
	STRUCT_NONE = -1,
	STRUCT_ADVANCED_TECH, STRUCT_IRON_CURTAIN, STRUCT_WEAP, STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX, STRUCT_CAMOPILLBOX, STRUCT_RADAR, STRUCT_GAP, STRUCT_TURRET,
	STRUCT_AAGUN, STRUCT_FLAME_TURRET, STRUCT_CONST, STRUCT_REFINERY,
	STRUCT_STORAGE, STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER,
	STRUCT_ADVANCED_POWER, STRUCT_SOVIET_TECH, STRUCT_HOSPITAL, STRUCT_BARRACKS,
	STRUCT_TENT, STRUCT_KENNEL, STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_MISSION,
	STRUCT_SHIP_YARD, STRUCT_SUB_PEN, STRUCT_MSLO, STRUCT_TESLA, STRUCT_COUNT,
	STRUCT_FIRST = 0
} StructType;

typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND, HOUSE_UKRAINE,
	HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD, HOUSE_BAD,
	HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3,
	HOUSE_MULTI4, HOUSE_COUNT, HOUSE_FIRST = 0
} HousesType;

class NoInitClass {};

class Pipe {
	public:
		Pipe(void);
		int Put(void const * source, int size);
		unsigned char Buffer[65536];
		int Length;
};
class Straw {
	public:
		Straw(void);
		int Get(void * dest, int size);
		unsigned char Buffer[65536];
		int Length;
		int Pos;
};

template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : Count_(0) { for (int i = 0; i < 64; i++) Items[i] = (T)0; }
		int Count(void) const { return Count_; }
		void Add(T item) { if (Count_ < 64) Items[Count_++] = item; }
		T & operator[](int index) { return Items[index]; }
		T const & operator[](int index) const { return Items[index]; }
		T Items[64];
		int Count_;
};

class RGBClass {
	public:
		unsigned char R;
		unsigned char G;
		unsigned char B;
		RGBClass(void) : R(0), G(0), B(0) {}
		RGBClass(unsigned char r, unsigned char g, unsigned char b) : R(r), G(g), B(b) {}
		void Adjust(int frac, RGBClass const & target);
		int Difference(RGBClass const & other) const;
};

class PaletteClass {
	public:
		enum { COLOR_COUNT = 256 };
		RGBClass Colors[256];
		PaletteClass(void) { memset(Colors, 0, sizeof(Colors)); }
		RGBClass & operator[](int index) { return Colors[index]; }
		RGBClass const & operator[](int index) const { return Colors[index]; }
		void Set(void);
};
extern PaletteClass GamePalette;

class GraphicBufferClass;
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height);
		bool Lock(void);
		void Unlock(void);
		unsigned char * Get_Offset(void);
		int Get_Width(void) const { return Width; }
		int Get_Height(void) const { return Height; }
		int Get_XAdd(void) const { return 0; }
		int Get_Pitch(void) const { return 0; }
		int Get_YPos(void) const { return Y; }
		GraphicBufferClass * Get_Graphic_Buffer(void) { return Buffer; }
		GraphicBufferClass * Buffer;
		int X;
		int Y;
		int Width;
		int Height;
};

class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int width, int height, void *data);
		int Get_Width(void) const { return Width; }
		int Get_Height(void) const { return Height; }
		unsigned char * Get_Offset(void) { return Data; }
		unsigned char const * Get_Offset(void) const { return Data; }
		int Get_XAdd(void) const { return 0; }
		int Get_Pitch(void) const { return 0; }
		int Get_YPos(void) const { return Y; }
		GraphicBufferClass * Get_Graphic_Buffer(void) { return this; }
		void Draw_Stamp(void const *data, int icon, int x, int y, void *remap, int window);
		void Blit(class GraphicViewPortClass &source, int sx, int sy, int dx, int dy, int w, int h, bool transparent);
		unsigned char Data[65536];
};


extern GraphicViewPortClass * LogicPage;
GraphicBufferClass * Set_Logic_Page(GraphicBufferClass *page);
GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass *page);

class BufferClass {
	public:
		BufferClass(int size);
		unsigned char * Get_Buffer(void) { return Data; }
		void To_Page(int x, int y, int width, int height, GraphicViewPortClass &page);
		unsigned char Data[65536];
		int Size;
};

class CCFileClass {
	public:
		CCFileClass(char const *filename);
		CCFileClass(void);
		bool Is_Available(void);
		cnc_long Read(void *buffer, cnc_long size);
		cnc_long Write(void const *buffer, cnc_long size);
		char FileName[256];
};

class MFCD {
	public:
		static void const * Retrieve(char const *filename);
};

class TemplateTypeClass {
	public:
		void const * Get_Image_Data(void) const;
		static TemplateTypeClass const & As_Reference(int type);
		int TypeId;
		TemplateTypeClass(void) : TypeId(0) {}
};
class SmudgeTypeClass {
	public:
		void Draw_It(int x, int y, int data) const;
		static SmudgeTypeClass const & As_Reference(int type);
		int TypeId;
		SmudgeTypeClass(void) : TypeId(0) {}
};
class OverlayTypeClass {
	public:
		bool IsTheater;
		void const * Get_Image_Data(void) const;
		static OverlayTypeClass const & As_Reference(int type);
		int TypeId;
		OverlayTypeClass(void) : IsTheater(false), TypeId(0) {}
};

extern bool IsTheaterShape;
void CC_Draw_Shape(void const *data, int frame, int x, int y, int window, int flags, void const *remap, int shadow);

class DisplayClass {
	public:
		static int UnitShadow;
};

class CellClass {
	public:
		int TType;
		unsigned char TIcon;
		int Smudge;
		unsigned char SmudgeData;
		int Overlay;
		unsigned char OverlayData;
		bool IsFlagged;
		HousesType Owner;
		CellClass(void)
			: TType(TEMPLATE_NONE), TIcon(0), Smudge(SMUDGE_NONE), SmudgeData(0),
			  Overlay(OVERLAY_NONE), OverlayData(0), IsFlagged(false), Owner(HOUSE_NONE) {}
		int Clear_Icon(void) const;
		void Redraw_Objects(void);
};

class ObjectClass {
	public:
		bool IsActive;
		bool IsTechnoFlag;
		int Strength;
		COORDINATE CenterCoord;
		TARGET TargetValue;
		ObjectClass(void) : IsActive(true), IsTechnoFlag(false), Strength(0), CenterCoord(0), TargetValue(0) {}
		bool Is_Techno(void) const { return IsTechnoFlag; }
		COORDINATE Center_Coord(void) const { return CenterCoord; }
		TARGET As_Target(void) const { return TargetValue; }
		void Take_Damage(int damage, int distance, int warhead, void *attacker, int force);
};

class TechnoClass : public ObjectClass {
	public:
		COORDINATE Coord;
		TechnoClass(void) : Coord(0) {}
		void Electric_Zap(TARGET target, int distance, int window, COORDINATE from, unsigned char *remap);
};

class BuildingClass : public TechnoClass {
	public:
		BuildingClass(int type, HousesType house);
		int TypeId;
		HousesType HouseId;
};

TARGET As_Target(COORDINATE coord);
ObjectClass * As_Object(TARGET target);
bool Target_Legal(TARGET target);
void Sound_Effect(int sound, COORDINATE coord);
int Random_Pick(int min, int max);

class HouseClass {
	public:
		void * Remap_Table(bool disc, int type);
		static HouseClass * As_Pointer(HousesType house);
};
extern HouseClass * PlayerPtr;

class MapClass {
	public:
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		int TacLeptonWidth;
		int TacLeptonHeight;
		CellClass Cells[MAP_CELL_TOTAL];
		DynamicVectorClass<ObjectClass *> Layer[5];
		MapClass(void) : MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TacLeptonWidth(0), TacLeptonHeight(0) {}
		CellClass & operator[](int cell) { return Cells[cell]; }
		CellClass const & operator[](int cell) const { return Cells[cell]; }
		void Coord_To_Pixel(COORDINATE coord, int &x, int &y);
		void Flag_To_Redraw(bool redraw);
};
extern MapClass Map;
extern int WindowList[16][4];
extern int Frame;

struct VortexStubRecord {
	int RandomCalls;
	int RandomValue;
	int FrameValue;
	int DrawStampCalls;
	int BlitCalls;
	int LastBlitSX;
	int LastBlitSY;
	int LastBlitDX;
	int LastBlitDY;
	int LastBlitW;
	int LastBlitH;
	int ToPageCalls;
	int FillRectCalls;
	int ClipTextCalls;
	int LockCalls;
	int MFCDCalls;
	int MFCDPresent;
	int TemplateImagePresent;
	int OverlayImagePresent;
	int CCDrawShapeCalls;
	int LastShapeFrame;
	int SmudgeDrawCalls;
	int RedrawObjectsCalls;
	int ClearIconValue;
	int TakeDamageCalls;
	int LastDamage;
	int LastDamageDist;
	int ElectricZapCalls;
	int SoundCalls;
	int LastSound;
	int LastSoundCoord;
	cnc_long LutFill[64];
	int LutFillLen;
	int FileReadCalls;
	int FileWriteCalls;
	int FileAvailable;
	unsigned char FileFill[4096];
	int FileFillLen;
	int FlagRedrawCalls;
};

extern "C" {
VortexStubRecord *CNC_VORTEX_Record_Get(void);
void CNC_VORTEX_Record_Reset(void);
void CNC_VORTEX_Random_Set(int value);
void CNC_VORTEX_Frame_Set(int value);
void CNC_VORTEX_MFCD_Set(int present);
void CNC_VORTEX_TemplateImage_Set(int present);
void CNC_VORTEX_File_Set(int available, unsigned char const *fill, int fill_len);
void CNC_VORTEX_ClearIcon_Set(int value);
}

#endif
