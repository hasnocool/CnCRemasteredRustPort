#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `REDALERT/DLLInterfaceEditor.cpp` needs from the game core.
//
// The shipped TU includes the umbrella `function.h` plus `externs.h`,
// `DLLInterface.h`, `Gadget.h`, `defines.h`, `SidebarGlyphx.h`, `mixfile.h`
// and `ccini.H`. Measured with `tools/measure_units.py --defines shipped`:
// **511 own live lines** reaching MapClass, CellClass, CCFileClass,
// CCINIClass, MFCD (MixFileClass<CCFileClass>), ScenarioClass (Scen),
// TemplateTypeClass, GraphicBufferClass/GraphicViewPortClass, PaletteClass
// (GamePalette) and the COM SAFEARRAY surface the editor host consumes.
//
// This stub supplies exactly the reached slice, flattened to recorders over
// scripted state (`Stub_*` globals the harness sets and reads on both
// sides), the way the other dialog stubs flatten their closure:
//
//   * Map/Scen/Whom/BuildLevel/NewINIFormat/RunningFromEditor globals with
//     the shipped field shapes the live lines touch (MapCellX/Y/Width/
//     Height, Scenario/Theater/ScenarioName) and counted One_Time/Read_INI/
//     Init_Clear/Set_Scenario_Name recorders;
//   * CellClass with a scripted Get_Template_Info (name/icon/image) and
//     TType, indexed through Map::operator[] (CELL and int overloads);
//   * TemplateTypeClass::As_Reference over one scripted instance
//     (Get_Image_Data / Occupy_List), CCFileClass (search-drive statics,
//     Is_Available) and CCINIClass (scripted Load/Get_Int) as recorders;
//   * MFCD ctor/Cache/Free recorders with a ';'-joined Free log so the
//     reverse-order free loop is observable;
//   * GraphicBufferClass/GraphicViewPortClass over a real zeroed pixel
//     buffer: Draw_Stamp fills it with a deterministic pattern of the icon
//     index so the texture-buffer palette expansion is comparable;
//   * PaletteClass GamePalette (RGBClass Red/Green/Blue with the shipped
//     (v<<2)|(v>>6) component expansion, RGB.H);
//   * the COM surface (SAFEARRAY/SAFEARRAYBOUND/SafeArrayCreate/
//     AccessData/UnaccessData, VT_UI1=17, VT_I4=3, HRESULT, SUCCEEDED) as
//     malloc-backed recorders with a scripted access failure;
//   * DLL_Startup (defined by DLLInterface.cpp in the shipped tree) as a
//     recorder over a scripted result, plus editor_stricmp/editor_strnlen
//     spelled in the stub TU (MSVC names glibc lacks or shadows).
//
// Shipped values pinned here (asserted by
// tools/prepare_dllinterfaceeditor.py): SHAPE_BUFFER_SIZE 131072 and
// REFRESH_EOL 32767 (DEFINES.H), MAP_MAX_CELL_WIDTH/HEIGHT 128
// (DLLInterface.h: no TIBERIAN_DAWN in the shipped RA defines, else-branch),
// HousesType/ScenarioPlayerType/ScenarioDirType/ScenarioVarType orders
// (DEFINES.H), TEMPLATE_COUNT 401 (FIXIT_ANTS is defined in DEFINES.H, so
// TEMPLATE_HILL01 counts) and TEMPLATE_NONE 65535, WINDOW_CUSTOM 7 and the
// WindowList indices (DEFINES.H / WIN32LIB/WW_WIN.H), CELL as signed short
// with the 7+7 CELL_COMPOSITE packing (DEFINES.H, INLINE.H XY_Cell/Cell_X/
// Cell_Y), and _MAX_PATH/_MAX_FNAME/_MAX_EXT (MSVC stdlib.h).
#ifndef DLLINTERFACEEDITORSTUB_H
#define DLLINTERFACEEDITORSTUB_H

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

/* `DEFINES.H` HousesType, RA order. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_FIRST = 0
} HousesType;

/* `DEFINES.H` ScenarioPlayerType, RA order. */
typedef enum ScenarioPlayerEnum : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_SPAIN,
	SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR,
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

/* `DEFINES.H` TemplateType bound (RA: FIXIT_ANTS defined, TEMPLATE_HILL01
** counts; TEMPLATE_NONE is the 65535 sentinel). */
typedef int TemplateType;
#define TEMPLATE_COUNT 401
#define TEMPLATE_NONE 65535

/* `DEFINES.H` WindowNumberType, RA order (WINDOW_PARTIAL present). */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_PARTIAL,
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

/* `DEFINES.H` CELL_COMPOSITE (little-endian: X low 7 bits, Y next 7). */
typedef short CELL;
CELL XY_Cell(int x, int y);
int Cell_X(CELL cell);
int Cell_Y(CELL cell);

/* MSVC string names, spelled in the stub TU. */
int editor_stricmp(const char *a, const char *b);
size_t editor_strnlen(const char *s, size_t maxlen);
#define stricmp editor_stricmp
#define strnlen editor_strnlen

/* `MIXFILE.H`/`EXTERNS.H`: the mix-file key type and its global. */
typedef cnc_ulong PKey;
extern PKey FastKey;

/* `EXTERNS.H` game globals the editor body writes. */
extern bool RunningFromEditor;
extern HousesType Whom;
extern int BuildLevel;
extern int NewINIFormat;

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

/* `CCFILE.H` reached slice: search-drive statics, ctor, Is_Available. */
class CCFileClass {
public:
	CCFileClass(char const *filename);
	CCFileClass(void);
	bool Is_Available(void);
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

/* `CCINI.H` reached slice: scripted Load result and Get_Int value. */
class CCINIClass {
public:
	int Load(CCFileClass &file, bool system);
	int Get_Int(char const *section, char const *key, int def);
};
extern int Stub_INILoadResult;
extern int Stub_INIGetIntValue;
extern int Stub_INILoadCount;
extern int Stub_INIGetIntCount;
extern char Stub_INILoadLastFile[512];
extern char Stub_INIGetIntLastSection[64];
extern char Stub_INIGetIntLastKey[64];
extern int Stub_INIGetIntLastDef;

/* `EXTERNS.H` MFCD = MixFileClass<CCFileClass> reached slice. */
class MFCD {
public:
	MFCD(char const *filename, PKey const *key);
	bool Cache(void);
	static bool Free(char const *filename);
	char const *Filename;
};
extern int Stub_MFCDCtorCount;
extern int Stub_MFCDCacheCount;
extern int Stub_MFCDFreeCount;
extern char Stub_MFCDLastCtor[64];
extern char Stub_MFCDFreeLog[4096];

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
	void One_Time(void);
	void Init_Clear(void);
	void Read_INI(CCINIClass &ini);
	CellClass &operator[](CELL cell);
	CellClass &operator[](int cell);
	CellClass *Ensure_Cells(void);
	int MapCellX;
	int MapCellY;
	int MapCellWidth;
	int MapCellHeight;
	CellClass *Cells;
};
extern MapClass Map;
extern int Stub_MapOneTimeCount;
extern int Stub_MapInitClearCount;
extern int Stub_MapReadINICount;

/* `SCENARIO.H` reached slice. */
class ScenarioClass {
public:
	ScenarioClass(void);
	void Set_Scenario_Name(int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
	int Scenario;
	int Theater;
	char ScenarioName[_MAX_FNAME + _MAX_EXT];
};
extern ScenarioClass Scen;
extern int Stub_ScenSetNameCount;
extern int Stub_ScenSetNameLastScenario;
extern int Stub_ScenSetNameLastPlayer;
extern int Stub_ScenSetNameLastDir;
extern int Stub_ScenSetNameLastVar;
extern char Stub_ScenNameScript[_MAX_FNAME + _MAX_EXT];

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

/* `RGB.H` PaletteClass/RGBClass reached slice. */
class RGBClass {
public:
	unsigned char Red;
	unsigned char Green;
	unsigned char Blue;
	int Red_Component(void) const;
	int Green_Component(void) const;
	int Blue_Component(void) const;
};
class PaletteClass {
public:
	RGBClass &operator[](int index);
	RGBClass Colors[256];
};
extern PaletteClass GamePalette;

/* `DLLInterface.cpp` entry the editor Load_Map paths call. */
int DLL_Startup(const char *command_line);
extern int Stub_DLLStartupCount;
extern char Stub_DLLStartupLast[512];
extern int Stub_DLLStartupResult;

/* Harness seam: zero every recorder counter/log (scripted values stay). */
void Stub_ResetRecorders(void);

#endif
