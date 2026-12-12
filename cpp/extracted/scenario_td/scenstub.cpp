#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Recorder/config TU for the scenario closure (Tiberian Dawn). Mirrors
// `rust/cnc_scenario_td/src/lib.rs` record for record.
#include "scenstub.h"

GraphicViewPortClass SeenBuff;
GraphicViewPortClass VisiblePage;
HouseClass * PlayerPtr = NULL;
MapClass Map = {};
CDTimerClass CountDownTimer;
ThemeClass Theme;
OptionsClass Options;
ScoreClass Score;
LogicClass Logic;
BaseClass Base;
BuildingListClass Buildings;
CurrentObjectClass CurrentObject;
SpecialStub Special = {};

int ScenarioInit = 0;
unsigned int Scenario = 0;
ScenarioPlayerType ScenPlayer = SCENPLAYER_NONE;
ScenarioDirType ScenDir = SCENDIR_NONE;
ScenarioVarType ScenVar = SCEN_VAR_NONE;
char ScenarioName[64] = {};
char BriefingText[512] = {};
char IntroMovie[32] = {};
char BriefMovie[32] = {};
char ActionMovie[32] = {};
char WinMovie[32] = {};
char LoseMovie[32] = {};
ThemeType TransitTheme = THEME_NONE;
HousesType Whom = HOUSE_NONE;
bool AreThingiesEnabled = false;
GameType GameToPlay = GAME_NORMAL;
bool GameActive = false;
int RequiredCD = -2;
cnc_long EndCountDown = 0;
int CrateCount = 0;
cnc_long CrateTimer = 0;
bool CrateMaker = false;
cnc_long TutorFlags[2] = {};
StructType SabotagedType = STRUCT_NONE;
int CarryOverMoney = 0;
bool InMainLoop = false;
bool InterpolationPaletteChanged = false;
unsigned char * InterpolationPalette = NULL;
unsigned char * Palette = NULL;
unsigned char * GamePalette = NULL;
char MPlayerGameName[64] = {};
int MPlayerGamesPlayed = 0;
int MPlayerCurGame = 0;
bool PlaybackGame = false;
bool RunningAsDLL = false;
int PreserveVQAScreen = 0;

static unsigned char PaletteBuf[768] = {};
static unsigned char GamePaletteBuf[768] = {};
static HouseClass PlayerHouse = {};
static HouseTypeClass PlayerHouseType = {};

static BuildingClass BuildingTable[16] = {};
static BuildingClass * BuildingPtrs[16] = {};
static int BuildingCountReg = 0;
static BaseNodeClass BaseNodeTable[16] = {};
static BaseNodeClass * BaseNodePtrs[16] = {};
static int BaseNodeCountReg = 0;

static InfantryTypeClass InfantryTypeTable[32] = {};
static AircraftTypeClass AircraftTypeTable[8] = {};
static BuildingTypeClass BuildingTypeTable[64] = {};
static UnitTypeClass UnitTypeTable[32] = {};

struct CNC_Scenario_Record {
	int DebugString_Calls;
	char DebugString_Last[128];
	int PlayMovie_Calls;
	char PlayMovie_LastName[32];
	int PlayMovie_LastTheme;
	int PlayMovie_LastHasTheme;
	int ThemeQueue_Calls;
	int ThemeQueue_LastTheme;
	int OptionsSet_Calls;
	int ReadScenarioIni_Calls;
	int ReadScenarioIni_Return;
	char ReadScenarioIni_LastRoot[64];
	int SetScenarioName_Calls;
	unsigned SetScenarioName_LastScenario;
	int SetScenarioName_LastPlayer;
	int SetScenarioName_LastDir;
	int SetScenarioName_LastVar;
	int AssignHandicap_Calls;
	int AssignHandicap_LastDiff;
	int MapSetView_Calls;
	int MapSetView_Last0;
	int MapSetView_Last1;
	int MapSetView_Last2;
	int MapSetView_Last3;
	int MapGetTabHeight_Calls;
	int MapGetTabHeight_Return;
	int MapSetDefaultMouse_Calls;
	int MapSetDefaultMouse_Last;
	int MapFlagRedraw_Calls;
	int MapFlagRedraw_Last;
	int MapPlayerNames_Calls;
	int MapPlayerNames_Last;
	int MapInitClear_Calls;
	int MapRender_Calls;
	int TimerSet_Calls;
	int TimerSet_LastValue;
	int TimerTime_Calls;
	int TimerTime_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int StopSpeaking_Calls;
	int IsSpeaking_Calls;
	int IsSpeaking_Return;
	int CallBack_Calls;
	int FancyText_Calls;
	int FancyText_LastText;
	int FancyText_LastX;
	int FancyText_LastY;
	unsigned FancyText_LastFore;
	unsigned FancyText_LastBack;
	int FancyText_LastFlags;
	int SetLogicPage_Calls;
	int SetLogicPage_IsSeenBuff;
	int HideMouse_Calls;
	int ShowMouse_Calls;
	int GetMouseState_Calls;
	int GetMouseState_Return;
	int SetPalette_Calls;
	int SetPalette_LastNull;
	int FadePalette_Calls;
	int FadePalette_LastSpeed;
	int KeyboardClear_Calls;
	int MsgBox_Calls;
	int MsgBox_LastMsg;
	int MsgBox_LastB1;
	int MsgBox_LastB2;
	char MsgBox_LastText[128];
	int MsgBox_Return;
	int CCFileCtor_Calls;
	int CCFileAvail_Calls;
	int CCFileAvail_Return;
	int GlyphCalls;
	char Glyph_Last[128];
	int ProgEnd_Calls;
	char ProgEnd_Last[128];
	int ExitCalls;
	int Exit_LastCode;
	int EndingGDI_Calls;
	int EndingNod_Calls;
	int MapSelection_Calls;
	int MultiScore_Calls;
	int ScoreInit_Calls;
	int ScorePresentation_Calls;
	int LogicInit_Calls;
	int BaseInit_Calls;
	int BaseNodeDelete_Calls;
	int BaseNodeDelete_LastIndex;
	int CurrentObjectClear_Calls;
	int InvalidateIcons_Calls;
	int BuildingLimbo_Calls;
	int BuildingUpdateBuildables_Calls;
	int InfantryAsRef_Calls;
	int AircraftAsRef_Calls;
	int BuildingAsRef_Calls;
	int UnitAsRef_Calls;
	int ClassInitCalls[16];
};

static CNC_Scenario_Record Record = {};

static void CopyStr(char *dst, char const *src, int cap)
{
	if (!src) src = "";
	strncpy(dst, src, (size_t)(cap - 1));
	dst[cap - 1] = '\0';
}

void GraphicViewPortClass::Clear(void) {}

void HouseClass::Assign_Handicap(DiffType difficulty)
{
	Record.AssignHandicap_Calls++;
	Record.AssignHandicap_LastDiff = (int)difficulty;
}

void CDTimerClass::Set(int duration)
{
	Record.TimerSet_Calls++;
	Record.TimerSet_LastValue = duration;
}

bool CDTimerClass::Time(void)
{
	Record.TimerTime_Calls++;
	if (Record.TimerTime_Return > 0) {
		Record.TimerTime_Return--;
		return true;
	}
	return false;
}

void ThemeClass::Queue_Song(ThemeType theme)
{
	Record.ThemeQueue_Calls++;
	Record.ThemeQueue_LastTheme = (int)theme;
}

void OptionsClass::Set(void)
{
	Record.OptionsSet_Calls++;
}

void ScoreClass::Init(void) { Record.ScoreInit_Calls++; }
void ScoreClass::Presentation(void) { Record.ScorePresentation_Calls++; }
void LogicClass::Init(void) { Record.LogicInit_Calls++; }

void MapClass::Set_View_Dimensions(int x, int y, int w, int h)
{
	Record.MapSetView_Calls++;
	Record.MapSetView_Last0 = x;
	Record.MapSetView_Last1 = y;
	Record.MapSetView_Last2 = w;
	Record.MapSetView_Last3 = h;
}

int MapClass::Get_Tab_Height(void)
{
	Record.MapGetTabHeight_Calls++;
	return Record.MapGetTabHeight_Return;
}

void MapClass::Set_Default_Mouse(MouseType mouse)
{
	Record.MapSetDefaultMouse_Calls++;
	Record.MapSetDefaultMouse_Last = (int)mouse;
}

void MapClass::Flag_To_Redraw(bool flag)
{
	Record.MapFlagRedraw_Calls++;
	Record.MapFlagRedraw_Last = flag ? 1 : 0;
}

void MapClass::Player_Names(int flag)
{
	Record.MapPlayerNames_Calls++;
	Record.MapPlayerNames_Last = flag;
}

void MapClass::Init_Clear(void) { Record.MapInitClear_Calls++; }
void MapClass::Render(void) { Record.MapRender_Calls++; }

int BaseNodeListClass::Count(void) { return BaseNodeCountReg; }

void BaseNodeListClass::Delete(int index)
{
	Record.BaseNodeDelete_Calls++;
	Record.BaseNodeDelete_LastIndex = index;
	if (index >= 0 && index < BaseNodeCountReg) {
		for (int i = index; i + 1 < BaseNodeCountReg; i++) BaseNodePtrs[i] = BaseNodePtrs[i + 1];
		BaseNodeCountReg--;
	}
}

BaseNodeClass * BaseClass::Get_Node(int index)
{
	if (index < 0 || index >= BaseNodeCountReg) return NULL;
	return BaseNodePtrs[index];
}

void BaseClass::Init(void) { Record.BaseInit_Calls++; }

void BuildingClass::Update_Buildables(void) { Record.BuildingUpdateBuildables_Calls++; }

void BuildingClass::Limbo(void)
{
	Record.BuildingLimbo_Calls++;
	IsInLimbo = 1;
}

int BuildingListClass::Count(void) { return BuildingCountReg; }

BuildingClass * BuildingListClass::Ptr(int index)
{
	if (index < 0 || index >= BuildingCountReg) return NULL;
	return BuildingPtrs[index];
}

BuildingTypeClass & BuildingTypeClass::As_Reference(StructType type)
{
	Record.BuildingAsRef_Calls++;
	int index = (int)type;
	if (index < 0 || index >= 64) index = 0;
	return BuildingTypeTable[index];
}

UnitTypeClass & UnitTypeClass::As_Reference(UnitType type)
{
	Record.UnitAsRef_Calls++;
	int index = (int)type;
	if (index < 0 || index >= 32) index = 0;
	return UnitTypeTable[index];
}

AircraftTypeClass & AircraftTypeClass::As_Reference(AircraftType type)
{
	Record.AircraftAsRef_Calls++;
	int index = (int)type;
	if (index < 0 || index >= 8) index = 0;
	return AircraftTypeTable[index];
}

InfantryTypeClass & InfantryTypeClass::As_Reference(InfantryType type)
{
	Record.InfantryAsRef_Calls++;
	int index = (int)type;
	if (index < 0 || index >= 32) index = 0;
	return InfantryTypeTable[index];
}

void HouseClass::Init(void) { Record.ClassInitCalls[0]++; }
void ObjectClass::Init(void) { Record.ClassInitCalls[1]++; }
void TeamTypeClass::Init(void) { Record.ClassInitCalls[2]++; }
void TeamClass::Init(void) { Record.ClassInitCalls[3]++; }
void TriggerClass::Init(void) { Record.ClassInitCalls[4]++; }
void AircraftClass::Init(void) { Record.ClassInitCalls[5]++; }
void AnimClass::Init(void) { Record.ClassInitCalls[6]++; }
void BuildingClass::Init(void) { Record.ClassInitCalls[7]++; }
void BulletClass::Init(void) { Record.ClassInitCalls[8]++; }
void InfantryClass::Init(void) { Record.ClassInitCalls[9]++; }
void OverlayClass::Init(void) { Record.ClassInitCalls[10]++; }
void SmudgeClass::Init(void) { Record.ClassInitCalls[11]++; }
void TemplateClass::Init(void) { Record.ClassInitCalls[12]++; }
void TerrainClass::Init(void) { Record.ClassInitCalls[13]++; }
void UnitClass::Init(void) { Record.ClassInitCalls[14]++; }
void FactoryClass::Init(void) { Record.ClassInitCalls[15]++; }

void CurrentObjectClass::Clear_All(void) { Record.CurrentObjectClear_Calls++; }

void Keyboard::Clear(void) { Record.KeyboardClear_Calls++; }

CCMessageBox::CCMessageBox(void) {}
CCMessageBox::CCMessageBox(int) {}

int CCMessageBox::Process(int msg, int b1, int b2)
{
	Record.MsgBox_Calls++;
	Record.MsgBox_LastMsg = msg;
	Record.MsgBox_LastB1 = b1;
	Record.MsgBox_LastB2 = b2;
	Record.MsgBox_LastText[0] = '\0';
	return Record.MsgBox_Return;
}

int CCMessageBox::Process(char const * msg, int b1, int b2)
{
	Record.MsgBox_Calls++;
	Record.MsgBox_LastMsg = -99;
	Record.MsgBox_LastB1 = b1;
	Record.MsgBox_LastB2 = b2;
	CopyStr(Record.MsgBox_LastText, msg, 128);
	return Record.MsgBox_Return;
}

CCFileClass::CCFileClass(char const *)
{
	Record.CCFileCtor_Calls++;
}

bool CCFileClass::Is_Available(void)
{
	Record.CCFileAvail_Calls++;
	return Record.CCFileAvail_Return != 0;
}

void CCDebugString(char const * text)
{
	Record.DebugString_Calls++;
	CopyStr(Record.DebugString_Last, text, 128);
}

void Play_Movie(char const * name)
{
	Record.PlayMovie_Calls++;
	CopyStr(Record.PlayMovie_LastName, name, 32);
	Record.PlayMovie_LastHasTheme = 0;
	Record.PlayMovie_LastTheme = -99;
}

void Play_Movie(char const * name, ThemeType theme)
{
	Record.PlayMovie_Calls++;
	CopyStr(Record.PlayMovie_LastName, name, 32);
	Record.PlayMovie_LastHasTheme = 1;
	Record.PlayMovie_LastTheme = (int)theme;
}

bool Read_Scenario_Ini(char * root)
{
	Record.ReadScenarioIni_Calls++;
	CopyStr(Record.ReadScenarioIni_LastRoot, root, 64);
	return Record.ReadScenarioIni_Return != 0;
}

void Set_Scenario_Name(char * buffer, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	Record.SetScenarioName_Calls++;
	Record.SetScenarioName_LastScenario = scenario;
	Record.SetScenarioName_LastPlayer = (int)player;
	Record.SetScenarioName_LastDir = (int)dir;
	Record.SetScenarioName_LastVar = (int)var;
	sprintf(buffer, "S%u-%d-%d-%d", scenario, (int)player, (int)dir, (int)var);
}

void GDI_Ending(void) { Record.EndingGDI_Calls++; }
void Nod_Ending(void) { Record.EndingNod_Calls++; }
void Map_Selection(void) { Record.MapSelection_Calls++; }
void Multi_Score_Presentation(void) { Record.MultiScore_Calls++; }

void Prog_End(char const * message)
{
	Record.ProgEnd_Calls++;
	CopyStr(Record.ProgEnd_Last, message, 128);
}

void Fade_Palette_To(unsigned char *, int speed, void (*)(void))
{
	Record.FadePalette_Calls++;
	Record.FadePalette_LastSpeed = speed;
}

void Call_Back(void) { Record.CallBack_Calls++; }
void Show_Mouse(void) { Record.ShowMouse_Calls++; }
void Hide_Mouse(void) { Record.HideMouse_Calls++; }

int Get_Mouse_State(void)
{
	Record.GetMouseState_Calls++;
	return Record.GetMouseState_Return;
}

void Set_Palette(unsigned char * palette)
{
	Record.SetPalette_Calls++;
	Record.SetPalette_LastNull = palette ? 0 : 1;
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	Record.SetLogicPage_Calls++;
	Record.SetLogicPage_IsSeenBuff = (&page == &SeenBuff) ? 1 : 0;
}

void Invalidate_Cached_Icons(void) { Record.InvalidateIcons_Calls++; }

void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back, int flags)
{
	Record.FancyText_Calls++;
	Record.FancyText_LastText = text;
	Record.FancyText_LastX = x;
	Record.FancyText_LastY = y;
	Record.FancyText_LastFore = fore;
	Record.FancyText_LastBack = back;
	Record.FancyText_LastFlags = flags;
}

void Speak(int vox)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = vox;
}

void Stop_Speaking(void) { Record.StopSpeaking_Calls++; }

bool Is_Speaking(void)
{
	Record.IsSpeaking_Calls++;
	return Record.IsSpeaking_Return != 0;
}

void GlyphX_Debug_Print(char const * text)
{
	Record.GlyphCalls++;
	CopyStr(Record.Glyph_Last, text, 128);
}

extern "C" {

void CNC_Scenario_Record_Reset(void)
{
	CNC_Scenario_Record empty = {};
	empty.ReadScenarioIni_Return = 1;
	Record = empty;
	Palette = PaletteBuf;
	GamePalette = GamePaletteBuf;
	InterpolationPalette = NULL;
	PlayerHouseType.House = HOUSE_GOOD;
	PlayerHouse.Class = &PlayerHouseType;
	PlayerHouse.ActLike = HOUSE_GOOD;
	PlayerHouse.Credits = 0;
	PlayerHouse.NukePieces = 0;
	PlayerPtr = &PlayerHouse;
	ScenarioInit = 0;
	Scenario = 0;
	ScenPlayer = SCENPLAYER_NONE;
	ScenDir = SCENDIR_NONE;
	ScenVar = SCEN_VAR_NONE;
	ScenarioName[0] = '\0';
	BriefingText[0] = '\0';
	IntroMovie[0] = '\0';
	BriefMovie[0] = '\0';
	ActionMovie[0] = '\0';
	WinMovie[0] = '\0';
	LoseMovie[0] = '\0';
	TransitTheme = THEME_NONE;
	Whom = HOUSE_NONE;
	AreThingiesEnabled = false;
	GameToPlay = GAME_NORMAL;
	GameActive = false;
	RequiredCD = -2;
	EndCountDown = 0;
	CrateCount = 0;
	CrateTimer = 0;
	CrateMaker = false;
	TutorFlags[0] = 0;
	TutorFlags[1] = 0;
	SabotagedType = STRUCT_NONE;
	CarryOverMoney = 0;
	InMainLoop = false;
	InterpolationPaletteChanged = false;
	MPlayerGameName[0] = '\0';
	MPlayerGamesPlayed = 0;
	MPlayerCurGame = 0;
	PlaybackGame = false;
	RunningAsDLL = false;
	PreserveVQAScreen = 0;
	Special.IsJurassic = 0;
	Special.ModernBalance = 0;
	Map.TacPixelX = 0;
	Map.TacPixelY = 0;
	Map.TacLeptonWidth = 0;
	Map.TacLeptonHeight = 0;
	Map.MapCellWidth = 0;
	Map.MapCellHeight = 0;
	BuildingCountReg = 0;
	BaseNodeCountReg = 0;
	for (int i = 0; i < 16; i++) {
		BuildingTable[i] = BuildingClass();
		BuildingPtrs[i] = NULL;
	}
	for (int i = 0; i < 16; i++) {
		BaseNodeTable[i] = BaseNodeClass();
		BaseNodePtrs[i] = NULL;
	}
	for (int i = 0; i < 32; i++) InfantryTypeTable[i] = InfantryTypeClass();
	for (int i = 0; i < 8; i++) AircraftTypeTable[i] = AircraftTypeClass();
	for (int i = 0; i < 64; i++) BuildingTypeTable[i] = BuildingTypeClass();
	for (int i = 0; i < 32; i++) UnitTypeTable[i] = UnitTypeClass();
}

const CNC_Scenario_Record *CNC_Scenario_Record_Get(void)
{
	return &Record;
}

void CNC_Scenario_SetReadIniReturn(int value) { Record.ReadScenarioIni_Return = value; }
void CNC_Scenario_SetTimerTimeReturn(int value) { Record.TimerTime_Return = value; }
void CNC_Scenario_SetIsSpeakingReturn(int value) { Record.IsSpeaking_Return = value; }
void CNC_Scenario_SetMouseStateReturn(int value) { Record.GetMouseState_Return = value; }
void CNC_Scenario_SetMsgBoxReturn(int value) { Record.MsgBox_Return = value; }
void CNC_Scenario_SetCCFileAvailReturn(int value) { Record.CCFileAvail_Return = value; }
void CNC_Scenario_SetTabHeightReturn(int value) { Record.MapGetTabHeight_Return = value; }

void CNC_Scenario_SetScenario(unsigned value) { Scenario = value; }
void CNC_Scenario_SetScenPlayer(int value) { ScenPlayer = (ScenarioPlayerType)value; }
void CNC_Scenario_SetScenDir(int value) { ScenDir = (ScenarioDirType)value; }
void CNC_Scenario_SetScenVar(int value) { ScenVar = (ScenarioVarType)value; }
void CNC_Scenario_SetScenarioName(const char *text) { CopyStr(ScenarioName, text, 64); }
void CNC_Scenario_SetBriefingText(const char *text) { CopyStr(BriefingText, text, 512); }
void CNC_Scenario_SetIntroMovie(const char *text) { CopyStr(IntroMovie, text, 32); }
void CNC_Scenario_SetBriefMovie(const char *text) { CopyStr(BriefMovie, text, 32); }
void CNC_Scenario_SetActionMovie(const char *text) { CopyStr(ActionMovie, text, 32); }
void CNC_Scenario_SetWinMovie(const char *text) { CopyStr(WinMovie, text, 32); }
void CNC_Scenario_SetLoseMovie(const char *text) { CopyStr(LoseMovie, text, 32); }
void CNC_Scenario_SetTransitTheme(int value) { TransitTheme = (ThemeType)value; }
void CNC_Scenario_SetWhom(int value) { Whom = (HousesType)value; }
void CNC_Scenario_SetAreThingiesEnabled(int value) { AreThingiesEnabled = value != 0; }
void CNC_Scenario_SetGameToPlay(int value) { GameToPlay = (GameType)value; }
void CNC_Scenario_SetGameActive(int value) { GameActive = value != 0; }
void CNC_Scenario_SetRequiredCD(int value) { RequiredCD = value; }
void CNC_Scenario_SetTutorFlags(cnc_long a, cnc_long b) { TutorFlags[0] = a; TutorFlags[1] = b; }
void CNC_Scenario_SetSabotagedType(int value) { SabotagedType = (StructType)value; }
void CNC_Scenario_SetInMainLoop(int value) { InMainLoop = value != 0; }
void CNC_Scenario_SetPlaybackGame(int value) { PlaybackGame = value != 0; }
void CNC_Scenario_SetRunningAsDLL(int value) { RunningAsDLL = value != 0; }
void CNC_Scenario_SetMPlayerGameName(const char *text) { CopyStr(MPlayerGameName, text, 64); }
void CNC_Scenario_SetMPlayerGamesPlayed(int value) { MPlayerGamesPlayed = value; }
void CNC_Scenario_SetMPlayerCurGame(int value) { MPlayerCurGame = value; }
void CNC_Scenario_SetSpecial(int jurassic, int modern) { Special.IsJurassic = (unsigned)jurassic; Special.ModernBalance = (unsigned)modern; }
void CNC_Scenario_SetPlayerHouse(int value) { PlayerHouseType.House = (HousesType)value; }
void CNC_Scenario_SetPlayerActLike(int value) { PlayerHouse.ActLike = (HousesType)value; }
void CNC_Scenario_SetPlayerCredits(int value) { PlayerHouse.Credits = value; }
void CNC_Scenario_SetPlayerNukePieces(int value) { PlayerHouse.NukePieces = value; }
void CNC_Scenario_SetMapTac(int x, int y, int w, int h) { Map.TacPixelX = x; Map.TacPixelY = y; Map.TacLeptonWidth = w; Map.TacLeptonHeight = h; }
void CNC_Scenario_SetMapCellSize(int w, int h) { Map.MapCellWidth = w; Map.MapCellHeight = h; }

int CNC_Scenario_RegisterBuilding(int in_limbo, int house_is_player, int struct_type)
{
	if (BuildingCountReg >= 16) return -1;
	int id = BuildingCountReg++;
	BuildingClass &b = BuildingTable[id];
	b.IsInLimbo = (unsigned)in_limbo;
	b.House = house_is_player ? &PlayerHouse : NULL;
	b.Class = &BuildingTypeTable[struct_type];
	BuildingTypeTable[struct_type].Type = (StructType)struct_type;
	BuildingPtrs[id] = &b;
	return id;
}

int CNC_Scenario_BuildingIsInLimbo(int id) { return (int)BuildingTable[id].IsInLimbo; }

int CNC_Scenario_RegisterBaseNode(int struct_type)
{
	if (BaseNodeCountReg >= 16) return -1;
	int id = BaseNodeCountReg++;
	BaseNodeTable[id].Type = (StructType)struct_type;
	BaseNodePtrs[id] = &BaseNodeTable[id];
	return id;
}

int CNC_Scenario_BaseNodeCount(void) { return BaseNodeCountReg; }

void CNC_Scenario_SetInfantryType(int index, int fraidy, int avoiding)
{
	InfantryTypeTable[index].IsFraidyCat = fraidy != 0;
	InfantryTypeTable[index].IsAvoidingTiberium = avoiding != 0;
}

int CNC_Scenario_GetInfantryAvoiding(int index) { return InfantryTypeTable[index].IsAvoidingTiberium ? 1 : 0; }
void CNC_Scenario_SetAircraftPrimary(int index, int primary) { AircraftTypeTable[index].Primary = (WeaponType)primary; }
int CNC_Scenario_GetAircraftPrimary(int index) { return (int)AircraftTypeTable[index].Primary; }
void CNC_Scenario_SetBuildingMaxStrength(int index, int value) { BuildingTypeTable[index].MaxStrength = value; }
int CNC_Scenario_GetBuildingMaxStrength(int index) { return BuildingTypeTable[index].MaxStrength; }
void CNC_Scenario_SetUnitPre(int index, cnc_ulong value) { UnitTypeTable[index].Pre = value; }
cnc_ulong CNC_Scenario_GetUnitPre(int index) { return UnitTypeTable[index].Pre; }

unsigned int CNC_Scenario_GetScenario(void) { return Scenario; }
int CNC_Scenario_GetRequiredCD(void) { return RequiredCD; }
int CNC_Scenario_GetCarryOverMoney(void) { return CarryOverMoney; }
int CNC_Scenario_GetMPlayerGamesPlayed(void) { return MPlayerGamesPlayed; }
int CNC_Scenario_GetMPlayerCurGame(void) { return MPlayerCurGame; }
int CNC_Scenario_GetGameActive(void) { return GameActive ? 1 : 0; }
int CNC_Scenario_GetSabotagedType(void) { return (int)SabotagedType; }
cnc_long CNC_Scenario_GetTutorFlag(int index) { return TutorFlags[index]; }
int CNC_Scenario_GetPlayerCredits(void) { return PlayerHouse.Credits; }
int CNC_Scenario_GetPlayerNukePieces(void) { return PlayerHouse.NukePieces; }
const char *CNC_Scenario_GetScenarioName(void) { return ScenarioName; }
const char *CNC_Scenario_GetMPlayerGameName(void) { return MPlayerGameName; }

} /* extern "C" */
