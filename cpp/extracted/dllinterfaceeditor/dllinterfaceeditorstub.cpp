#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Storage and recorders for the closure `REDALERT/DLLInterfaceEditor.cpp`
// reaches. See dllinterfaceeditorstub.h for the shape and the shipped
// values behind it. Every recorder here is translated with the unit, so
// the C++ reference and the Rust translation run the identical closure.
#include "dllinterfaceeditorstub.h"

int WindowList[16][8];

PKey FastKey = 0;
bool RunningFromEditor = false;
HousesType Whom = HOUSE_NONE;
int BuildLevel = 0;
int NewINIFormat = 0;

/* --- CELL helpers (`INLINE.H`): 7-bit X low, 7-bit Y above it. --- */
CELL XY_Cell(int x, int y)
{
	return ((CELL)(((y & 0x7F) << 7) | (x & 0x7F)));
}

int Cell_X(CELL cell)
{
	return ((unsigned short)cell & 0x7F);
}

int Cell_Y(CELL cell)
{
	return (((unsigned short)cell >> 7) & 0x7F);
}

int editor_stricmp(const char *a, const char *b)
{
	for (;;) {
		unsigned char ca = (unsigned char)*a;
		unsigned char cb = (unsigned char)*b;
		if (ca >= 'A' && ca <= 'Z') {
			ca = (unsigned char)(ca - 'A' + 'a');
		}
		if (cb >= 'A' && cb <= 'Z') {
			cb = (unsigned char)(cb - 'A' + 'a');
		}
		if (ca != cb) {
			return ((int)ca - (int)cb);
		}
		if (ca == 0) {
			return 0;
		}
		a++;
		b++;
	}
}

size_t editor_strnlen(const char *s, size_t maxlen)
{
	size_t n = 0;
	while (n < maxlen && s[n] != 0) {
		n++;
	}
	return n;
}

/* --- COM SAFEARRAY recorders. --- */
int Stub_SafeArrayCreateCount = 0;
int Stub_SafeArrayLastVT = 0;
cnc_ulong Stub_SafeArrayLastElements = 0;
int Stub_SafeArrayAccessCount = 0;
int Stub_SafeArrayUnaccessCount = 0;
int Stub_SafeArrayFailAccess = 0;

SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds)
{
	SAFEARRAY *arr = (SAFEARRAY *)malloc(sizeof(SAFEARRAY));
	cnc_ulong elems = (dims > 0 && bounds) ? bounds[0].cElements : 0;
	cnc_ulong elemsize = (vt == VT_I4) ? sizeof(int) : 1;
	arr->vt = vt;
	arr->dims = dims;
	arr->cElements = elems;
	arr->data = calloc(elems > 0 ? elems : 1, elemsize);
	Stub_SafeArrayCreateCount++;
	Stub_SafeArrayLastVT = vt;
	Stub_SafeArrayLastElements = elems;
	return arr;
}

HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData)
{
	Stub_SafeArrayAccessCount++;
	if (Stub_SafeArrayFailAccess) {
		return -1;
	}
	*ppvData = psa->data;
	return 0;
}

HRESULT SafeArrayUnaccessData(SAFEARRAY *psa)
{
	(void)psa;
	Stub_SafeArrayUnaccessCount++;
	return 0;
}

/* --- CCFileClass recorders. --- */
int Stub_CCFileCtorCount = 0;
char Stub_CCFileLastName[512];
int Stub_CCFileAvailable = 0;
int Stub_CCFileIsAvailableCount = 0;
int Stub_ClearSearchDrivesCount = 0;
int Stub_ResetRawPathCount = 0;
int Stub_SetSearchDrivesCount = 0;
char Stub_SetSearchDrivesLast[512];

CCFileClass::CCFileClass(char const *filename)
{
	Filename = filename;
	Stub_CCFileCtorCount++;
	Stub_CCFileLastName[0] = 0;
	if (filename) {
		strncpy(Stub_CCFileLastName, filename, sizeof(Stub_CCFileLastName) - 1);
	}
}

CCFileClass::CCFileClass(void)
{
	Filename = 0;
	Stub_CCFileCtorCount++;
}

bool CCFileClass::Is_Available(void)
{
	Stub_CCFileIsAvailableCount++;
	return (Stub_CCFileAvailable != 0);
}

void CCFileClass::Clear_Search_Drives(void)
{
	Stub_ClearSearchDrivesCount++;
}

void CCFileClass::Reset_Raw_Path(void)
{
	Stub_ResetRawPathCount++;
}

void CCFileClass::Set_Search_Drives(char *path)
{
	Stub_SetSearchDrivesCount++;
	Stub_SetSearchDrivesLast[0] = 0;
	if (path) {
		strncpy(Stub_SetSearchDrivesLast, path, sizeof(Stub_SetSearchDrivesLast) - 1);
	}
}

/* --- CCINIClass recorders. --- */
int Stub_INILoadResult = 1;
int Stub_INIGetIntValue = -999;
int Stub_INILoadCount = 0;
int Stub_INIGetIntCount = 0;
char Stub_INILoadLastFile[512];
char Stub_INIGetIntLastSection[64];
char Stub_INIGetIntLastKey[64];
int Stub_INIGetIntLastDef = 0;

int CCINIClass::Load(CCFileClass &file, bool system)
{
	(void)system;
	Stub_INILoadCount++;
	Stub_INILoadLastFile[0] = 0;
	if (file.Filename) {
		strncpy(Stub_INILoadLastFile, file.Filename, sizeof(Stub_INILoadLastFile) - 1);
	}
	return Stub_INILoadResult;
}

int CCINIClass::Get_Int(char const *section, char const *key, int def)
{
	Stub_INIGetIntCount++;
	Stub_INIGetIntLastSection[0] = 0;
	Stub_INIGetIntLastKey[0] = 0;
	if (section) {
		strncpy(Stub_INIGetIntLastSection, section, sizeof(Stub_INIGetIntLastSection) - 1);
	}
	if (key) {
		strncpy(Stub_INIGetIntLastKey, key, sizeof(Stub_INIGetIntLastKey) - 1);
	}
	Stub_INIGetIntLastDef = def;
	return (Stub_INIGetIntValue == -999) ? def : Stub_INIGetIntValue;
}

/* --- MFCD recorders. --- */
int Stub_MFCDCtorCount = 0;
int Stub_MFCDCacheCount = 0;
int Stub_MFCDFreeCount = 0;
char Stub_MFCDLastCtor[64];
char Stub_MFCDFreeLog[4096];

MFCD::MFCD(char const *filename, PKey const *key)
{
	(void)key;
	Filename = filename;
	Stub_MFCDCtorCount++;
	Stub_MFCDLastCtor[0] = 0;
	if (filename) {
		strncpy(Stub_MFCDLastCtor, filename, sizeof(Stub_MFCDLastCtor) - 1);
	}
}

bool MFCD::Cache(void)
{
	Stub_MFCDCacheCount++;
	return true;
}

bool MFCD::Free(char const *filename)
{
	Stub_MFCDFreeCount++;
	size_t used = strlen(Stub_MFCDFreeLog);
	if (filename && used + strlen(filename) + 2 < sizeof(Stub_MFCDFreeLog)) {
		strcat(Stub_MFCDFreeLog, filename);
		strcat(Stub_MFCDFreeLog, ";");
	}
	return true;
}

/* --- CellClass scripted template info. --- */
CellClass::CellClass(void)
{
	TType = TEMPLATE_NONE;
	Stub_HasTemplateInfo = false;
	Stub_TemplateName[0] = 0;
	Stub_TemplateIcon = 0;
	Stub_ImageData = 0;
}

bool CellClass::Get_Template_Info(char *template_name, int &icon, void *&image_data)
{
	if (!Stub_HasTemplateInfo) {
		return false;
	}
	strcpy(template_name, Stub_TemplateName);
	icon = Stub_TemplateIcon;
	image_data = Stub_ImageData;
	return true;
}

/* --- TemplateTypeClass scripted instance. --- */
TemplateTypeClass Stub_TemplateInstance;
int Stub_TemplateRefCount = 0;
int Stub_TemplateLastIndex = 0;

TemplateTypeClass const &TemplateTypeClass::As_Reference(TemplateType index)
{
	Stub_TemplateRefCount++;
	Stub_TemplateLastIndex = index;
	return Stub_TemplateInstance;
}

void *TemplateTypeClass::Get_Image_Data(void) const
{
	return Stub_ImageData;
}

short const *TemplateTypeClass::Occupy_List(void) const
{
	return Stub_OccupyList;
}

/* --- MapClass recorders. --- */
MapClass Map;
int Stub_MapOneTimeCount = 0;
int Stub_MapInitClearCount = 0;
int Stub_MapReadINICount = 0;

MapClass::MapClass(void)
{
	MapCellX = 0;
	MapCellY = 0;
	MapCellWidth = 0;
	MapCellHeight = 0;
	Cells = 0;
}

void MapClass::One_Time(void)
{
	Stub_MapOneTimeCount++;
}

void MapClass::Init_Clear(void)
{
	Stub_MapInitClearCount++;
}

void MapClass::Read_INI(CCINIClass &ini)
{
	(void)ini;
	Stub_MapReadINICount++;
}

CellClass *MapClass::Ensure_Cells(void)
{
	if (!Cells) {
		Cells = (CellClass *)calloc(16384, sizeof(CellClass));
	}
	return Cells;
}

CellClass &MapClass::operator[](CELL cell)
{
	return Ensure_Cells()[(unsigned short)cell];
}

CellClass &MapClass::operator[](int cell)
{
	return Ensure_Cells()[cell];
}

/* --- ScenarioClass recorder. --- */
ScenarioClass Scen;
int Stub_ScenSetNameCount = 0;
int Stub_ScenSetNameLastScenario = 0;
int Stub_ScenSetNameLastPlayer = 0;
int Stub_ScenSetNameLastDir = 0;
int Stub_ScenSetNameLastVar = 0;
char Stub_ScenNameScript[_MAX_FNAME + _MAX_EXT];

ScenarioClass::ScenarioClass(void)
{
	Scenario = 0;
	Theater = 0;
	ScenarioName[0] = 0;
}

void ScenarioClass::Set_Scenario_Name(int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	Stub_ScenSetNameCount++;
	Stub_ScenSetNameLastScenario = scenario;
	Stub_ScenSetNameLastPlayer = player;
	Stub_ScenSetNameLastDir = dir;
	Stub_ScenSetNameLastVar = var;
	strncpy(ScenarioName, Stub_ScenNameScript, sizeof(ScenarioName) - 1);
	ScenarioName[sizeof(ScenarioName) - 1] = 0;
}

/* --- Graphic buffer/viewport over a real pixel buffer. --- */
int Stub_DrawStampCount = 0;
int Stub_DrawStampLastIcon = 0;

GraphicBufferClass::GraphicBufferClass(int width, int height)
{
	Width = width;
	Height = height;
	Buffer = (unsigned char *)calloc((size_t)(width * height > 0 ? width * height : 1), 1);
}

void *GraphicBufferClass::Get_Buffer(void)
{
	return Buffer;
}

GraphicViewPortClass::GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height)
{
	Buffer = buffer;
	XPos = x;
	YPos = y;
	Width = width;
	Height = height;
}

void GraphicViewPortClass::Draw_Stamp(void *icondata, int icon, int x, int y, void *remap, int window)
{
	(void)icondata;
	(void)remap;
	(void)window;
	Stub_DrawStampCount++;
	Stub_DrawStampLastIcon = icon;
	if (Buffer && Buffer->Buffer) {
		int total = Buffer->Width * Buffer->Height;
		for (int i = 0; i < total; i++) {
			Buffer->Buffer[i] = (unsigned char)((icon * 7 + i * 3 + x + y) & 0xFF);
		}
	}
}

int GraphicViewPortClass::Get_Width(void) const
{
	return Width;
}

int GraphicViewPortClass::Get_Height(void) const
{
	return Height;
}

int GraphicViewPortClass::Get_XAdd(void) const
{
	return Buffer ? (Buffer->Width - Width) : 0;
}

int GraphicViewPortClass::Get_XPos(void) const
{
	return XPos;
}

int GraphicViewPortClass::Get_YPos(void) const
{
	return YPos;
}

GraphicBufferClass *GraphicViewPortClass::Get_Graphic_Buffer(void) const
{
	return Buffer;
}

/* --- PaletteClass (`RGB.H` component expansion). --- */
PaletteClass GamePalette;

int RGBClass::Red_Component(void) const
{
	return ((Red << 2) | (Red >> 6));
}

int RGBClass::Green_Component(void) const
{
	return ((Green << 2) | (Green >> 6));
}

int RGBClass::Blue_Component(void) const
{
	return ((Blue << 2) | (Blue >> 6));
}

RGBClass &PaletteClass::operator[](int index)
{
	return Colors[index];
}

/* --- DLL_Startup recorder. --- */
int Stub_DLLStartupCount = 0;
char Stub_DLLStartupLast[512];
int Stub_DLLStartupResult = 0;

int DLL_Startup(const char *command_line)
{
	Stub_DLLStartupCount++;
	Stub_DLLStartupLast[0] = 0;
	if (command_line) {
		strncpy(Stub_DLLStartupLast, command_line, sizeof(Stub_DLLStartupLast) - 1);
	}
	return Stub_DLLStartupResult;
}

void Stub_ResetRecorders(void)
{
	Stub_SafeArrayCreateCount = 0;
	Stub_SafeArrayLastVT = 0;
	Stub_SafeArrayLastElements = 0;
	Stub_SafeArrayAccessCount = 0;
	Stub_SafeArrayUnaccessCount = 0;
	Stub_CCFileCtorCount = 0;
	Stub_CCFileLastName[0] = 0;
	Stub_CCFileIsAvailableCount = 0;
	Stub_ClearSearchDrivesCount = 0;
	Stub_ResetRawPathCount = 0;
	Stub_SetSearchDrivesCount = 0;
	Stub_SetSearchDrivesLast[0] = 0;
	Stub_INILoadCount = 0;
	Stub_INIGetIntCount = 0;
	Stub_INILoadLastFile[0] = 0;
	Stub_INIGetIntLastSection[0] = 0;
	Stub_INIGetIntLastKey[0] = 0;
	Stub_INIGetIntLastDef = 0;
	Stub_MFCDCtorCount = 0;
	Stub_MFCDCacheCount = 0;
	Stub_MFCDFreeCount = 0;
	Stub_MFCDLastCtor[0] = 0;
	Stub_MFCDFreeLog[0] = 0;
	Stub_TemplateRefCount = 0;
	Stub_TemplateLastIndex = 0;
	Stub_MapOneTimeCount = 0;
	Stub_MapInitClearCount = 0;
	Stub_MapReadINICount = 0;
	Stub_ScenSetNameCount = 0;
	Stub_DrawStampCount = 0;
	Stub_DrawStampLastIcon = 0;
	Stub_DLLStartupCount = 0;
	Stub_DLLStartupLast[0] = 0;
}
