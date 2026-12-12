// dllinterfacestub.cpp -- definitions for the dllinterface stub model.
//
// Recorder-style flattened closure: every global is zero-initialised
// storage and every free function returns a fixed default, except the
// coordinate packing helpers, which implement the shipped INLINE.H
// packing (X in the high word, Y in the low word; CELL packs X/Y as
// bytes) so both harness halves observe identical values. The TU and
// this file are translated together by cpp2rust (see
// tools/regen_dllinterface.sh), so the Rust half runs the identical
// closure.
#include "dllinterfacestub.h"

HouseClass *PlayerPtr = 0;
MouseClass Map;
SessionClass Session;
ScenarioClass Scen;
RulesClass Rule;
KeyboardClass *Keyboard = 0;
SpecialClass Special;
LogicClass Logic;
ThemeClass Theme;
GameOptionsClass Options;
TFixedIHeapClass<AircraftClass> Aircraft;
TFixedIHeapClass<AnimClass> Anims;
TFixedIHeapClass<BuildingClass> Buildings;
TFixedIHeapClass<BulletClass> Bullets;
TFixedIHeapClass<FactoryClass> Factories;
TFixedIHeapClass<HouseClass> Houses;
TFixedIHeapClass<InfantryClass> Infantry;
TFixedIHeapClass<OverlayClass> Overlays;
TFixedIHeapClass<SmudgeClass> Smudges;
TFixedIHeapClass<TerrainClass> Terrains;
TFixedIHeapClass<UnitClass> Units;
TFixedIHeapClass<VesselClass> Vessels;
QueueClass<EventClass, MAX_EVENTS> OutList;
QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;
SelectedObjectsType CurrentObject;
CarryoverClass *Carryover = 0;
ChronalVortexClass ChronalVortex;
PaletteClass GamePalette;
PaletteClass CurrentPaletteStub;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicViewPortClass HidPage;
GraphicViewPortClass *SeenBuff = 0;
bool IsTheaterShape = false;
bool PlayerWins = false;
bool PlayerLoses = false;
bool PlayerRestarts = false;
bool AllowVoice = true;
bool OverrideNewUnitsEnabled = false;
bool NewUnitsEnabled = false;
bool TimeQuake = false;
bool IsTanyaDead = false;
bool SaveTanya = false;
bool bAftermathMultiplayer = false;
bool GameActive = false;
bool Debug_Map = false;
bool Debug_Unshroud = false;
bool Debug_Force_Crash = false;
cnc_long Frame = 0;
int Seed = 0;
HousesType Whom = HOUSE_NONE;
int BuildLevel = 0;
int ScenarioInit = 0;
void *_ShapeBuffer = 0;
int _ShapeBufferSize = 0;
int WindowList[WINDOW_VIRTUAL + 1][8];
char const *const VQName[VQ_COUNT] = {};
TeamFormDataStruct TeamFormData[HOUSE_COUNT];
unsigned char *CurrentPalette = 0;
int _build_tech[11] = {};
char FormationEvent = 0;
// Deterministic rand/srand (LCG) so both harness halves observe the
// same sequence: the TU seeds with srand(timeGetTime()) and the stub
// timeGetTime() returns 0. Mirrors cnc_dllinterface_srand/rand in
// rust/cnc_dllinterface/src/lib.rs exactly.
static unsigned int dllinterface_rand_state = 1;
extern "C" void srand(unsigned int seed) { dllinterface_rand_state = seed; }
extern "C" int rand(void)
{
	dllinterface_rand_state = dllinterface_rand_state * 1103515245u + 12345u;
	return (int)((dllinterface_rand_state >> 16) & 0x7FFFu);
}

GadgetClass DisplayClass::TacButton;
bool DisplayClass::IgnoreViewConstraints = false;

bool ProgEndCalled = false;

struct SoundEffectNameStruct {
	char const *Name;
	int Priority;
	ContextType Where;
};
SoundEffectNameStruct SoundEffectName[VOC_COUNT];
char const *Speech[VOX_COUNT];

int DLL_Startup(const char *command_line) { (void)command_line; return 0; }
void Reallocate_Big_Shape_Buffer(void) {}
int Write_PCX_File(char *name, GraphicViewPortClass &pic, unsigned char *palette) { (void)name; (void)pic; (void)palette; return 0; }
void Color_Cycle(void) {}

SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds)
{
	(void)vt; (void)dims; (void)bounds;
	SAFEARRAY *psa = (SAFEARRAY *)malloc(sizeof(SAFEARRAY));
	if (psa) {
		psa->vt = vt;
		psa->dims = dims;
		psa->cElements = 0;
		psa->data = 0;
	}
	return psa;
}
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData)
{
	if (!psa || !ppvData) return -1;
	*ppvData = psa->data;
	return 0;
}
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa) { (void)psa; return 0; }

COORDINATE Coord_Add(COORDINATE a, COORDINATE b)
{
	return (COORDINATE)(((a & 0xFFFF0000u) + (b & 0xFFFF0000u)) | (((a & 0xFFFFu) + (b & 0xFFFFu)) & 0xFFFFu));
}
COORDINATE XY_Coord(int x, int y) { return (COORDINATE)(((unsigned int)x << 16) | ((unsigned int)y & 0xFFFFu)); }
CELL XY_Cell(int x, int y) { return (CELL)(((x & 0xFF) << 8) | (y & 0xFF)); }
CELL Coord_Cell(COORDINATE coord) { return (CELL)(((coord >> 16) & 0xFF00u) | ((coord >> 8) & 0xFFu)); }
int Cell_X(CELL cell) { return (cell >> 8) & 0xFF; }
int Cell_Y(CELL cell) { return cell & 0xFF; }
int Coord_X(COORDINATE coord) { return (int)(coord >> 16); }
int Coord_Y(COORDINATE coord) { return (int)(coord & 0xFFFFu); }
COORDINATE XYP_Coord(int x, int y, int z) { (void)z; return XY_Coord(x, y); }
COORDINATE XYP_Coord(int x, int y) { return XY_Coord(x, y); }
COORDINATE Cell_Coord(CELL cell) { return XY_Coord(Cell_X(cell), Cell_Y(cell)); }
int Pixel_To_Lepton(int pixel) { return pixel * (256 / 24); }
int Lepton_To_Pixel(int lepton) { return lepton / (256 / 24); }
int stricmp(char const *a, char const *b)
{
	if (!a || !b) return -1;
	while (*a && *b) {
		int ca = (*a >= 'A' && *a <= 'Z') ? *a + 32 : (unsigned char)*a;
		int cb = (*b >= 'A' && *b <= 'Z') ? *b + 32 : (unsigned char)*b;
		if (ca != cb) return ca - cb;
		++a; ++b;
	}
	return (unsigned char)*a - (unsigned char)*b;
}
int IRandom(int min_value, int max_value) { (void)min_value; (void)max_value; return min_value; }
cnc_long fixed(unsigned int numerator, unsigned int denominator)
{
	if (denominator == 0) return 0;
	return (cnc_long)(((unsigned long long)numerator << 16) / denominator);
}
char const *Text_String(int id) { (void)id; return ""; }
bool Start_Scenario(char const *name) { (void)name; return false; }
void Unselect_All() {}
void Handle_Team(int group, int mode) { (void)group; (void)mode; }
bool Save_Game(char const *name, char const *type) { (void)name; (void)type; return false; }
bool Load_Game(char const *name) { (void)name; return false; }
void Set_Scenario_Difficulty(int difficulty) { Scen.Difficulty = (DiffType)difficulty; }
bool Is_Aftermath_Installed() { return false; }
int Get_Build_Frame_Width(void const *shape) { (void)shape; return 0; }
int Get_Build_Frame_Height(void const *shape) { (void)shape; return 0; }
int Get_Last_Frame_Length() { return 0; }
void *Build_Frame(void const *shape, int frame, void *buffer) { (void)shape; (void)frame; return buffer; }
void Buffer_Frame_To_Page(int x, int y, int width, int height, void *shape, GraphicViewPortClass &viewport, int flags, void const *ghost)
{
	(void)x; (void)y; (void)width; (void)height; (void)shape; (void)viewport; (void)flags; (void)ghost;
}
void Set_Logic_Page(GraphicViewPortClass *page) { (void)page; }
void Force_CD_Available(int value) { (void)value; }
char *itoa(int value, char *buffer, int radix)
{
	if (!buffer) return buffer;
	char tmp[32];
	int i = 0;
	unsigned int v = (value < 0 && radix == 10) ? (unsigned int)-value : (unsigned int)value;
	do {
		unsigned int digit = v % (unsigned int)radix;
		tmp[i++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
		v /= (unsigned int)radix;
	} while (v && i < 31);
	int j = 0;
	if (value < 0 && radix == 10) buffer[j++] = '-';
	while (i > 0) buffer[j++] = tmp[--i];
	buffer[j] = 0;
	return buffer;
}
char *_makepath(char *path, char const *drive, char const *dir, char const *name, char const *ext)
{
	if (!path) return path;
	path[0] = 0;
	if (drive) strcat(path, drive);
	if (dir) strcat(path, dir);
	if (name) strcat(path, name);
	if (ext) strcat(path, ext);
	return path;
}
cnc_ulong timeGetTime() { return 0; }
TechnoTypeClass const *Fetch_Techno_Type(RTTIType type, int id) { (void)type; (void)id; return 0; }
TechnoTypeClass const *Fetch_Techno_Type(int type, int id) { (void)type; (void)id; return 0; }
void Set_Palette(unsigned char *palette) { (void)palette; }
void Queue_AI() {}
void Sound_Effect(int sound) { (void)sound; }
bool Target_Legal(TARGET target) { (void)target; return false; }
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> &selected, ObjectClass const *object) { (void)selected; (void)object; return ACTION_NONE; }
TARGET Build_Target(RTTIType type, int id) { (void)type; (void)id; return TARGET_NONE; }
BuildingClass *As_Building(TARGET target) { (void)target; return 0; }
OverlayType Random_Pick(OverlayType first, OverlayType last) { (void)last; return first; }
CELL Adjacent_Cell(CELL cell, FacingType direction) { (void)direction; return cell; }
TARGET As_Target(CELL cell) { return (TARGET)cell; }
void Sidebar_Glyphx_AI(HouseClass *house, KeyNumType input) { (void)house; (void)input; }
void Sidebar_Glyphx_Recalc(HouseClass *house) { (void)house; }
bool Sidebar_Glyphx_Save(Pipe &pipe, SidebarGlyphxClass *sidebar) { (void)pipe; (void)sidebar; return false; }
bool Sidebar_Glyphx_Load(Straw &file, SidebarGlyphxClass *sidebar) { (void)file; (void)sidebar; return false; }
void Sidebar_Glyphx_Code_Pointers(SidebarGlyphxClass *sidebar) { (void)sidebar; }
void Sidebar_Glyphx_Decode_Pointers(SidebarGlyphxClass *sidebar) { (void)sidebar; }
