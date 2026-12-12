#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Recorder definitions for the `sidebar` closure -- see sidebarstub.h.
//
// Translated with the unit (rules pattern): the Rust half runs this same
// file, so factory/house/techno/event/display behaviour cannot drift
// between sides. `Map` itself is defined here; its SidebarClass base is
// default-constructed by the harness-visible statics only.
#include "sidebar_td.h"

bool Debug_Map = false;
bool ScenarioInit = false;
bool RunningAsDLL = false;
int SidebarRedraws = 0;
int WindowList[9][9];
TheaterType LastTheater = THEATER_NONE;
int TacticalCoord = 0;

char const * const SpecialWeaponFile[SPC_COUNT] = {
	"ION", "ATOM", "BOMB", ""
};

SessionStub Session = { 0, 0 };
HouseClass *PlayerPtr = 0;
int PowWidth = 0;
GameType GameToPlay = GAME_NORMAL;
int PlaybackGame = 0;
void const * Font6Ptr = (void const *)(cnc_ulong)0xF00000;
int FontXSpacing = 0;
bool IsTheaterShape = false;
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};
static int StubResolutionFactor = 0;
static void const * StubCurrentFont = (void const *)(cnc_ulong)0xF00000;
static int StubBuildingIsWall = 0;
static char StubFadingName[256];
static cnc_ulong StubHiresCounter = 0x100000;
static cnc_ulong StubMixCounter = 0x200000;
int const SpecialWeaponHelp[SPC_COUNT] = {
	TXT_NONE, TXT_ION_CANNON, TXT_NUKE_STRIKE, TXT_AIR_STRIKE
};

static int SpeakCount = 0;
static int SpeakLast = -1;
static int SoundCount = 0;
static int SoundLast = -1;
static int ManualPlaceCount = 0;
static int SetDefaultMouseCount = 0;
static int SetDefaultMouseLast = -1;
static int SetDefaultMouseLastHide = 0;
static int UnselectAllCount = 0;
static int CoordCellCount = 0;
static int CoordCellLast = 0;
static int ZoomedFlag = 0;
static int SpyNextFlag = 0;
static int SpyingFlag = 0;
static int PlayerNamesFlag = 0;
static int PlayerNamesCount = 0;
static int PlayerNamesLast = 0;
static int ZoomModeCount = 0;
static int ZoomModeLast = 0;
static int BStartCount = 0;
static int BEndCount = 0;
static int BenchLast = -1;
static int IsZoomableFlag = 0;

static int PowerOneTimeCount = 0;
static int PowerInitClearCount = 0;
static int PowerInitIOCount = 0;
static int PowerInitTheaterCount = 0;
static int PowerInitTheaterLast = -99;
static int PowerDrawItCount = 0;
static int PowerDrawItLast = 0;
static int PowerAICount = 0;
static int PowerRefreshCount = 0;
static int FlagRedrawCount = 0;
static int FlagRedrawLast = 0;
static int AddButtonCount = 0;
static cnc_ulong AddButtonLast = 0;
static int RemoveButtonCount = 0;
static cnc_ulong RemoveButtonLast = 0;
static int ViewDimsCount = 0;
static int ViewDimsLastX = 0;
static int ViewDimsLastY = 0;
static int ViewDimsLastW = 0;
static int ViewDimsLastH = 0;
static int HelpTextCount = 0;
static int HelpTextLastText = -99;
static int HelpTextLastX = 0;
static int HelpTextLastY = 0;
static int HelpTextLastColor = 0;
static int HelpTextLastTry = 0;
static int HelpTextLastStrSum = 0;
static int HelpTextLastStrLen = 0;
static int RepairModeCount = 0;
static int RepairModeLast = 0;
static int SellModeCount = 0;
static int SellModeLast = 0;

int Stub_Gadget_Zap_Count = 0;
int Stub_Gadget_Flag_Redraw_Count = 0;
int Stub_Control_Action_Count = 0;
int Stub_Shape_Draw_Count = 0;
cnc_ulong Stub_Shape_Last_Data = 0;

static int OverrideMouseCount = 0;
static int OverrideMouseLast = -1;
static int OverrideMouseLastHide = 0;
static int SetCostCount = 0;
static int SetCostLast = 0;
static int SetCursorCount = 0;
static int SetCursorLast = 0;

static int DrawCount = 0;
static cnc_ulong DrawLastShape = 0;
static int DrawLastNum = 0;
static int DrawLastX = 0;
static int DrawLastY = 0;
static int DrawLastWindow = 0;
static int DrawLastFlags = 0;
static int DrawLastHasRemap = 0;
static int DrawLastHasTrans = 0;

static char MFCDNames[64][32];
static int MFCDSlotCount = 0;
static int MFCDCount = 0;
static int MFCDLastLen = 0;
static int MFCDLastChecksum = 0;

static int TranslucentCount = 0;
static int TranslucentLastCount = 0;
static int TranslucentLastDestNonnull = 0;
static int TranslucentLastCycleSum = 0;
static int FadingCount = 0;
static int FadingLastColor = 0;
static int FadingLastFrac = 0;
static int LockCount = 0;
static int UnlockCount = 0;
static int LockResult = 1;

static TechnoTypeClass StubTech;
static int StubTechPresent = 0;
static int StubTechCanBuild = 0;
static FactoryClass StubFactory;
static int StubFactoryPresent = 0;
static int StubHackPrevented = 0;
static BuildingClass StubBuilder;
static int StubBuilderPresent = 0;
static FactoryClass FactoryPool[64];
static RemapControlType StubScheme = { 7 };

void const * ObjectTypeClass::PipShapes = (void const *)(cnc_ulong)0x9110000;

FactoryListClass Factories;
EventListClass OutList;
GraphicViewPortClass SeenBuff;
GraphicViewPortClass *LogicPage = &SeenBuff;
static GraphicViewPortClass OtherPage;

PaletteClass OriginalPalette;
PaletteClass GamePalette;

DisplayStubClass Map;

void Speak(VoxType vox)
{
	SpeakLast = (int)vox;
	SpeakCount++;
}

void Sound_Effect(VocType voc)
{
	SoundLast = (int)voc;
	SoundCount++;
}

void Set_Default_Mouse(MouseType mouse, bool hide)
{
	SetDefaultMouseLast = (int)mouse;
	SetDefaultMouseLastHide = hide ? 1 : 0;
	SetDefaultMouseCount++;
}

void Unselect_All(void)
{
	UnselectAllCount++;
}

CELL Coord_Cell(int coord)
{
	CoordCellLast = coord;
	CoordCellCount++;
	return(coord);
}

bool Is_Zoomed(void) { return(ZoomedFlag != 0); }
bool Spy_Next_House(void) { return(SpyNextFlag != 0); }
bool Spying_On_House(void) { return(SpyingFlag != 0); }
bool Is_Player_Names(void) { return(PlayerNamesFlag != 0); }

void Player_Names(int on)
{
	PlayerNamesLast = on;
	PlayerNamesCount++;
	PlayerNamesFlag = on;
}

void Zoom_Mode(CELL cell)
{
	ZoomModeLast = (int)cell;
	ZoomModeCount++;
}

void BStart(BenchType bench)
{
	BenchLast = (int)bench;
	BStartCount++;
}

void BEnd(BenchType bench)
{
	BenchLast = (int)bench;
	BEndCount++;
}

void _makepath(char * fullname, char const * drive, char const * dir, char const * name, char const * ext)
{
	char *p = fullname;
	if (drive) { strcpy(p, drive); p += strlen(p); }
	if (dir) { strcpy(p, dir); p += strlen(p); }
	if (name) { strcpy(p, name); p += strlen(p); }
	if (ext) { strcpy(p, ext); }
}

static unsigned char StubIOBuffer[16384];
static int StubIOLen = 0;

int Straw::Get(void * buf, int len)
{
	int n = len;
	if (n > StubIOLen) {
		n = StubIOLen;
	}
	if (n > 0 && buf) {
		memcpy(buf, StubIOBuffer, (size_t)n);
	}
	return(n);
}

void Pipe::Put(void const * buf, int len)
{
	int n = len;
	if (n > (int)sizeof(StubIOBuffer)) {
		n = (int)sizeof(StubIOBuffer);
	}
	if (n > 0 && buf) {
		memcpy(StubIOBuffer, buf, (size_t)n);
	}
	StubIOLen = n;
}

RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	return(&StubScheme);
}

TechnoClass * FactoryClass::Get_Object(void)
{
	if (ObjectRTTI < 0) {
		return(0);
	}
	Obj.Type = (RTTIType)ObjectRTTI;
	return(&Obj);
}

void FactoryClass::Abandon(void)
{
	AbandonCount++;
}

BuildingClass * TechnoClass::Who_Can_Build_Me(bool a, bool b)
{
	(void)a;
	(void)b;
	if (StubBuilderPresent) {
		return(&StubBuilder);
	}
	return(0);
}

FactoryClass * FactoryListClass::Raw_Ptr(int id)
{
	if (id < 0 || id >= 64) {
		return(0);
	}
	return(&FactoryPool[id]);
}

void * TechnoTypeClass::Who_Can_Build_Me(bool a, bool b, HousesType house) const
{
	(void)a;
	(void)b;
	(void)house;
	if (StubTechCanBuild) {
		return((void *)&StubTech);
	}
	return(0);
}

TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)
{
	(void)type;
	(void)id;
	if (StubTechPresent) {
		return(&StubTech);
	}
	return(0);
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	static HouseClass houses[16];
	static HouseTypeStub types[16];
	static int init[16];
	int idx = (int)house;
	if (idx < 0 || idx >= 16) {
		return(0);
	}
	if (!init[idx]) {
		types[idx].House = house;
		houses[idx].Class = &types[idx];
		init[idx] = 1;
	}
	return(&houses[idx]);
}

void * HouseClass::Remap_Table(bool a, int remap)
{
	(void)a;
	return((void *)(cnc_ulong)(0x10000 + remap));
}

FactoryClass * HouseClass::Fetch_Factory(RTTIType type)
{
	(void)type;
	if (StubFactoryPresent) {
		return(&StubFactory);
	}
	return(0);
}

bool HouseClass::Is_Hack_Prevented(RTTIType type, int id)
{
	(void)type;
	(void)id;
	return(StubHackPrevented != 0);
}

void HouseClass::Manual_Place(BuildingClass * builder, BuildingClass * pending)
{
	(void)builder;
	(void)pending;
	ManualPlaceCount++;
}

void EventListClass::Add(EventClass const & ev)
{
	Last = ev;
	Count++;
}

bool GraphicViewPortClass::Lock(void)
{
	LockCount++;
	return(LockResult != 0);
}

void GraphicViewPortClass::Unlock(void)
{
	UnlockCount++;
}

void * Build_Translucent_Table(PaletteClass const & palette, TLucentType const * control, int count, void * buffer)
{
	int sum = 0;
	for (int i = CYCLE_COLOR_START * 3; i < (CYCLE_COLOR_START + CYCLE_COLOR_COUNT) * 3; i++) {
		sum += palette.data[i];
	}
	TranslucentLastCycleSum = sum;
	TranslucentLastCount = count;
	TranslucentLastDestNonnull = buffer != 0 ? 1 : 0;
	TranslucentCount++;
	(void)control;
	return(buffer);
}

void * Conquer_Build_Fading_Table(PaletteClass const & palette, void * dest, int color, int frac)
{
	(void)palette;
	(void)dest;
	FadingLastColor = color;
	FadingLastFrac = frac;
	FadingCount++;
	return(dest);
}

void const * MFCD::Retrieve(char const * name)
{
	int len = name ? (int)strlen(name) : 0;
	int sum = 0;
	for (int i = 0; i < len; i++) {
		sum += (unsigned char)name[i];
	}
	MFCDLastLen = len;
	MFCDLastChecksum = sum;
	MFCDCount++;
	for (int i = 0; i < MFCDSlotCount; i++) {
		if (strcmp(MFCDNames[i], name ? name : "") == 0) {
			return((void const *)(cnc_ulong)(0x20000 + i * 16));
		}
	}
	int slot = MFCDSlotCount;
	if (slot < 64) {
		strncpy(MFCDNames[slot], name ? name : "", 31);
		MFCDNames[slot][31] = '\0';
		MFCDSlotCount++;
	}
	return((void const *)(cnc_ulong)(0x20000 + slot * 16));
}

static void Record_Draw(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * remapper, void const * translucent)
{
	DrawLastShape = (cnc_ulong)shapefile;
	DrawLastNum = shapenum;
	DrawLastX = x;
	DrawLastY = y;
	DrawLastWindow = (int)window;
	DrawLastFlags = (int)flags;
	DrawLastHasRemap = remapper != 0 ? 1 : 0;
	DrawLastHasTrans = translucent != 0 ? 1 : 0;
	DrawCount++;
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, DirType rotation)
{
	(void)rotation;
	Record_Draw(shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata);
}

PowerClass::PowerClass(void) : IsRadarActive(false), IsRepairMode(false), IsSellMode(false)
{
}

PowerClass::PowerClass(NoInitClass const & x) : IsRadarActive(false), IsRepairMode(false), IsSellMode(false)
{
	(void)x;
}

void PowerClass::One_Time(void) { PowerOneTimeCount++; }
void PowerClass::Init_Clear(void) { PowerInitClearCount++; }
void PowerClass::Init_IO(void) { PowerInitIOCount++; }

void PowerClass::Init_Theater(TheaterType theater)
{
	PowerInitTheaterLast = (int)theater;
	PowerInitTheaterCount++;
}

void PowerClass::Draw_It(bool complete)
{
	PowerDrawItLast = complete ? 1 : 0;
	PowerDrawItCount++;
}

void PowerClass::AI(KeyNumType & input, int x, int y)
{
	(void)input;
	(void)x;
	(void)y;
	PowerAICount++;
}

void PowerClass::Refresh_Cells(CELL cell, short const * list)
{
	(void)cell;
	(void)list;
	PowerRefreshCount++;
}

void PowerClass::Flag_To_Redraw(bool complete)
{
	FlagRedrawLast = complete ? 1 : 0;
	FlagRedrawCount++;
}

void PowerClass::Add_A_Button(GadgetClass & gadget)
{
	AddButtonLast = (cnc_ulong)&gadget;
	AddButtonCount++;
}

void PowerClass::Remove_A_Button(GadgetClass & gadget)
{
	RemoveButtonLast = (cnc_ulong)&gadget;
	RemoveButtonCount++;
}

void PowerClass::Set_View_Dimensions(int x, int y, int width, int height)
{
	ViewDimsLastX = x;
	ViewDimsLastY = y;
	ViewDimsLastW = width;
	ViewDimsLastH = height;
	ViewDimsCount++;
}

void PowerClass::Help_Text(int text, int x, int y, int color, bool try_you)
{
	HelpTextLastText = text;
	HelpTextLastX = x;
	HelpTextLastY = y;
	HelpTextLastColor = color;
	HelpTextLastTry = try_you ? 1 : 0;
	HelpTextCount++;
}

void PowerClass::Help_Text(char const * text, int x, int y, int color, bool try_you)
{
	int sum = 0;
	int len = text ? (int)strlen(text) : 0;
	for (int i = 0; i < len; i++) {
		sum += (unsigned char)text[i];
	}
	HelpTextLastStrSum = sum;
	HelpTextLastStrLen = len;
	HelpTextLastText = -77;
	HelpTextLastX = x;
	HelpTextLastY = y;
	HelpTextLastColor = color;
	HelpTextLastTry = try_you ? 1 : 0;
	HelpTextCount++;
}

void PowerClass::Repair_Mode_Control(int control)
{
	RepairModeLast = control;
	RepairModeCount++;
}

void PowerClass::Sell_Mode_Control(int control)
{
	SellModeLast = control;
	SellModeCount++;
}

bool PowerClass::Is_Zoomable(void)
{
	return(IsZoomableFlag != 0);
}

void DisplayStubClass::Override_Mouse_Shape(MouseType mouse, bool hide)
{
	OverrideMouseLast = (int)mouse;
	OverrideMouseLastHide = hide ? 1 : 0;
	OverrideMouseCount++;
}

void DisplayStubClass::Set_Cursor_Shape(int shape)
{
	SetCursorLast = shape;
	SetCursorCount++;
}

void DisplayStubClass::Set_Cost(int cost)
{
	SetCostLast = cost;
	SetCostCount++;
}


void const * Hires_Retrieve(char const * name)
{
	(void)name;
	StubHiresCounter += 0x100;
	return((void const *)(cnc_ulong)StubHiresCounter);
}

void * Set_Font(void const * font)
{
	void const * old = StubCurrentFont;
	StubCurrentFont = font;
	return((void *)old);
}

int Get_Resolution_Factor(void) { return(StubResolutionFactor); }

int Get_Build_Frame_Height(void const * shapefile)
{
	(void)shapefile;
	return(24);
}

char const * Fading_Table_Name(char const * base, TheaterType theater)
{
	snprintf(StubFadingName, sizeof(StubFadingName), "%s%s", base, Theaters[(int)theater].Suffix);
	return(StubFadingName);
}

void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back, int flags)
{
	(void)text; (void)x; (void)y; (void)fore; (void)back; (void)flags;
}

char const * Text_String(int text)
{
	(void)text;
	return("StubText");
}

int String_Pixel_Width(char const * text)
{
	(void)text;
	return(40);
}

void const * MixFileClass::Retrieve(char const * name)
{
	(void)name;
	StubMixCounter += 0x100;
	return((void const *)(cnc_ulong)StubMixCounter);
}

CCFileClass::CCFileClass(char const * name) { (void)name; }
bool CCFileClass::Write(void const * buf, int len) { (void)buf; (void)len; return(true); }
bool CCFileClass::Read(void * buf, int len) { (void)buf; (void)len; return(true); }

BuildingTypeClass & BuildingTypeClass::As_Reference(StructType type)
{
	static BuildingTypeClass ref;
	(void)type;
	ref.IsWall = StubBuildingIsWall != 0;
	return(ref);
}

void GraphicViewPortClass::Draw_Line(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2; (void)color;
}

void PowerClass::Help_Text(char const * text, int x, int y, int color, bool try_you, int cost)
{
	SetCostLast = cost;
	SetCostCount++;
	Help_Text(text, x, y, color, try_you);
}

void Stub_Set_Seen_Size(int w, int h) { SeenBuff.Width = w; SeenBuff.Height = h; }
void Stub_Set_Resolution_Factor(int v) { StubResolutionFactor = v; }
void Stub_Set_PowWidth(int v) { PowWidth = v; }
void Stub_Set_GameToPlay(int v) { GameToPlay = (GameType)v; }
void Stub_Set_PlaybackGame(int v) { PlaybackGame = v; }
void Stub_Set_Building_IsWall(int v) { StubBuildingIsWall = v; }

void Stub_Set_Tech_Present(int present) { StubTechPresent = present; }
void Stub_Set_Tech_Can_Build(int can) { StubTechCanBuild = can; }
void Stub_Set_Tech_Remap(int remap) { StubTech.Remap = remap; }
void Stub_Set_Tech_Cost(int cost) { StubTech.Cost = cost; }
void Stub_Set_Tech_Cameo(void const * cameo) { StubTech.CameoData = cameo; }
void Stub_Set_Factory_Present(int present) { StubFactoryPresent = present; }
void Stub_Set_Hack_Prevented(int prevented) { StubHackPrevented = prevented; }
void Stub_Set_Builder_Present(int present) { StubBuilderPresent = present; }
void Stub_Set_Lock_Result(int result) { LockResult = result; }
void Stub_Set_Is_Zoomable(int v) { IsZoomableFlag = v; }

void Stub_Set_Zoom_Flags(int zoomed, int spy_next, int spying, int player_names)
{
	ZoomedFlag = zoomed;
	SpyNextFlag = spy_next;
	SpyingFlag = spying;
	PlayerNamesFlag = player_names;
}

void Stub_Reset_Recorders(void)
{
	SpeakCount = 0; SpeakLast = -1;
	SoundCount = 0; SoundLast = -1;
	ManualPlaceCount = 0;
	SetDefaultMouseCount = 0; SetDefaultMouseLast = -1; SetDefaultMouseLastHide = 0;
	UnselectAllCount = 0;
	CoordCellCount = 0; CoordCellLast = 0;
	PlayerNamesCount = 0; PlayerNamesLast = 0;
	ZoomModeCount = 0; ZoomModeLast = 0;
	BStartCount = 0; BEndCount = 0; BenchLast = -1;
	PowerOneTimeCount = 0;
	PowerInitClearCount = 0;
	PowerInitIOCount = 0;
	PowerInitTheaterCount = 0; PowerInitTheaterLast = -99;
	PowerDrawItCount = 0; PowerDrawItLast = 0;
	PowerAICount = 0;
	PowerRefreshCount = 0;
	FlagRedrawCount = 0; FlagRedrawLast = 0;
	AddButtonCount = 0; AddButtonLast = 0;
	RemoveButtonCount = 0; RemoveButtonLast = 0;
	ViewDimsCount = 0; ViewDimsLastX = ViewDimsLastY = ViewDimsLastW = ViewDimsLastH = 0;
	HelpTextCount = 0; HelpTextLastText = -99; HelpTextLastX = HelpTextLastY = HelpTextLastColor = HelpTextLastTry = 0;
	HelpTextLastStrSum = 0; HelpTextLastStrLen = 0;
	RepairModeCount = 0; RepairModeLast = 0;
	SellModeCount = 0; SellModeLast = 0;
	Stub_Gadget_Zap_Count = 0;
	Stub_Gadget_Flag_Redraw_Count = 0;
	Stub_Control_Action_Count = 0;
	Stub_Shape_Draw_Count = 0;
	Stub_Shape_Last_Data = 0;
	OverrideMouseCount = 0; OverrideMouseLast = -1; OverrideMouseLastHide = 0;
	SetCostCount = 0; SetCostLast = 0;
	SetCursorCount = 0; SetCursorLast = 0;
	DrawCount = 0; DrawLastShape = 0; DrawLastNum = DrawLastX = DrawLastY = DrawLastWindow = DrawLastFlags = DrawLastHasRemap = DrawLastHasTrans = 0;
	MFCDSlotCount = 0; MFCDCount = 0; MFCDLastLen = 0; MFCDLastChecksum = 0;
	TranslucentCount = 0; TranslucentLastCount = 0; TranslucentLastDestNonnull = 0; TranslucentLastCycleSum = 0;
	FadingCount = 0; FadingLastColor = 0; FadingLastFrac = 0;
	LockCount = 0; UnlockCount = 0; LockResult = 1;
	IsZoomableFlag = 0;
	ZoomedFlag = SpyNextFlag = SpyingFlag = PlayerNamesFlag = 0;
	StubFactoryPresent = 0;
	StubHackPrevented = 0;
	StubBuilderPresent = 0;
	StubTechPresent = 0;
	StubTechCanBuild = 0;
	OutList.Count = 0;
	OutList.Last = EventClass();
	for (int i = 0; i < 64; i++) {
		FactoryPool[i] = FactoryClass();
	}
	StubFactory = FactoryClass();
	StubResolutionFactor = 0;
	StubBuildingIsWall = 0;
	PowWidth = 0;
	GameToPlay = GAME_NORMAL;
	PlaybackGame = 0;
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	IsTheaterShape = false;
	StubHiresCounter = 0x100000;
	StubMixCounter = 0x200000;
	LogicPage = &SeenBuff;
	(void)OtherPage;
}

int Stub_Speak_Count(void) { return(SpeakCount); }
int Stub_Speak_Last(void) { return(SpeakLast); }
int Stub_Sound_Count(void) { return(SoundCount); }
int Stub_Sound_Last(void) { return(SoundLast); }
int Stub_Event_Count(void) { return(OutList.Count); }
int Stub_Event_Last_Type(void) { return(OutList.Last.Type); }
int Stub_Event_Last_ID(void) { return(OutList.Last.ID); }
int Stub_Event_Last_Param(void) { return(OutList.Last.Param); }
int Stub_Manual_Place_Count(void) { return(ManualPlaceCount); }
int Stub_Power_One_Time_Count(void) { return(PowerOneTimeCount); }
int Stub_Power_Init_Clear_Count(void) { return(PowerInitClearCount); }
int Stub_Power_Init_IO_Count(void) { return(PowerInitIOCount); }
int Stub_Power_Init_Theater_Count(void) { return(PowerInitTheaterCount); }
int Stub_Power_Init_Theater_Last(void) { return(PowerInitTheaterLast); }
int Stub_Power_Draw_It_Count(void) { return(PowerDrawItCount); }
int Stub_Power_Draw_It_Last(void) { return(PowerDrawItLast); }
int Stub_Power_AI_Count(void) { return(PowerAICount); }
int Stub_Power_Refresh_Count(void) { return(PowerRefreshCount); }
int Stub_Flag_Redraw_Count(void) { return(FlagRedrawCount); }
int Stub_Flag_Redraw_Last(void) { return(FlagRedrawLast); }
int Stub_Add_Button_Count(void) { return(AddButtonCount); }
cnc_ulong Stub_Add_Button_Last(void) { return(AddButtonLast); }
int Stub_Remove_Button_Count(void) { return(RemoveButtonCount); }
cnc_ulong Stub_Remove_Button_Last(void) { return(RemoveButtonLast); }
int Stub_View_Dims_Count(void) { return(ViewDimsCount); }
int Stub_View_Dims_Last_X(void) { return(ViewDimsLastX); }
int Stub_View_Dims_Last_Y(void) { return(ViewDimsLastY); }
int Stub_View_Dims_Last_W(void) { return(ViewDimsLastW); }
int Stub_View_Dims_Last_H(void) { return(ViewDimsLastH); }
int Stub_Help_Text_Count(void) { return(HelpTextCount); }
int Stub_Help_Text_Last_Text(void) { return(HelpTextLastText); }
int Stub_Help_Text_Last_X(void) { return(HelpTextLastX); }
int Stub_Help_Text_Last_Y(void) { return(HelpTextLastY); }
int Stub_Help_Text_Last_Color(void) { return(HelpTextLastColor); }
int Stub_Help_Text_Last_Try(void) { return(HelpTextLastTry); }
int Stub_Help_Text_Last_Str_Sum(void) { return(HelpTextLastStrSum); }
int Stub_Help_Text_Last_Str_Len(void) { return(HelpTextLastStrLen); }
int Stub_Repair_Mode_Count(void) { return(RepairModeCount); }
int Stub_Repair_Mode_Last(void) { return(RepairModeLast); }
int Stub_Sell_Mode_Count(void) { return(SellModeCount); }
int Stub_Sell_Mode_Last(void) { return(SellModeLast); }
int Stub_Set_Default_Mouse_Count(void) { return(SetDefaultMouseCount); }
int Stub_Set_Default_Mouse_Last(void) { return(SetDefaultMouseLast); }
int Stub_Set_Default_Mouse_Last_Hide(void) { return(SetDefaultMouseLastHide); }
int Stub_Unselect_All_Count(void) { return(UnselectAllCount); }
int Stub_Coord_Cell_Count(void) { return(CoordCellCount); }
int Stub_Coord_Cell_Last(void) { return(CoordCellLast); }
int Stub_Player_Names_Count(void) { return(PlayerNamesCount); }
int Stub_Player_Names_Last(void) { return(PlayerNamesLast); }
int Stub_Zoom_Mode_Count(void) { return(ZoomModeCount); }
int Stub_Zoom_Mode_Last(void) { return(ZoomModeLast); }
int Stub_BStart_Count(void) { return(BStartCount); }
int Stub_BEnd_Count(void) { return(BEndCount); }
int Stub_Bench_Last(void) { return(BenchLast); }
int Stub_Draw_Count(void) { return(DrawCount); }
cnc_ulong Stub_Draw_Last_Shape(void) { return(DrawLastShape); }
int Stub_Draw_Last_Num(void) { return(DrawLastNum); }
int Stub_Draw_Last_X(void) { return(DrawLastX); }
int Stub_Draw_Last_Y(void) { return(DrawLastY); }
int Stub_Draw_Last_Window(void) { return(DrawLastWindow); }
int Stub_Draw_Last_Flags(void) { return(DrawLastFlags); }
int Stub_Draw_Last_Has_Remap(void) { return(DrawLastHasRemap); }
int Stub_Draw_Last_Has_Trans(void) { return(DrawLastHasTrans); }
int Stub_MFCD_Count(void) { return(MFCDCount); }
int Stub_MFCD_Last_Len(void) { return(MFCDLastLen); }
int Stub_MFCD_Last_Checksum(void) { return(MFCDLastChecksum); }
int Stub_Translucent_Count(void) { return(TranslucentCount); }
int Stub_Translucent_Last_Count(void) { return(TranslucentLastCount); }
int Stub_Translucent_Last_Dest_Nonnull(void) { return(TranslucentLastDestNonnull); }
int Stub_Translucent_Last_Cycle_Sum(void) { return(TranslucentLastCycleSum); }
int Stub_Fading_Count(void) { return(FadingCount); }
int Stub_Fading_Last_Color(void) { return(FadingLastColor); }
int Stub_Fading_Last_Frac(void) { return(FadingLastFrac); }
int Stub_Lock_Count(void) { return(LockCount); }
int Stub_Unlock_Count(void) { return(UnlockCount); }
int Stub_Override_Mouse_Count(void) { return(OverrideMouseCount); }
int Stub_Override_Mouse_Last(void) { return(OverrideMouseLast); }
int Stub_Override_Mouse_Last_Hide(void) { return(OverrideMouseLastHide); }
int Stub_Set_Cost_Count(void) { return(SetCostCount); }
int Stub_Set_Cost_Last(void) { return(SetCostLast); }
int Stub_Set_Cursor_Count(void) { return(SetCursorCount); }
int Stub_Set_Cursor_Last(void) { return(SetCursorLast); }
