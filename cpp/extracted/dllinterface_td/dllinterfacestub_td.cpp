// Storage and recorders for the closure `TIBERIANDAWN/DLLInterface.cpp`
// reaches. See dllinterfacestub_td.h for the shape and shipped values.
// Every recorder here is translated with the unit, so the C++ reference
// and the Rust translation run the identical closure. Methods return
// scripted zero/null defaults unless a recorder below says otherwise;
// counters let the differential harness compare call counts.
#include "dllinterfacestub_td.h"

/* --- recorder counters (scripted state) --- */
int Stub_RenderCount = 0;
int Stub_CleanCount = 0;
int Stub_ValidateCount = 0;
int Stub_FlagRedrawCount = 0;
int Stub_InputCount = 0;
int Stub_SetTacticalCount = 0;
int Stub_ClearScenarioCount = 0;
int Stub_QueueAICount = 0;
int Stub_SetDifficultyLast = 0;
int Stub_SetDifficultyCount = 0;
int Stub_PlayMovieCount = 0;
int Stub_SetPaletteCount = 0;
int Stub_HandleTeamCount = 0;
int Stub_HandleTeamLast = 0;
int Stub_UnselectAllCount = 0;
int Stub_LoadGameCount = 0;
int Stub_SaveGameCount = 0;
int Stub_StartScenarioCount = 0;
int Stub_IRandomLastMin = 0;
int Stub_IRandomLastMax = 0;
int Stub_IRandomReturn = 0;
int Stub_SafeArrayCreateCount = 0;
int Stub_SafeArrayLastVT = 0;
uint32_t Stub_SafeArrayLastElements = 0;
int Stub_SafeArrayAccessCount = 0;
int Stub_SafeArrayUnaccessCount = 0;
int Stub_SafeArrayFailAccess = 0;
int Stub_CCFileCtorCount = 0;
int Stub_CCFileReadCount = 0;
int Stub_ClearSearchDrivesCount = 0;
int Stub_ResetRawPathCount = 0;
int Stub_SetSearchDrivesCount = 0;
char Stub_SetSearchDrivesLast[260];
int Stub_FileCtorCount = 0;
int Stub_MixFileCtorCount = 0;
int Stub_MixFileRetrieveCount = 0;
int Stub_BuildFrameCount = 0;
int Stub_BufferFrameCount = 0;
int Stub_SetLogicPageCount = 0;
int Stub_SidebarAICount = 0;
int Stub_SidebarRecalcCount = 0;
int Stub_ReadScenarioIniCount = 0;
int Stub_ReadScenarioIniReturn = 0;
int Stub_LoadGameReturn = 0;
int Stub_SaveGameReturn = 0;
int Stub_StartScenarioReturn = 0;
int Stub_TargetLegalReturn = 0;
int Stub_BestObjectActionReturn = 0;
uint32_t Stub_TimeGetTimeReturn = 0;

bool PlayerWins = 0;
bool PlayerLoses = 0;
bool PlayerRestarts = 0;
StructType SabotagedType;
int32_t Frame = 0;
CELL Waypoint[WAYPT_COUNT];
HousesType Whom = 0;
int EndCountDown = 0;
bool GameActive = 0;
int ScenarioInit = 0;
unsigned Scenario = 0;
ScenarioPlayerType ScenPlayer;
ScenarioDirType ScenDir;
ScenarioVarType ScenVar;
char ScenarioName[_MAX_FNAME+_MAX_EXT];
unsigned BuildLevel = 0;
GameType GameToPlay;
int MPlayerMax = 0;
unsigned char MPlayerLocalID = 0;
int MPlayerCount = 0;
int MPlayerBases = 0;
int MPlayerCredits = 0;
int MPlayerTiberium = 0;
int MPlayerGoodies = 0;
int MPlayerGhosts = 0;
int MPlayerSolo = 0;
int MPlayerUnitCount = 0;
unsigned char MPlayerID[MAX_PLAYERS];
HousesType MPlayerHouses[MAX_PLAYERS];
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
int Seed = 0;
bool InMainLoop = 0;
unsigned char *GamePalette = 0;
unsigned char *BlackPalette = 0;
unsigned char *WhitePalette = 0;
unsigned char *OriginalPalette = 0;
int WindowList[16][8];
void *_ShapeBuffer = 0;
unsigned int _ShapeBufferSize = 0;
void *SeenBuffPtr = 0;
bool Debug_Unshroud = 0;
bool Debug_Force_Crash = 0;
bool Debug_Map = 0;
bool AllowVoice = 0;
int AreThingiesEnabled = 0;
bool IsTheaterShape = 0;
bool TempleIoned = 0;
char IntroMovie[_MAX_FNAME + _MAX_EXT];
char BriefMovie[_MAX_FNAME + _MAX_EXT];
char ActionMovie[_MAX_FNAME + _MAX_EXT];
char WinMovie[_MAX_FNAME + _MAX_EXT];
char LoseMovie[_MAX_FNAME + _MAX_EXT];
char WinMovie2[_MAX_FNAME + _MAX_EXT];
char WinMovie3[_MAX_FNAME + _MAX_EXT];
char WinMovie4[_MAX_FNAME + _MAX_EXT];
unsigned char *CurrentPalette = 0;
ThemeType TransitTheme;
WeaponTypeClass const Weapons[64] = {};
HouseClass *PlayerPtr = 0;
RulesClass Rule;
SpecialClass Special;
MapClass Map;
LogicClass Logic;
BaseClass Base;
QueueClass<EventClass, 64> OutList;
QueueClass<EventClass, 512> DoList;
TFixedIHeapClass<UnitClass> Units;
TFixedIHeapClass<FactoryClass> Factories;
TFixedIHeapClass<InfantryClass> Infantry;
TFixedIHeapClass<BuildingClass> Buildings;
TFixedIHeapClass<AnimClass> Anims;
TFixedIHeapClass<AircraftClass> Aircraft;
TFixedIHeapClass<HouseClass> Houses;
TFixedIHeapClass<BulletClass> Bullets;
TFixedIHeapClass<SmudgeClass> Smudges;
TFixedIHeapClass<TerrainClass> Terrains;
SelectedObjectsType CurrentObject;
WWKeyboardClass *_Kbd = 0;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicViewPortClass SeenBuff;
GraphicViewPortClass HidPage;

/* --- scripted singletons returned by pointer factories --- */
static HouseClass Stub_Houses[HOUSE_COUNT];
static HouseTypeClass Stub_HouseTypes[HOUSE_COUNT];
static BuildingTypeClass Stub_BuildingTypes[64];
static UnitTypeClass Stub_UnitTypes[64];
static InfantryTypeClass Stub_InfantryTypes[64];
static AircraftTypeClass Stub_AircraftTypes[64];
static BulletTypeClass Stub_BulletTypes[64];
static OverlayTypeClass Stub_OverlayTypes[64];
static SmudgeTypeClass Stub_Smudges[64];
static ObjectTypeClass Stub_ObjectType;
static TechnoTypeClass Stub_TechnoType;
static CellClass Stub_Cells[MAP_CELL_TOTAL];
static ObjectClass Stub_Objects[64];
static TechnoClass Stub_Technos[64];
static BuildingClass Stub_Buildings[64];
static WeaponTypeClass Stub_Weapons[64];

SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds) { SAFEARRAY *arr=(SAFEARRAY*)malloc(sizeof(SAFEARRAY)); uint32_t elems=(dims>0&&bounds)?bounds[0].cElements:0; uint32_t es=(vt==VT_I4)?sizeof(int):1; arr->vt=vt; arr->dims=dims; arr->cElements=elems; arr->data=calloc(elems?elems:1,es); Stub_SafeArrayCreateCount++; Stub_SafeArrayLastVT=vt; Stub_SafeArrayLastElements=elems; return arr; }
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData) { Stub_SafeArrayAccessCount++; if(Stub_SafeArrayFailAccess) return -1; *ppvData=psa->data; return 0; }
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa) { (void)psa; Stub_SafeArrayUnaccessCount++; return 0; }
CELL Coord_Cell(COORDINATE coord) { (void)coord; return 0; }
int stricmp(const char *a, const char *b) { int r=0; while(a[r]&&b[r]){ char ca=a[r],cb=b[r]; if(ca>='A'&&ca<='Z')ca+=32; if(cb>='A'&&cb<='Z')cb+=32; if(ca!=cb) return (int)(unsigned char)ca-(int)(unsigned char)cb; r++; } return (int)(unsigned char)a[r]-(int)(unsigned char)b[r]; }
char *itoa(int value, char *buffer, int radix) { (void)radix; char tmp[32]; int n=0; unsigned int v=(value<0)?(unsigned int)-value:(unsigned int)value; if(v==0) tmp[n++]='0'; while(v){ tmp[n++]=(char)('0'+(v%10)); v/=10; } int i=0; if(value<0) buffer[i++]='-'; while(n>0) buffer[i++]=tmp[--n]; buffer[i]=0; return buffer; }
uint32_t timeGetTime(void) { return Stub_TimeGetTimeReturn; }
/* Deterministic rand/srand (LCG) so both harness halves observe the
   same sequence: the TU seeds with srand(timeGetTime()) and the stub
   timeGetTime() returns 0. Mirrors cnc_dllinterface_td_srand/rand in
   rust/cnc_dllinterface_td/src/lib.rs exactly. */
static unsigned int dllinterface_td_rand_state = 1;
extern "C" void srand(unsigned int seed) { dllinterface_td_rand_state = seed; }
extern "C" int rand(void)
{
	dllinterface_td_rand_state = dllinterface_td_rand_state * 1103515245u + 12345u;
	return (int)((dllinterface_td_rand_state >> 16) & 0x7FFFu);
}
void _makepath(char *path, const char *drive, const char *dir, const char *fname, const char *ext) { path[0]=0; if(drive&&drive[0]){ path[0]=drive[0]; path[1]=':'; path[2]=0; } if(dir) strcat(path,dir); if(fname) strcat(path,fname); if(ext&&ext[0]){ strcat(path,"."); strcat(path,ext); } }
void Handle_Team(int team, int action) { (void)action; Stub_HandleTeamCount++; Stub_HandleTeamLast=team; }
TechnoTypeClass const *Fetch_Techno_Type(RTTIType t, int id) { (void)t;(void)id; return &Stub_TechnoType; }
void Unselect_All(void) { Stub_UnselectAllCount++; }
COORDINATE Adjacent_Cell(COORDINATE coord, FacingType dir) { (void)dir; return coord; }
CELL Adjacent_Cell(CELL cell, FacingType dir) { (void)dir; return cell; }
ActionType Best_Object_Action(ObjectClass *o) { (void)o; return (ActionType)Stub_BestObjectActionReturn; }
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> &o, ObjectClass *ob) { (void)o;(void)ob; return (ActionType)Stub_BestObjectActionReturn; }
ActionType Best_Object_Action(CELL c) { (void)c; return (ActionType)Stub_BestObjectActionReturn; }
void Set_Scenario_Name(char *buf, int scenario, ScenarioPlayerType p, ScenarioDirType d, ScenarioVarType v) { (void)p;(void)d;(void)v; if(buf) sprintf(buf, "scen%d", scenario); }
bool Read_Scenario_Ini_File(char *a, char *b, const char *c, bool d) { (void)a;(void)b;(void)c;(void)d; Stub_ReadScenarioIniCount++; return Stub_ReadScenarioIniReturn!=0; }
unsigned short Get_Build_Frame_Width(void const *d) { (void)d; return 0; }
unsigned short Get_Build_Frame_Height(void const *d) { (void)d; return 0; }
void Queue_AI(void) { Stub_QueueAICount++; }
int IRandom(int minval, int maxval) { Stub_IRandomLastMin=minval; Stub_IRandomLastMax=maxval; return Stub_IRandomReturn; }
bool Load_Game(int id) { (void)id; Stub_LoadGameCount++; return Stub_LoadGameReturn!=0; }
bool Load_Game(const char *f) { (void)f; Stub_LoadGameCount++; return Stub_LoadGameReturn!=0; }
bool Save_Game(int id, char *d) { (void)id;(void)d; Stub_SaveGameCount++; return Stub_SaveGameReturn!=0; }
bool Save_Game(const char *f, const char *d) { (void)f;(void)d; Stub_SaveGameCount++; return Stub_SaveGameReturn!=0; }
bool Start_Scenario(char *root, bool briefing) { (void)root; (void)briefing; Stub_StartScenarioCount++; return Stub_StartScenarioReturn!=0; }
void Set_Scenario_Difficulty(int difficulty) { Stub_SetDifficultyCount++; Stub_SetDifficultyLast=difficulty; }
void Clear_Scenario(void) { Stub_ClearScenarioCount++; }
BuildingClass *As_Building(TARGET t, bool c) { (void)t;(void)c; return &Stub_Buildings[0]; }
bool Target_Legal(TARGET target) { (void)target; return Stub_TargetLegalReturn!=0; }
TARGET As_Target(CELL cell) { return Build_Target(KIND_CELL, cell); }
TARGET Build_Target(KindType kind, int value) { return (TARGET)(((unsigned)kind<<TARGET_MANTISSA)|((unsigned)value&0xFFF)); }
void Set_Palette(void *palette) { (void)palette; Stub_SetPaletteCount++; }
void Sidebar_Glyphx_AI(HouseClass *h, KeyNumType &i) { (void)h;(void)i; Stub_SidebarAICount++; }
void Sidebar_Glyphx_Recalc(HouseClass *h) { (void)h; Stub_SidebarRecalcCount++; }
void Sidebar_Glyphx_Save(FileClass &file, SidebarGlyphxClass *sidebar) {  }
void Sidebar_Glyphx_Load(FileClass &file, SidebarGlyphxClass *sidebar) {  }
void Sidebar_Glyphx_Code_Pointers(SidebarGlyphxClass *sidebar) {  }
void Sidebar_Glyphx_Decode_Pointers(SidebarGlyphxClass *sidebar) {  }
void Set_Logic_Page(GraphicViewPortClass &page) { (void)page; Stub_SetLogicPageCount++; }
void Play_Movie(char *name) { (void)name; Stub_PlayMovieCount++; }
void Play_Movie(char *name, ThemeType theme) { (void)name;(void)theme; Stub_PlayMovieCount++; }
char *Build_Frame(void const *s, int n, void *b) { (void)s;(void)n; Stub_BuildFrameCount++; return (char*)b; }
int Get_Last_Frame_Length(void) { return 0; }
void Buffer_Frame_To_Page(int x,int y,int w,int h,void *s,GraphicViewPortClass &p,int f) { (void)x;(void)y;(void)w;(void)h;(void)s;(void)p;(void)f; Stub_BufferFrameCount++; }
void Buffer_Frame_To_Page(int x,int y,int w,int h,void *s,GraphicViewPortClass &p,int f,void const *g) { (void)x;(void)y;(void)w;(void)h;(void)s;(void)p;(void)f;(void)g; Stub_BufferFrameCount++; }

/* --- class method recorders --- */
CCFileClass::CCFileClass(char const *filename) { Stub_CCFileCtorCount++; Filename=filename; }
CCFileClass::CCFileClass(void) { Stub_CCFileCtorCount++; }
bool CCFileClass::Is_Available(void) { return false; }
int CCFileClass::Read(void *buffer, int size) { return 0; }
void CCFileClass::Clear_Search_Drives(void) { Stub_ClearSearchDrivesCount++; }
void CCFileClass::Reset_Raw_Path(void) { Stub_ResetRawPathCount++; }
void CCFileClass::Set_Search_Drives(char *path) { Stub_SetSearchDrivesCount++; if(path) strncpy(Stub_SetSearchDrivesLast,path,sizeof(Stub_SetSearchDrivesLast)-1); }
MixFileClass::MixFileClass(char const *filename) { Stub_MixFileCtorCount++; Filename=filename; }
const void * MixFileClass::Retrieve(char const *filename) { Stub_MixFileRetrieveCount++; return 0; }
FileClass::FileClass(char const *filename) { Stub_FileCtorCount++; Filename=filename; }
bool FileClass::Is_Available(void) { return false; }
int32_t FileClass::Read(void *buffer, int32_t size) { return 0; }
int32_t FileClass::Write(void const *buffer, int32_t size) { return 0; }
GraphicBufferClass::GraphicBufferClass(void) { Width=0; Height=0; Buffer=0; }
GraphicBufferClass::GraphicBufferClass(int width, int height) { Width=width; Height=height; Buffer=(unsigned char*)calloc((size_t)(width>0?width:1)*(size_t)(height>0?height:1),1); }
void GraphicBufferClass::Clear(void) { if(Buffer) memset(Buffer,0,(size_t)Width*(size_t)Height); }
unsigned char * GraphicBufferClass::Get_Graphic_Buffer(void) { return Buffer; }
unsigned char * GraphicBufferClass::Get_Buffer(void) { return Buffer; }
int GraphicBufferClass::Get_Width(void) { return Width; }
int GraphicBufferClass::Get_Height(void) { return Height; }
int32_t GraphicBufferClass::Get_Size(void) { return (int32_t)Width*(int32_t)Height; }
GraphicViewPortClass::GraphicViewPortClass(void) { Width=0; Height=0; }
GraphicViewPortClass::GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height) { Width=0; Height=0; }
GraphicBufferClass * GraphicViewPortClass::Get_Graphic_Buffer(void) { return 0; }
void GraphicViewPortClass::Clear(void) {  }
void ObjectTypeClass::Dimensions(int &width, int &height) const { width=0; height=0; }
int TechnoTypeClass::Max_Pips(void) const { return 0; }
int TechnoTypeClass::Time_To_Build(HousesType house) const { return 0; }
ObjectClass * TechnoTypeClass::Create_One_Of(HouseClass *) const { return 0; }
short const * BuildingTypeClass::Occupy_List(bool placement) const { static const short empty_list[1]={0}; return empty_list; }
BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType index) { return Stub_BuildingTypes[((unsigned)index)%64]; }
StructType BuildingTypeClass::From_Name(char const *name) { return STRUCT_NONE; }
UnitTypeClass const & UnitTypeClass::As_Reference(UnitType index) { return Stub_UnitTypes[((unsigned)index)%64]; }
UnitType UnitTypeClass::From_Name(char const *name) { return UNIT_NONE; }
InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType index) { return Stub_InfantryTypes[((unsigned)index)%64]; }
InfantryType InfantryTypeClass::From_Name(char const *name) { return INFANTRY_NONE; }
AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType index) { return Stub_AircraftTypes[((unsigned)index)%64]; }
AircraftType AircraftTypeClass::From_Name(char const *name) { return AIRCRAFT_NONE; }
BulletTypeClass const & BulletTypeClass::As_Reference(BulletType index) { return Stub_BulletTypes[((unsigned)index)%64]; }
void const * OverlayTypeClass::Get_Image_Data(void) const { return 0; }
OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType index) { return Stub_OverlayTypes[((unsigned)index)%64]; }
OverlayType OverlayTypeClass::From_Name(char const *name) { return OVERLAY_NONE; }
void const * SmudgeTypeClass::Get_Image_Data(void) const { return 0; }
SmudgeTypeClass const & SmudgeTypeClass::As_Reference(SmudgeType index) { return Stub_Smudges[((unsigned)index)%64]; }
void * TemplateTypeClass::Get_Image_Data(void) const { return 0; }
short const * TemplateTypeClass::Occupy_List(void) const { static const short empty_list[1]={0}; return empty_list; }
RTTIType ObjectClass::What_Am_I(void) const { return RTTI_NONE; }
COORDINATE ObjectClass::Center_Coord(void) const { return 0; }
COORDINATE ObjectClass::Render_Coord(void) const { return 0; }
ActionType ObjectClass::What_Action(CELL cell) const { return (ActionType)0; }
TARGET ObjectClass::As_Target(void) const { return TARGET_NONE; }
HousesType ObjectClass::Owner(void) const { return HOUSE_NONE; }
ObjectTypeClass const & ObjectClass::Class_Of(void) const { return Stub_ObjectType; }
bool ObjectClass::Is_Techno(void) const { return false; }
bool ObjectClass::Can_Player_Fire(void) const { return false; }
bool ObjectClass::Can_Player_Move(void) const { return false; }
bool ObjectClass::Can_Demolish(void) const { return false; }
bool ObjectClass::Can_Demolish_Unit(void) const { return false; }
bool ObjectClass::Can_Repair(void) const { return false; }
void ObjectClass::Draw_It(int x, int y, WindowNumberType window) {  }
int ObjectClass::Sort_Y(void) const { return 0; }
void ObjectClass::Select(void) {  }
bool ObjectClass::Is_Selected_By_Player(HouseClass *player) const { return false; }
bool ObjectClass::Unlimbo(COORDINATE coord, DirType facing) { return false; }
ResultType ObjectClass::Take_Damage(int &damage, int distance, WarheadType warhead, TechnoClass *source) { return (ResultType)0; }
bool TechnoClass::In_Range(TARGET target, int distance) const { return false; }
bool TechnoClass::In_Radio_Contact(void) const { return false; }
TechnoClass * TechnoClass::Contact_With_Whom(void) const { return 0; }
unsigned int TechnoClass::Get_Flashing_Flags(void) const { return (unsigned int)0; }
TechnoTypeClass const * TechnoClass::Techno_Type_Class(void) const { return &Stub_TechnoType; }
BuildingClass * TechnoClass::Who_Can_Build_Me(bool intheory, bool legal) const { return 0; }
InfantryClass::InfantryClass(void) {  }
InfantryClass::InfantryClass(InfantryType type, HouseClass *house) {  }
InfantryClass::InfantryClass(InfantryType type, HousesType house) {  }
UnitClass::UnitClass(void) {  }
UnitClass::UnitClass(UnitType type, HouseClass *house) {  }
UnitClass::UnitClass(UnitType type, HousesType house) {  }
AircraftClass::AircraftClass(void) {  }
AircraftClass::AircraftClass(AircraftType type, HouseClass *house) {  }
AircraftClass::AircraftClass(AircraftType type, HousesType house) {  }
BuildingClass::BuildingClass(void) {  }
BuildingClass::BuildingClass(BuildingTypeClass const &type, HouseClass *house) {  }
BuildingClass::BuildingClass(BuildingTypeClass const &type, HousesType house) {  }
BuildingClass::BuildingClass(StructType type, HouseClass *house) {  }
BuildingClass::BuildingClass(StructType type, HousesType house) {  }
void BuildingClass::Limbo(void) {  }
void BuildingClass::Repair(int amount) {  }
bool BuildingClass::operator==(StructType type) const { return Class && Class->Type==type; }
bool BuildingClass::operator!=(StructType type) const { return !(*this==type); }
void BuildingClass::Sell_Back(int amount) {  }
AnimClass::AnimClass(void) {  }
AnimClass::AnimClass(AnimType type, CELL cell) {  }
AnimClass::AnimClass(AnimType type, CELL cell, HouseClass *house) {  }
unsigned int AnimClass::Get_Visible_Flags(void) const { return (unsigned int)0; }
bool AnimClass::operator==(AnimType type) const { return false; }
bool AnimClass::operator!=(AnimType type) const { return true; }
OverlayClass::OverlayClass(void) {  }
OverlayClass::OverlayClass(OverlayType type, CELL cell) {  }
int SuperClass::Anim_Stage(void) const { return 0; }
bool SuperClass::Is_Ready(void) const { return false; }
int SuperClass::Get_Recharge_Time(void) const { return 0; }
void SuperClass::Forced_Charge(bool player) {  }
int UnitTrackerClass::Get_Unit_Count(void) const { return 0; }
unsigned int UnitTrackerClass::Get_Unit_Total(int index) const { return 0; }
HouseClass * HouseClass::As_Pointer(HousesType house) { int h=(int)house; if(h<0||h>=HOUSE_COUNT) h=0; return &Stub_Houses[h]; }
void HouseClass::Flag_To_Die(void) {  }
int HouseClass::Available_Money(void) const { return Credits; }
bool HouseClass::Sell_Wall(CELL cell) { return false; }
void HouseClass::Clobber_All(void) {  }
void HouseClass::Init_Data(PlayerColorType color, HousesType house, int credits) {  }
void HouseClass::Make_Ally(HousesType house) {  }
bool HouseClass::Is_Ally(const HouseClass *house) const { return house==this; }
unsigned int HouseClass::Get_Allies(void) const { return 0; }
unsigned int HouseClass::Get_Ally_Flags(void) { return 0; }
bool HouseClass::Manual_Place(BuildingClass *builder, BuildingClass *object) { return false; }
bool HouseClass::Place_Object(RTTIType type, CELL cell) { return false; }
void MapLayerStub::Sort(void) {  }
int MapLayerStub::Count(void) const { return (int)0; }
ObjectClass * MapLayerStub::operator[](int index) const { return 0; }
CellClass & MapClass::operator[](CELL cell) { return Stub_Cells[((unsigned)cell)%MAP_CELL_TOTAL]; }
int MapClass::Cell_Shadow(CELL cell, HouseClass *house) { return (int)0; }
COORDINATE MapClass::Center_Map(void) { return TacticalCoord; }
void MapClass::Compute_Start_Pos(int32_t &x, int32_t &y) {  }
bool MapClass::Coord_To_Pixel(COORDINATE coord, int &x, int &y) { x=0; y=0; return false; }
bool MapClass::In_Radar(CELL cell) const { return false; }
COORDINATE MapClass::Pixel_To_Coord(int x, int y) { return XY_Coord(x,y); }
void MapClass::Select_These(COORDINATE coord1, COORDINATE coord2, bool additive) {  }
CELL MapClass::Set_Cursor_Pos(CELL pos) { return pos; }
void MapClass::Set_Cursor_Shape(short const *list) {  }
void MapClass::Set_Tactical_Position(COORDINATE coord) { Stub_SetTacticalCount++; TacticalCoord=coord; }
void MapClass::Flag_To_Redraw(bool flag) { Stub_FlagRedrawCount++; }
void MapClass::Render(void) { Stub_RenderCount++; }
void MapClass::Input(KeyNumType &input, int x, int y) { Stub_InputCount++; }
void MapClass::Help_Text(int text) {  }
void MapClass::Clean(void) { Stub_CleanCount++; }
bool MapClass::Validate(void) { Stub_ValidateCount++; return true; }
ObjectClass * MapClass::Next_Object(ObjectClass *object) { return 0; }
ObjectClass * MapClass::Prev_Object(ObjectClass *object) { return 0; }
CellClass * MapClass::Get_Cell(CELL cell) { return &Stub_Cells[((unsigned)cell)%MAP_CELL_TOTAL]; }
CellClass * MapClass::Get_Cell(int x, int y) { return &Stub_Cells[((unsigned)XY_Cell(x,y))%MAP_CELL_TOTAL]; }
bool CellClass::Get_Template_Info(char *template_name, int &icon, void *&image_data) { return false; }
CELL CellClass::Cell_Number(void) const { return 0; }
ObjectClass * CellClass::Cell_Object(int x, int y) const { return 0; }
ObjectClass * CellClass::Cell_Occupier(void) const { return 0; }
ObjectClass * CellClass::Cell_Find_Object(RTTIType rtti) const { return 0; }
CellClass * CellClass::Adjacent_Cell(FacingType face) { return this; }
bool CellClass::Is_Visible(HouseClass *house) const { return false; }
bool CellClass::Is_Mapped(HouseClass *house) const { return false; }
bool CellClass::Is_Generally_Clear(bool ignore_cloaked) const { return false; }
LandType CellClass::Land_Type(void) const { return (LandType)0; }
void CellClass::Recalc_Attributes(void) {  }
void CellClass::Redraw_Objects(bool forced) {  }
int CellClass::Reduce_Tiberium(int levels) { return (int)0; }
void CellClass::Reduce_Wall(int damage) {  }
int TacticalClass::Clicked_On(KeyNumType &key, unsigned flags, int x, int y) { return (int)0; }
int TacticalClass::Selection_At_Mouse(unsigned flags, KeyNumType &key) { return (int)0; }
int TacticalClass::Command_Object(unsigned flags, KeyNumType &key) { return (int)0; }
void DisplayClass::Flag_To_Redraw(bool flag) {  }
void LogicClass::Clear_Recently_Created_Bits(void) {  }
void LogicClass::AI(void) {  }
int LogicClass::Count(void) const { return 0; }
ObjectClass * LogicClass::operator[](int index) const { return 0; }
BaseNodeClass * BaseClass::Get_Node(int index) { return 0; }
int FactoryClass::Production_Type(void) const { return 0; }
int FactoryClass::Completion(void) { return 0; }
bool FactoryClass::Has_Completed(void) { return false; }
bool FactoryClass::Is_Building(void) const { return false; }
TechnoClass * FactoryClass::Get_Object(void) const { return 0; }
int FactoryClass::Get_Special_Item(void) const { return 0; }
HouseClass * FactoryClass::Get_House(void) { return 0; }
void FactoryClass::Force_Complete(void) {  }
void SidebarGlyphxClass::Init_Clear(HouseClass *house) {  }
EventClass::EventClass(EventType type, RTTIType rtti, int id) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
EventClass::EventClass(EventType type, int rtti, int id) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
EventClass::EventClass(EventType type, TARGET target) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
EventClass::EventClass(AnimType type, HousesType house, COORDINATE coord, unsigned int allies) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
EventClass::EventClass(TARGET target, MissionType mission) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
EventClass::EventClass(void) { IsExecuted=false; Frame=0; Type=NONE; RTTI=RTTI_NONE; ID=0; }
void EventClass::Execute(void) {  }
DynamicVectorClass<ObjectClass *> & SelectedObjectsType::Raw(HousesType house) { static DynamicVectorClass<ObjectClass *> vec; return vec; }
int SelectedObjectsType::Count(void) const { return 0; }
ObjectClass * SelectedObjectsType::operator[](int index) const { return 0; }
void SelectedObjectsType::Set_Active_Context(HousesType house) {  }
void SelectedObjectsType::Clear_All(void) {  }

/* --- template storage definitions (explicit, header-inline bodies are in stub header) --- */


/* --- TU-local externs declared in dllinterface_td.cpp itself --- */
int Stub_DLLStartupCount = 0;
int Stub_ReallocateShapeCount = 0;
int Stub_ColorCycleCount = 0;
int Stub_WritePCXCount = 0;
struct SoundEffectNameStruct { char const *Name; int Priority; ContextType Where; };
SoundEffectNameStruct SoundEffectName[VOC_COUNT];
char const *Speech[VOX_COUNT];
CELL Views[4];
bool ProgEndCalled = false;
int DLL_Startup(const char *command_line) { (void)command_line; Stub_DLLStartupCount++; return 0; }
void Reallocate_Big_Shape_Buffer(void) { Stub_ReallocateShapeCount++; }
bool Color_Cycle(void) { Stub_ColorCycleCount++; return false; }
bool DisplayClass::IgnoreViewConstraints = false;
TacticalClass DisplayClass::TacButton;
HouseClass::ScreenShakeStub::operator int(void) const { return 0; }
bool Write_PCX_File(char *name, GraphicViewPortClass &pic, unsigned char *palette) { (void)name; (void)pic; (void)palette; Stub_WritePCXCount++; return false; }

