#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/DLLInterfaceEditor.cpp` needs from the game
// core.
//
// The shipped TU includes the umbrella `function.h` plus `externs.h`,
// `DLLInterface.h`, `Gadget.h`, `defines.h`, `SidebarGlyphx.h` and
// `TEMPLATE.H`. Measured with `tools/measure_units.py --defines shipped`:
// **497 own live lines** reaching MapClass, CellClass, CCFileClass,
// MixFileClass, TemplateTypeClass, GraphicBufferClass/GraphicViewPortClass,
// the flat GamePalette byte array and the COM SAFEARRAY surface the editor
// host consumes.
//
// This stub supplies exactly the reached slice, flattened to recorders over
// scripted state (`Stub_*` globals the harness sets and reads on both
// sides), mirroring the RA twin's shape:
//
//   * the EXTERNS.H globals (ScenPlayer/GameToPlay/Scenario/ScenDir/
//     ScenarioName/ScenarioCRC/BuildLevel, the four palette pointers,
//     TheaterData/LowTheaterData/TheaterIcons, the movie-name buffers)
//     with shipped types;
//   * Map (One_Time_Editor/Read_INI(char*)/Read_Binary/Init_Clear counted
//     recorders, MapCellX/Y/Width/Height/Theater fields, lazy Cells via
//     Ensure_Cells) and CellClass with a scripted Get_Template_Info;
//   * TemplateTypeClass::As_Reference over one scripted instance,
//     CCFileClass (search-drive statics, Is_Available, scripted Read),
//     MixFileClass ctor/Cache/Free recorders with a ';'-joined Free log;
//   * Set_Scenario_Name/Set_Palette/Set_Shape_Buffer/
//     Read_Movies_From_Scenario_Ini recorders over scripted results;
//   * GraphicBufferClass/GraphicViewPortClass over a real zeroed pixel
//     buffer: Draw_Stamp fills it with a deterministic pattern of the icon
//     index so the texture-buffer palette expansion is comparable;
//   * the flat `unsigned char *GamePalette` (SCREEN.H), allocated lazily
//     by Stub_SetPaletteByte, and the placement `new(flags)` array form
//     (MEMFLAG.H operator new[](size, flags) over ::operator new[], with
//     MEM_CLEAR zero-fill) the TD Startup allocates its palettes through;
//   * the COM surface (SAFEARRAY/SAFEARRAYBOUND/SafeArrayCreate/
//     AccessData/UnaccessData, VT_UI1=17, VT_I4=3, HRESULT, SUCCEEDED) as
//     malloc-backed recorders with a scripted access failure, plus
//     editor_stricmp/editor_strnlen spelled in the stub TU.
//
// Shipped values pinned here (asserted by
// tools/prepare_dllinterfaceeditor_td.py): SHAPE_BUFFER_SIZE 131072 and
// REFRESH_EOL 32767 (DEFINES.H), MAP_MAX_CELL_WIDTH/HEIGHT 128
// (DLLInterface.h else-branch: the shipped TD defines carry no
// TIBERIAN_DAWN), HousesType/ScenarioPlayerType/ScenarioDirType/
// ScenarioVarType/GameType orders (DEFINES.H), TEMPLATE_COUNT 216 and
// TEMPLATE_NONE 255, WINDOW_CUSTOM 6 (TD order, no WINDOW_PARTIAL) and the
// WindowList indices (DEFINES.H / WIN32LIB/WW_WIN.H), CELL as signed short
// with the TD 6-bit XY_Cell/Cell_X/Cell_Y packing (FUNCTION.H), MEM_CLEAR
// 0x0002 / MEM_REAL 0x0004 (WIN32LIB/MEMFLAG.H), and
// _MAX_PATH/_MAX_FNAME/_MAX_EXT (MSVC stdlib.h).
#ifndef DLLINTERFACEEDITORSTUB_TD_H
#define DLLINTERFACEEDITORSTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define _MAX_PATH 260
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define SHAPE_BUFFER_SIZE 131072L
#define REFRESH_EOL 32767
#define MAP_MAX_CELL_WIDTH 128
#define MAP_MAX_CELL_HEIGHT 128

/* `DEFINES.H` HousesType, TD order. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_COUNT,
	HOUSE_FIRST = HOUSE_GOOD
} HousesType;

/* `DEFINES.H` ScenarioPlayerType, TD order. */
typedef enum ScenarioPlayerEnum : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_GDI,
	SCEN_PLAYER_NOD,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

/* `DEFINES.H` ScenarioDirType. */
typedef enum ScenarioDirEnum : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

/* `DEFINES.H` ScenarioVarType. */
typedef enum ScenarioVarEnum : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

/* `DEFINES.H` GameType, TD order. */
typedef enum GameEnum : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H` TemplateType bound (TD) and the 255 sentinel. */
typedef int TemplateType;
#define TEMPLATE_COUNT 216
#define TEMPLATE_NONE 255

/* `DEFINES.H` WindowNumberType, TD order (no WINDOW_PARTIAL). */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

/* `WIN32LIB/WW_WIN.H` WindowList second indices. */
enum WindowListIndex {
	WINDOWX = 0,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY
};
extern int WindowList[16][8];

/* `DEFINES.H` CELL; TD `FUNCTION.H` 6-bit packing. */
typedef short CELL;
CELL XY_Cell(int x, int y);
int Cell_X(CELL cell);
int Cell_Y(CELL cell);

/* MSVC string names, spelled in the stub TU. */
int editor_stricmp(const char *a, const char *b);
size_t editor_strnlen(const char *s, size_t maxlen);
#define stricmp editor_stricmp
#define strnlen editor_strnlen

/* `WIN32LIB/MEMFLAG.H` allocation flags + placement array new. */
typedef enum MemoryFlagType {
	MEM_NORMAL = 0x0000,
	MEM_NEW = 0x0001,
	MEM_CLEAR = 0x0002,
	MEM_REAL = 0x0004,
	MEM_TEMP = 0x0008,
	MEM_LOCK = 0x0010
} MemoryFlagType;
void *operator new[](std::size_t size, int flags);

/* `EXTERNS.H`/`SCREEN.H` globals the editor body touches. */
extern unsigned char *BlackPalette;
extern unsigned char *GamePalette;
extern unsigned char *OriginalPalette;
extern unsigned char *WhitePalette;
extern ScenarioPlayerType ScenPlayer;
extern GameType GameToPlay;
extern unsigned int Scenario;
extern ScenarioDirType ScenDir;
extern char ScenarioName[_MAX_FNAME + _MAX_EXT];
extern cnc_ulong ScenarioCRC;
extern int BuildLevel;
extern char IntroMovie[_MAX_FNAME + _MAX_EXT];
extern char ActionMovie[_MAX_FNAME + _MAX_EXT];
extern char BriefMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie[_MAX_FNAME + _MAX_EXT];
extern char LoseMovie[_MAX_FNAME + _MAX_EXT];
extern char MovieThemeName[_MAX_FNAME + _MAX_EXT];

/* COM surface the editor host consumes. */
typedef cnc_long HRESULT;
typedef struct tagSAFEARRAYBOUND {
	cnc_long lLbound;
	cnc_ulong cElements;
} SAFEARRAYBOUND;
typedef struct tagSAFEARRAY {
	unsigned short vt;
	unsigned int dims;
	cnc_ulong cElements;
	void *data;
} SAFEARRAY;
#define VT_UI1 17
#define VT_I4 3
#define SUCCEEDED(hr) ((hr) >= 0)
SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds);
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData);
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa);
extern int Stub_SafeArrayCreateCount;
extern int Stub_SafeArrayLastVT;
extern cnc_ulong Stub_SafeArrayLastElements;
extern int Stub_SafeArrayAccessCount;
extern int Stub_SafeArrayUnaccessCount;
extern int Stub_SafeArrayFailAccess;

/* `CCFILE.H` reached slice: search-drive statics, ctor, Is_Available, Read. */
class CCFileClass {
public:
	CCFileClass(char const *filename);
	CCFileClass(void);
	bool Is_Available(void);
	int Read(void *buffer, int size);
	static void Clear_Search_Drives(void);
	static void Reset_Raw_Path(void);
	static void Set_Search_Drives(char *path);
	char const *Filename;
};
extern int Stub_CCFileCtorCount;
extern char Stub_CCFileLastName[512];
extern int Stub_CCFileAvailable;
extern int Stub_CCFileIsAvailableCount;
extern int Stub_ClearSearchDrivesCount;
extern int Stub_ResetRawPathCount;
extern int Stub_SetSearchDrivesCount;
extern char Stub_SetSearchDrivesLast[512];
extern char Stub_FileReadData[4096];
extern int Stub_FileReadLen;
extern int Stub_FileReadCount;
extern int Stub_FileReadLastSize;
void Stub_SetFileReadData(const char *data, int len);

/* `MIXFILE.H` reached slice (TD non-template MixFileClass). */
class MixFileClass {
public:
	MixFileClass(char const *filename);
	static bool Free(char const *filename);
	static bool Cache(char const *filename);
	char const *Filename;
};
extern MixFileClass *TheaterData;
extern MixFileClass *LowTheaterData;
extern MixFileClass *TheaterIcons;
extern int Stub_MixFileCtorCount;
extern int Stub_MixFileCacheCount;
extern int Stub_MixFileFreeCount;
extern char Stub_MixFileLastCtor[64];
extern char Stub_MixFileFreeLog[4096];

/* `CELL.H` reached slice, scripted per cell. */
class CellClass {
public:
	int TType;
	bool Get_Template_Info(char *template_name, int &icon, void *&image_data);
	bool Stub_HasTemplateInfo;
	char Stub_TemplateName[16];
	int Stub_TemplateIcon;
	void *Stub_ImageData;
	CellClass(void);
};

/* `TEMPLATE.H` reached slice over one scripted instance. */
class TemplateTypeClass {
public:
	static TemplateTypeClass const &As_Reference(TemplateType index);
	void *Get_Image_Data(void) const;
	short const *Occupy_List(void) const;
	void *Stub_ImageData;
	short const *Stub_OccupyList;
};
extern TemplateTypeClass Stub_TemplateInstance;
extern int Stub_TemplateRefCount;
extern int Stub_TemplateLastIndex;

/* `MAP.H` reached slice. */
class MapClass {
public:
	MapClass(void);
	void One_Time_Editor(void);
	void Init_Clear(void);
	void Read_INI(char *ini);
	bool Read_Binary(char const *root, cnc_ulong *crc);
	CellClass &operator[](CELL cell);
	CellClass &operator[](int cell);
	CellClass *Ensure_Cells(void);
	int MapCellX;
	int MapCellY;
	int MapCellWidth;
	int MapCellHeight;
	int Theater;
	CellClass *Cells;
};
extern MapClass Map;
extern int Stub_MapOneTimeEditorCount;
extern int Stub_MapInitClearCount;
extern int Stub_MapReadINICount;
extern cnc_ulong Stub_MapReadINIChecksum;
extern int Stub_MapReadBinaryCount;
extern int Stub_MapReadBinaryOK;
extern cnc_ulong Stub_MapReadBinaryCRC;
extern char Stub_MapReadBinaryLastRoot[512];

/* Free-function recorders the TD body reaches. */
void Set_Scenario_Name(char *name, int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
extern int Stub_SetScenarioNameCount;
extern int Stub_SetScenarioNameLastScenario;
extern int Stub_SetScenarioNameLastPlayer;
extern int Stub_SetScenarioNameLastDir;
extern int Stub_SetScenarioNameLastVar;
extern char Stub_ScenarioNameScript[_MAX_FNAME + _MAX_EXT];

void Set_Palette(unsigned char *palette);
extern int Stub_SetPaletteCount;
extern void *Stub_SetPaletteLast;

void Set_Shape_Buffer(unsigned char *buffer, int size);
extern int Stub_SetShapeBufferCount;
extern int Stub_SetShapeBufferLastSize;

bool Read_Movies_From_Scenario_Ini(char *root, bool fresh);
extern int Stub_ReadMoviesCount;
extern int Stub_ReadMoviesOK;
extern char Stub_ReadMoviesLastRoot[512];
extern int Stub_ReadMoviesLastFresh;

/* `WIN32LIB/GBUFFER.H` reached slice over a real pixel buffer. */
class GraphicBufferClass {
public:
	GraphicBufferClass(int width, int height);
	void *Get_Buffer(void);
	int Width;
	int Height;
	unsigned char *Buffer;
};
class GraphicViewPortClass {
public:
	GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height);
	void Draw_Stamp(void *icondata, int icon, int x, int y, void *remap, int window);
	int Get_Width(void) const;
	int Get_Height(void) const;
	int Get_XAdd(void) const;
	int Get_XPos(void) const;
	int Get_YPos(void) const;
	GraphicBufferClass *Get_Graphic_Buffer(void) const;
	GraphicBufferClass *Buffer;
	int XPos;
	int YPos;
	int Width;
	int Height;
};
extern int Stub_DrawStampCount;
extern int Stub_DrawStampLastIcon;

/* Flat palette seam: lazily allocates GamePalette's 768 bytes. */
void Stub_SetPaletteByte(unsigned int index, unsigned char value);
void Stub_ZeroPalette(void);

/* Harness seam: zero every recorder counter/log (scripted values stay). */
void Stub_ResetRecorders(void);

#endif
