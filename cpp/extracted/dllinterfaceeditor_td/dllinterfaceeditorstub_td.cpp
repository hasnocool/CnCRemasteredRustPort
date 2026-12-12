#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Storage and recorders for the closure `TIBERIANDAWN/DLLInterfaceEditor.cpp`
// reaches. See dllinterfaceeditorstub_td.h for the shape and the shipped
// values behind it. Every recorder here is translated with the unit, so
// the C++ reference and the Rust translation run the identical closure.
#include "dllinterfaceeditorstub_td.h"

int WindowList[16][8];

unsigned char *BlackPalette = 0;
unsigned char *GamePalette = 0;
unsigned char *OriginalPalette = 0;
unsigned char *WhitePalette = 0;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_NONE;
GameType GameToPlay = GAME_NORMAL;
unsigned int Scenario = 0;
ScenarioDirType ScenDir = SCEN_DIR_NONE;
char ScenarioName[_MAX_FNAME + _MAX_EXT];
cnc_ulong ScenarioCRC = 0;
int BuildLevel = 0;
char IntroMovie[_MAX_FNAME + _MAX_EXT];
char ActionMovie[_MAX_FNAME + _MAX_EXT];
char BriefMovie[_MAX_FNAME + _MAX_EXT];
char WinMovie[_MAX_FNAME + _MAX_EXT];
char LoseMovie[_MAX_FNAME + _MAX_EXT];
char MovieThemeName[_MAX_FNAME + _MAX_EXT];

/* --- CELL helpers (`FUNCTION.H`): 6-bit X low, Y above. --- */
CELL XY_Cell(int x, int y)
{
	return ((CELL)(((y) << 6) | (x)));
}

int Cell_X(CELL cell)
{
	return (int)(((unsigned)cell) & 0x3F);
}

int Cell_Y(CELL cell)
{
	return (int)(((unsigned)cell) >> 6);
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

/* --- Placement array new (`MEMFLAG.H` over ::operator new[]). --- */
void *operator new[](std::size_t size, int flags)
{
	void *p = ::operator new[](size);
	if (flags & MEM_CLEAR) {
		memset(p, 0, size);
	}
	return p;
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
char Stub_FileReadData[4096];
int Stub_FileReadLen = 0;
int Stub_FileReadCount = 0;
int Stub_FileReadLastSize = 0;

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

int CCFileClass::Read(void *buffer, int size)
{
	Stub_FileReadCount++;
	Stub_FileReadLastSize = size;
	int n = Stub_FileReadLen < size ? Stub_FileReadLen : size;
	if (n > 0 && buffer) {
		memcpy(buffer, Stub_FileReadData, (size_t)n);
	}
	return n;
}

void Stub_SetFileReadData(const char *data, int len)
{
	int n = len < (int)sizeof(Stub_FileReadData) ? len : (int)sizeof(Stub_FileReadData);
	if (n > 0 && data) {
		memcpy(Stub_FileReadData, data, (size_t)n);
	}
	Stub_FileReadLen = n;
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

/* --- MixFileClass recorders. --- */
MixFileClass *TheaterData = 0;
MixFileClass *LowTheaterData = 0;
MixFileClass *TheaterIcons = 0;
int Stub_MixFileCtorCount = 0;
int Stub_MixFileCacheCount = 0;
int Stub_MixFileFreeCount = 0;
char Stub_MixFileLastCtor[64];
char Stub_MixFileFreeLog[4096];

MixFileClass::MixFileClass(char const *filename)
{
	Filename = filename;
	Stub_MixFileCtorCount++;
	Stub_MixFileLastCtor[0] = 0;
	if (filename) {
		strncpy(Stub_MixFileLastCtor, filename, sizeof(Stub_MixFileLastCtor) - 1);
	}
}

bool MixFileClass::Free(char const *filename)
{
	Stub_MixFileFreeCount++;
	size_t used = strlen(Stub_MixFileFreeLog);
	if (filename && used + strlen(filename) + 2 < sizeof(Stub_MixFileFreeLog)) {
		strcat(Stub_MixFileFreeLog, filename);
		strcat(Stub_MixFileFreeLog, ";");
	}
	return true;
}

bool MixFileClass::Cache(char const *filename)
{
	(void)filename;
	Stub_MixFileCacheCount++;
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
int Stub_MapOneTimeEditorCount = 0;
int Stub_MapInitClearCount = 0;
int Stub_MapReadINICount = 0;
cnc_ulong Stub_MapReadINIChecksum = 0;
int Stub_MapReadBinaryCount = 0;
int Stub_MapReadBinaryOK = 0;
cnc_ulong Stub_MapReadBinaryCRC = 0;
char Stub_MapReadBinaryLastRoot[512];

MapClass::MapClass(void)
{
	MapCellX = 0;
	MapCellY = 0;
	MapCellWidth = 0;
	MapCellHeight = 0;
	Theater = 0;
	Cells = 0;
}

void MapClass::One_Time_Editor(void)
{
	Stub_MapOneTimeEditorCount++;
}

void MapClass::Init_Clear(void)
{
	Stub_MapInitClearCount++;
}

void MapClass::Read_INI(char *ini)
{
	Stub_MapReadINICount++;
	cnc_ulong sum = 0;
	if (ini) {
		for (int i = 0; i < SHAPE_BUFFER_SIZE && ini[i] != 0; i++) {
			sum += (unsigned char)ini[i];
		}
	}
	Stub_MapReadINIChecksum = sum;
}

bool MapClass::Read_Binary(char const *root, cnc_ulong *crc)
{
	Stub_MapReadBinaryCount++;
	Stub_MapReadBinaryLastRoot[0] = 0;
	if (root) {
		strncpy(Stub_MapReadBinaryLastRoot, root, sizeof(Stub_MapReadBinaryLastRoot) - 1);
	}
	if (crc) {
		*crc = Stub_MapReadBinaryCRC;
	}
	return (Stub_MapReadBinaryOK != 0);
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

/* --- Free-function recorders. --- */
int Stub_SetScenarioNameCount = 0;
int Stub_SetScenarioNameLastScenario = 0;
int Stub_SetScenarioNameLastPlayer = 0;
int Stub_SetScenarioNameLastDir = 0;
int Stub_SetScenarioNameLastVar = 0;
char Stub_ScenarioNameScript[_MAX_FNAME + _MAX_EXT];

void Set_Scenario_Name(char *name, int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	Stub_SetScenarioNameCount++;
	Stub_SetScenarioNameLastScenario = scenario;
	Stub_SetScenarioNameLastPlayer = player;
	Stub_SetScenarioNameLastDir = dir;
	Stub_SetScenarioNameLastVar = var;
	if (name) {
		strncpy(name, Stub_ScenarioNameScript, _MAX_FNAME + _MAX_EXT - 1);
		name[_MAX_FNAME + _MAX_EXT - 1] = 0;
	}
}

int Stub_SetPaletteCount = 0;
void *Stub_SetPaletteLast = 0;

void Set_Palette(unsigned char *palette)
{
	Stub_SetPaletteCount++;
	Stub_SetPaletteLast = palette;
}

int Stub_SetShapeBufferCount = 0;
int Stub_SetShapeBufferLastSize = 0;

void Set_Shape_Buffer(unsigned char *buffer, int size)
{
	(void)buffer;
	Stub_SetShapeBufferCount++;
	Stub_SetShapeBufferLastSize = size;
}

int Stub_ReadMoviesCount = 0;
int Stub_ReadMoviesOK = 0;
char Stub_ReadMoviesLastRoot[512];
int Stub_ReadMoviesLastFresh = 0;

bool Read_Movies_From_Scenario_Ini(char *root, bool fresh)
{
	Stub_ReadMoviesCount++;
	Stub_ReadMoviesLastRoot[0] = 0;
	if (root) {
		strncpy(Stub_ReadMoviesLastRoot, root, sizeof(Stub_ReadMoviesLastRoot) - 1);
	}
	Stub_ReadMoviesLastFresh = fresh ? 1 : 0;
	return (Stub_ReadMoviesOK != 0);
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

/* --- Flat palette seam. --- */
void Stub_SetPaletteByte(unsigned int index, unsigned char value)
{
	if (!GamePalette) {
		GamePalette = (unsigned char *)calloc(768, 1);
	}
	if (index < 768) {
		GamePalette[index] = value;
	}
}

void Stub_ZeroPalette(void)
{
	if (!GamePalette) {
		GamePalette = (unsigned char *)calloc(768, 1);
	}
	memset(GamePalette, 0, 768);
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
	Stub_FileReadCount = 0;
	Stub_FileReadLastSize = 0;
	Stub_MixFileCtorCount = 0;
	Stub_MixFileCacheCount = 0;
	Stub_MixFileFreeCount = 0;
	Stub_MixFileLastCtor[0] = 0;
	Stub_MixFileFreeLog[0] = 0;
	Stub_TemplateRefCount = 0;
	Stub_TemplateLastIndex = 0;
	Stub_MapOneTimeEditorCount = 0;
	Stub_MapInitClearCount = 0;
	Stub_MapReadINICount = 0;
	Stub_MapReadINIChecksum = 0;
	Stub_MapReadBinaryCount = 0;
	Stub_MapReadBinaryLastRoot[0] = 0;
	Stub_SetScenarioNameCount = 0;
	Stub_SetPaletteCount = 0;
	Stub_SetPaletteLast = 0;
	Stub_SetShapeBufferCount = 0;
	Stub_SetShapeBufferLastSize = 0;
	Stub_ReadMoviesCount = 0;
	Stub_ReadMoviesLastRoot[0] = 0;
	Stub_ReadMoviesLastFresh = 0;
	Stub_DrawStampCount = 0;
	Stub_DrawStampLastIcon = 0;
}
