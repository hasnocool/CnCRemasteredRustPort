#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure implementation for `TIBERIANDAWN/NETDLG.CPP`: see
// netdlgstub_td.h for the measured slice. Everything here is a
// deterministic recorder over harness-set inputs (scripted key and
// global-packet queues, scripted Init/response-time/version values),
// so the C++ extraction and the Rust translation observe identical
// stub behaviour in the differential harness. Translated with the
// unit by cpp2rust.
#include "netdlgstub_td.h"

#ifndef SW_SHOWMAXIMIZED
#define SW_SHOWMAXIMIZED 3
#endif

int Stub_CallBackCalls;

void Call_Back(void)
{
	Stub_CallBackCalls++;
}

/* ---- scripted queues ---- */

static int InputQueue[256];
static int InputHead;
static int InputTail;

void Stub_PushKey(int key)
{
	InputQueue[InputTail % 256] = key;
	InputTail++;
}

void Stub_ClearKeys(void)
{
	InputHead = 0;
	InputTail = 0;
}

static GlobalPacketType GlobalQueue[64];
static IPXAddressClass GlobalAddrQueue[64];
static int GlobalHead;
static int GlobalTail;

void Stub_PushGlobalPacket(GlobalPacketType const & packet, IPXAddressClass const & address)
{
	GlobalQueue[GlobalTail % 64] = packet;
	GlobalAddrQueue[GlobalTail % 64] = address;
	GlobalTail++;
}

void Stub_ClearGlobalPackets(void)
{
	GlobalHead = 0;
	GlobalTail = 0;
}

int Stub_PendingGlobalPackets(void)
{
	return GlobalTail - GlobalHead;
}

int Stub_VersionValue = 2;
int Stub_ReadSettingsCalls;
int Stub_WriteSettingsCalls;
int Stub_SpawnWChatResult;
int Stub_SendDDECalls;
int Stub_SendDDEResult = 1;
int Stub_MessageBoxCalls;
int Stub_LastMessageBoxText;
int Stub_LastMessageBoxCaption;
int Stub_DebugStringCalls;
char Stub_LastDebugString[256];
int Stub_TextPrintCalls;
char Stub_LastPrintText[256];
int Stub_LastPrintX;
int Stub_LastPrintY;
int Stub_LastPrintFore;
int Stub_LastPrintBack;
unsigned short Stub_LastPrintFlags;
int Stub_DialogBoxCalls;
int Stub_DrawBoxCalls;
int Stub_LoadTitleCalls;
int Stub_SetPaletteCalls;
int Stub_BlitCalls;
int Stub_MouseState;
int Stub_ShowMouseCalls;
int Stub_HideMouseCalls;
int Stub_FocusChecks;
int Stub_FocusAfterChecks;
int Stub_ShowWindowCalls;
int TheirProcessTime[MAX_PLAYERS - 1];
unsigned int BuildLevel;
int Seed;
int CustomSeed;
int MPlayerMax = 6;
bool GameStatisticsPacketSent;
int Stub_SetForegroundCalls;

static unsigned char PaletteStorage[768];

/* ---- globals (EXTERNS.H / GLOBALS.CPP shipped values) ---- */

IPXManagerClass Ipx;
TcpipManagerClass Winsock;
DDEServerClass DDEServer;
TimerClass TickCount;
SpecialClass Special;
GameOptionsClass Options;
MapClass Map;
MessageListClass Messages;
GraphicViewPortClass SeenBuff;
GraphicViewPortClass HidPage;
GraphicViewPortClass * LogicPage = &SeenBuff;
AllSurfacesClass AllSurfaces;
unsigned char * Palette = PaletteStorage;
WWKeyboardClass KeyboardStorage;
WWKeyboardClass * _Kbd = &KeyboardStorage;

bool GameInFocus = true;
bool InMainLoop;
void * MainWindow;
GameType GameToPlay;
unsigned int Scenario;
int ScenarioIdx = -1;
bool IsV107;
bool NetOpen;
bool NetStealth;
int IsBridge;
IPXAddressClass BridgeNet;
char * MetaPacket;
int MetaSize;
GlobalPacketType GPacket;
int GPacketlen;
IPXAddressClass GAddress;
unsigned short GProductID;

char MPlayerName[MPLAYER_NAME_MAX];
char MPlayerGameName[MPLAYER_NAME_MAX];
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
unsigned char MPlayerID[MAX_PLAYERS];
HousesType MPlayerHouses[MAX_PLAYERS];
int MPlayerCount;
unsigned char MPlayerLocalID;
int MPlayerColorIdx;
int MPlayerPrefColor;
HousesType MPlayerHouse = HOUSE_GOOD;
int MPlayerBases;
int MPlayerCredits;
int MPlayerTiberium;
int MPlayerGoodies;
int MPlayerGhosts;
int MPlayerSolo;
int MPlayerUnitCount = 10;
cnc_ulong MPlayerMaxAhead = 3;
int MPlayerCountMin[2] = {1, 0};
int MPlayerCountMax[2] = {50, 12};
/* GLOBALS.CPP shipped GColors; TColors are the CC_* palette ids. */
int MPlayerGColors[MAX_MPLAYER_COLORS] = {5, 127, 135, 26, 4, 202};
int MPlayerTColors[MAX_MPLAYER_COLORS] = {
	CC_GDI_COLOR, CC_NOD_COLOR, CC_BLUE_GREEN, CC_ORANGE, CC_GREEN, CC_BLUE_GREY};
int ColorUsed[MAX_MPLAYER_COLORS];
DynamicVectorClass<NodeNameType *> Games;
DynamicVectorClass<NodeNameType *> Players;
DynamicVectorClass<char *> MPlayerScenarios;
DynamicVectorClass<int> MPlayerFilenum;

static HouseClass HousePool[HOUSE_COUNT];

void Stub_SetTick(cnc_long now)
{
	TickCount.Now = now;
}

void Stub_SetMouseState(int count)
{
	Stub_MouseState = count;
}

void Stub_SetFocusAfterChecks(int count)
{
	Stub_FocusAfterChecks = count;
}

void Stub_ResetAll(void)
{
	InputHead = 0;
	InputTail = 0;
	GlobalHead = 0;
	GlobalTail = 0;
	Stub_ReadSettingsCalls = 0;
	Stub_WriteSettingsCalls = 0;
	Stub_SpawnWChatResult = 0;
	Stub_SendDDECalls = 0;
	Stub_SendDDEResult = 1;
	Stub_MessageBoxCalls = 0;
	Stub_LastMessageBoxText = 0;
	Stub_LastMessageBoxCaption = 0;
	Stub_DebugStringCalls = 0;
	Stub_LastDebugString[0] = 0;
	Stub_TextPrintCalls = 0;
	Stub_LastPrintText[0] = 0;
	Stub_LastPrintX = 0;
	Stub_LastPrintY = 0;
	Stub_LastPrintFore = 0;
	Stub_LastPrintBack = 0;
	Stub_LastPrintFlags = 0;
	Stub_DialogBoxCalls = 0;
	Stub_DrawBoxCalls = 0;
	Stub_LoadTitleCalls = 0;
	Stub_SetPaletteCalls = 0;
	Stub_BlitCalls = 0;
	Stub_MouseState = 0;
	Stub_ShowMouseCalls = 0;
	Stub_HideMouseCalls = 0;
	Stub_FocusChecks = 0;
	Stub_FocusAfterChecks = 0;
	Stub_CallBackCalls = 0;
	Stub_ShowWindowCalls = 0;
	Stub_SetForegroundCalls = 0;
	TickCount.Now = 0;
	Ipx.InitResult = 1;
	Ipx.ServiceCalls = 0;
	Ipx.SendCalls = 0;
	Ipx.LastAck = 0;
	Ipx.LastLen = 0;
	Ipx.TimingRetry = 0;
	Ipx.TimingMaxRetries = 0;
	Ipx.TimingTimeout = 0;
	Ipx.NumSendScript = 0;
	Ipx.ResponseTimeScript = 0;
	Ipx.CreateResult = true;
	Ipx.CreateCalls = 0;
	Ipx.LastCreateID = 0;
	Ipx.LastCreateName[0] = 0;
	Ipx.DeleteCalls = 0;
	Ipx.LastDeleteID = 0;
	Ipx.GetCalls = 0;
	Winsock.Connected = 0;
	GameInFocus = true;
	InMainLoop = false;
	GameToPlay = GAME_NORMAL;
	Scenario = 0;
	ScenarioIdx = -1;
	IsV107 = false;
	NetOpen = false;
	NetStealth = false;
	IsBridge = 0;
	MetaPacket = NULL;
	MetaSize = 0;
	GProductID = 0;
	memset(&GPacket, 0, sizeof(GPacket));
	memset(&GAddress, 0, sizeof(GAddress));
	memset(&BridgeNet, 0, sizeof(BridgeNet));
	MPlayerName[0] = 0;
	MPlayerGameName[0] = 0;
	memset(MPlayerNames, 0, sizeof(MPlayerNames));
	memset(MPlayerID, 0, sizeof(MPlayerID));
	memset(MPlayerHouses, 0, sizeof(MPlayerHouses));
	MPlayerCount = 0;
	MPlayerLocalID = 0;
	MPlayerColorIdx = 0;
	MPlayerPrefColor = 0;
	MPlayerHouse = HOUSE_GOOD;
	MPlayerBases = 0;
	MPlayerCredits = 0;
	MPlayerTiberium = 0;
	MPlayerGoodies = 0;
	MPlayerGhosts = 0;
	MPlayerSolo = 0;
	MPlayerUnitCount = 10;
	MPlayerMaxAhead = 3;
	memset(ColorUsed, 0, sizeof(ColorUsed));
	memset(TheirProcessTime, 0, sizeof(TheirProcessTime));
	BuildLevel = 0;
	Seed = 0;
	CustomSeed = 0;
	MPlayerMax = 6;
	GameStatisticsPacketSent = false;
	memset(HousePool, 0, sizeof(HousePool));
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HousePool[i].HouseID = (HousesType)i;
	}
	Options.GameSpeed = 0;
	memset(&Special, 0, sizeof(Special));
	Map.FlagRedrawCalls = 0;
	Map.LastForced = 0;
	Messages = MessageListClass();
	Games.Clear();
	Players.Clear();
	MPlayerScenarios.Clear();
	MPlayerFilenum.Clear();
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	HidPage.Width = 320;
	HidPage.Height = 200;
	LogicPage = &SeenBuff;
	AllSurfaces.SurfacesRestored = 0;
	_Kbd->MouseQX = 0;
	_Kbd->MouseQY = 0;
	Stub_VersionValue = 2;
}

/* ---- IPXAddressClass ---- */

IPXAddressClass::IPXAddressClass(void)
{
	memset(NetworkNumber, 0, sizeof(NetworkNumber));
	memset(NodeAddress, 0, sizeof(NodeAddress));
}

IPXAddressClass::IPXAddressClass(NetNumType net, NetNodeType node)
{
	memcpy(NetworkNumber, net, 4);
	memcpy(NodeAddress, node, 6);
}

void IPXAddressClass::Set_Address(NetNumType net, NetNodeType node)
{
	memcpy(NetworkNumber, net, 4);
	memcpy(NodeAddress, node, 6);
}

void IPXAddressClass::Get_Address(NetNumType net, NetNodeType node)
{
	memcpy(net, NetworkNumber, 4);
	memcpy(node, NodeAddress, 6);
}

bool IPXAddressClass::Is_Broadcast(void)
{
	for (int i = 0; i < 6; i++) {
		if (NodeAddress[i] != 0xFF) {
			return false;
		}
	}
	return true;
}

int IPXAddressClass::operator==(IPXAddressClass const & addr) const
{
	return !memcmp(NetworkNumber, addr.NetworkNumber, 4) &&
		!memcmp(NodeAddress, addr.NodeAddress, 6);
}

int IPXAddressClass::operator!=(IPXAddressClass const & addr) const
{
	return !(*this == addr);
}

/* ---- SpecialClass / NodeNameType ---- */

SpecialClass::SpecialClass(void) : IsCaptureTheFlag(0), IsTGrowth(0), IsTSpread(0)
{
}

NodeNameType::NodeNameType(void)
{
	memset(Name, 0, sizeof(Name));
	memset(&Address, 0, sizeof(Address));
	memset(&Game, 0, sizeof(Game));
	memset(&Player, 0, sizeof(Player));
	memset(&Chat, 0, sizeof(Chat));
}

/* ---- gadgets ---- */

GadgetClass::GadgetClass(void)
	: X(0), Y(0), Width(0), Height(0), Flags(0), IsToRepaint(0), IsSticky(0),
	  IsDisabled(0), Next(NULL), Prev(NULL), CNC_Kind(0), CNC_DrawAllCalls(0),
	  CNC_FlagRedrawCalls(0)
{
}

GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)
	: X(x), Y(y), Width(w), Height(h), Flags(flags), IsToRepaint(0),
	  IsSticky(sticky ? 1 : 0), IsDisabled(0), Next(NULL), Prev(NULL),
	  CNC_Kind(0), CNC_DrawAllCalls(0), CNC_FlagRedrawCalls(0)
{
}

GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	GadgetClass * tail = this;
	while (tail->Next) {
		tail = tail->Next;
	}
	tail->Next = &object;
	object.Prev = tail;
	object.Next = NULL;
	return object;
}

GadgetClass & GadgetClass::Add_Head(GadgetClass & object)
{
	object.Next = this;
	object.Prev = NULL;
	if (Prev) {
		Prev->Next = &object;
	}
	Prev = &object;
	return object;
}

GadgetClass * GadgetClass::Get_Next(void) const
{
	return Next;
}

GadgetClass * GadgetClass::Get_Prev(void) const
{
	return Prev;
}

void GadgetClass::Zap(void)
{
	Remove();
}

GadgetClass * GadgetClass::Remove(void)
{
	if (Prev) {
		Prev->Next = Next;
	}
	if (Next) {
		Next->Prev = Prev;
	}
	GadgetClass * next = Next;
	Next = NULL;
	Prev = NULL;
	return next;
}

KeyNumType GadgetClass::Input(void)
{
	if (InputHead >= InputTail) {
		return KN_NONE;
	}
	return (KeyNumType)InputQueue[InputHead++];
}

void GadgetClass::Draw_All(bool forced)
{
	(void)forced;
	CNC_DrawAllCalls++;
	for (GadgetClass * g = Next; g; g = g->Next) {
		g->CNC_DrawAllCalls++;
		g->IsToRepaint = 0;
	}
	IsToRepaint = 0;
}

int GadgetClass::Draw_Me(int forced)
{
	(void)forced;
	IsToRepaint = 0;
	return 0;
}

void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = 1;
	CNC_FlagRedrawCalls++;
}

void GadgetClass::Flag_List_To_Redraw(void)
{
	for (GadgetClass * g = this; g; g = g->Next) {
		g->IsToRepaint = 1;
	}
}

void GadgetClass::Clear_Focus(void)
{
}

void GadgetClass::Set_Focus(void)
{
}

bool GadgetClass::Has_Focus(void)
{
	return false;
}

void GadgetClass::Disable(void)
{
	IsDisabled = 1;
}

void GadgetClass::Enable(void)
{
	IsDisabled = 0;
}

ControlClass::ControlClass(void) : ID(0), Peer(NULL)
{
}

ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
	: GadgetClass(x, y, w, h, flags, sticky), ID(id), Peer(NULL)
{
}

ToggleClass::ToggleClass(void) : IsPressed(0), IsOn(0)
{
}

ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
	: ControlClass(id, x, y, w, h, flags, sticky), IsPressed(0), IsOn(0)
{
}

void ToggleClass::Turn_On(void)
{
	IsOn = 1;
}

void ToggleClass::Turn_Off(void)
{
	IsOn = 0;
}

TextButtonClass::TextButtonClass(void) : TextID(0), String(NULL), PrintFlags(0), IsBlackBorder(0)
{
}

TextButtonClass::TextButtonClass(unsigned id, char const * text, TextPrintType style,
	int x, int y, int w, int h, int blackborder)
	: ToggleClass(id, x, y, w, h), TextID(0), String(text), PrintFlags(style),
	  IsBlackBorder(blackborder ? 1 : 0)
{
}

TextButtonClass::TextButtonClass(unsigned id, int text, TextPrintType style,
	int x, int y, int w, int h, int blackborder)
	: ToggleClass(id, x, y, w, h), TextID(text), String(Text_String(text)),
	  PrintFlags(style), IsBlackBorder(blackborder ? 1 : 0)
{
}

void TextButtonClass::Set_Text(char const * text, bool resize)
{
	(void)resize;
	String = text;
	TextID = 0;
}

void TextButtonClass::Set_Text(int text, bool resize)
{
	(void)resize;
	TextID = text;
	String = Text_String(text);
}

EditClass::EditClass(void)
	: String(NULL), MaxLength(0), Length(0), Color(0), TextFlags(0),
	  EditFlags(ALPHANUMERIC), IsReadOnly(0)
{
}

EditClass::EditClass(int id, char * text, int max_len, TextPrintType flags,
	int x, int y, int w, int h, EditStyle style)
	: ControlClass((unsigned)id, x, y, w, h), String(text), MaxLength(max_len),
	  Length(0), Color(0), TextFlags(flags), EditFlags(style), IsReadOnly(0)
{
	if (String) {
		Length = (int)strlen(String);
		if (Length > MaxLength) {
			Length = MaxLength;
		}
	}
}

void EditClass::Set_Text(char * text, int max_len)
{
	String = text;
	MaxLength = max_len;
	Length = String ? (int)strlen(String) : 0;
	if (Length > MaxLength) {
		Length = MaxLength;
	}
}

ListClass::ListClass(void)
	: ItemCount(0), SelectedIndex(0), Tabs(NULL), TextFlags(0), UpShape(NULL), DownShape(NULL)
{
	memset(Items, 0, sizeof(Items));
}

ListClass::ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
	void const * up, void const * down)
	: ControlClass((unsigned)id, x, y, w, h), ItemCount(0), SelectedIndex(0),
	  Tabs(NULL), TextFlags(flags), UpShape(up), DownShape(down)
{
	memset(Items, 0, sizeof(Items));
}

int ListClass::Add_Item(char const * text)
{
	/* Shipped LIST.CPP: null text is skipped; returns Count()-1. */
	if (!text) {
		return ItemCount - 1;
	}
	if (ItemCount >= 64) {
		return ItemCount - 1;
	}
	Items[ItemCount] = text;
	ItemCount++;
	Flag_To_Redraw();
	return ItemCount - 1;
}

int ListClass::Add_Item(int text)
{
	return Add_Item(Text_String(text));
}

int ListClass::Current_Index(void)
{
	return SelectedIndex;
}

char const * ListClass::Current_Item(void)
{
	if (SelectedIndex < 0 || SelectedIndex >= ItemCount) {
		return NULL;
	}
	return Items[SelectedIndex];
}

char const * ListClass::Get_Item(int index) const
{
	/* Shipped LIST.CPP: empty list yields NULL; index clamps to the
	** last item. (Negative index is UB shipped; clamped to 0 here.) */
	if (ItemCount == 0) {
		return NULL;
	}
	if (index > ItemCount - 1) {
		index = ItemCount - 1;
	}
	if (index < 0) {
		index = 0;
	}
	return Items[index];
}

void ListClass::Remove_Item(char const * text)
{
	for (int i = 0; i < ItemCount; i++) {
		if (Items[i] == text) {
			for (int j = i; j + 1 < ItemCount; j++) {
				Items[j] = Items[j + 1];
			}
			ItemCount--;
			/* Shipped LIST.CPP: step the selection back, floor 0. */
			if (SelectedIndex >= ItemCount) {
				SelectedIndex--;
				if (SelectedIndex < 0) {
					SelectedIndex = 0;
				}
			}
			return;
		}
	}
}

void ListClass::Set_Selected_Index(int index)
{
	/* Shipped LIST.CPP: sets whenever index < Count(). */
	if (index < ItemCount) {
		SelectedIndex = index;
	}
}

void ListClass::Set_Tabs(int const * tabs)
{
	Tabs = tabs;
}

int ListClass::Set_View_Index(int index)
{
	(void)index;
	return SelectedIndex;
}

ColorListClass::ColorListClass(void) : Style(SELECT_NONE), SelectColor(-1)
{
}

ColorListClass::ColorListClass(int id, int x, int y, int w, int h, TextPrintType flags,
	void const * up, void const * down)
	: ListClass(id, x, y, w, h, flags, up, down), Style(SELECT_NONE), SelectColor(-1)
{
}

int ColorListClass::Add_Item(char const * text, char color)
{
	int index = ListClass::Add_Item(text);
	if (index >= 0) {
		Colors.Add(color);
	}
	return index;
}

int ColorListClass::Add_Item(int text, char color)
{
	return Add_Item(Text_String(text), color);
}

void ColorListClass::Remove_Item(char const * text)
{
	for (int i = 0; i < ItemCount; i++) {
		if (Items[i] == text) {
			Colors.Delete(i);
			ListClass::Remove_Item(text);
			return;
		}
	}
}

void ColorListClass::Set_Selected_Style(SelectStyleType style, int color)
{
	Style = style;
	SelectColor = color;
}

GaugeClass::GaugeClass(void) : MaxValue(0), CurValue(0), IsColorized(0)
{
}

GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)
	: ControlClass(id, x, y, w, h), MaxValue(255), CurValue(0), IsColorized(0)
{
}

int GaugeClass::Set_Maximum(int value)
{
	int old = MaxValue;
	MaxValue = value;
	if (CurValue > MaxValue) {
		CurValue = MaxValue;
	}
	return old;
}

int GaugeClass::Set_Value(int value)
{
	int old = CurValue;
	CurValue = Bound(value, 0, MaxValue);
	return old;
}

/* ---- timers ---- */

TimerClass::TimerClass(void) : Now(0)
{
}

cnc_long TimerClass::Time(void)
{
	return Now;
}

cnc_long TimerClass::Set(cnc_long value, int start)
{
	(void)start;
	Now = value;
	return Now;
}

CountDownTimerClass::CountDownTimerClass(void) : DelayTime(0), Started(0), ActiveFlag(0)
{
}

CountDownTimerClass::CountDownTimerClass(int timer, cnc_long set, int on)
	: DelayTime(set), Started(TickCount.Now), ActiveFlag(on ? 1 : 0)
{
	(void)timer;
}

cnc_long CountDownTimerClass::Set(cnc_long set, int start)
{
	(void)start;
	DelayTime = set;
	Started = TickCount.Now;
	ActiveFlag = 1;
	return DelayTime;
}

cnc_long CountDownTimerClass::Time(void)
{
	cnc_long remain = DelayTime - (TickCount.Now - Started);
	if (remain < 0) {
		remain = 0;
	}
	return remain;
}

/* ---- display layer ---- */

GraphicViewPortClass::GraphicViewPortClass(void)
	: Width(320), Height(200), FillCalls(0), FillX0(0), FillY0(0), FillX1(0),
	  FillY1(0), FillColor(0)
{
}

int GraphicViewPortClass::Get_Width(void)
{
	return Width;
}

int GraphicViewPortClass::Get_Height(void)
{
	return Height;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	FillCalls++;
	FillX0 = sx;
	FillY0 = sy;
	FillX1 = dx;
	FillY1 = dy;
	FillColor = color;
}

AllSurfacesClass::AllSurfacesClass(void) : SurfacesRestored(0)
{
}

static void RecordPrint(char const * text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	Stub_TextPrintCalls++;
	strncpy(Stub_LastPrintText, text ? text : "", sizeof(Stub_LastPrintText) - 1);
	Stub_LastPrintText[sizeof(Stub_LastPrintText) - 1] = 0;
	Stub_LastPrintX = (int)x;
	Stub_LastPrintY = (int)y;
	Stub_LastPrintFore = (int)fore;
	Stub_LastPrintBack = (int)back;
	Stub_LastPrintFlags = flag;
}

void Fancy_Text_Print(char const * text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	RecordPrint(text, x, y, fore, back, flag);
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	RecordPrint(Text_String(text), x, y, fore, back, flag);
}

void Dialog_Box(int x, int y, int w, int h)
{
	(void)x;
	(void)y;
	(void)w;
	(void)h;
	Stub_DialogBoxCalls++;
}

void Draw_Caption(int text, int x, int y, int w)
{
	(void)text;
	(void)x;
	(void)y;
	(void)w;
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, int filled)
{
	(void)x;
	(void)y;
	(void)w;
	(void)h;
	(void)style;
	(void)filled;
	Stub_DrawBoxCalls++;
}

int Format_Window_String(char * string, int maxlinelen, int & width, int & height)
{
	(void)maxlinelen;
	width = String_Pixel_Width(string);
	height = 6;
	return 0;
}

void Load_Title_Screen(char * name, GraphicViewPortClass * video_page, unsigned char * palette)
{
	(void)name;
	(void)video_page;
	(void)palette;
	Stub_LoadTitleCalls++;
}

void Blit_Hid_Page_To_Seen_Buff(void)
{
	Stub_BlitCalls++;
}

void Set_Palette(unsigned char * palette)
{
	(void)palette;
	Stub_SetPaletteCalls++;
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	LogicPage = &page;
}

void const * Hires_Retrieve(char * name)
{
	static char storage[16][32];
	static int next;
	char * slot = storage[next % 16];
	next++;
	strncpy(slot, name ? name : "", sizeof(storage[0]) - 1);
	slot[sizeof(storage[0]) - 1] = 0;
	return slot;
}

unsigned String_Pixel_Width(char const * string)
{
	return string ? (unsigned)strlen(string) * 6u : 0u;
}

char const * Text_String(int string)
{
	static char buf[64];
	switch (string) {
		case TXT_CONNECTION_LOST:
			return "Connection to %s lost!";
		case TXT_LEFT_GAME:
			return "%s has left the game.";
		case TXT_FROM:
			return "From %s:%s";
		case TXT_THATGUYS_GAME:
			return "%s's Game";
		case TXT_THATGUYS_GAME_BRACKET:
			return "[%s's Game]";
		case TXT_RECONNECTING_TO:
			return "Reconnecting to %s";
		case TXT_TIME_ALLOWED:
			return "Time allowed: %02d seconds";
		case TXT_G_D_I:
			return "GDI";
		case TXT_N_O_D:
			return "NOD";
		default:
			snprintf(buf, sizeof(buf), "TXT%d", string);
			return buf;
	}
}

void Show_Mouse(void)
{
	Stub_ShowMouseCalls++;
	if (Stub_MouseState > 0) {
		Stub_MouseState--;
	}
}

void Hide_Mouse(void)
{
	Stub_HideMouseCalls++;
}

int Get_Mouse_State(void)
{
	return Stub_MouseState;
}

int Bound(int original, int min, int max)
{
	if (original < min) {
		return min;
	}
	if (original > max) {
		return max;
	}
	return original;
}

char * strupr(char * str)
{
	for (char * p = str; p && *p; p++) {
		if (*p >= 'a' && *p <= 'z') {
			*p = (char)(*p - 'a' + 'A');
		}
	}
	return str;
}

int stricmp(char const * first, char const * second)
{
	if (!first || !second) {
		return first == second ? 0 : -1;
	}
	while (*first && *second) {
		char a = *first;
		char b = *second;
		if (a >= 'a' && a <= 'z') {
			a = (char)(a - 'a' + 'A');
		}
		if (b >= 'a' && b <= 'z') {
			b = (char)(b - 'a' + 'A');
		}
		if (a != b) {
			return (int)a - (int)b;
		}
		first++;
		second++;
	}
	return (int)*first - (int)*second;
}

/* `TIBERIANDAWN/MiscAsm.cpp` Calculate_CRC reduced to C (the shipped
** rol-by-1/add over whole longwords plus the packed tail word). */
cnc_long Calculate_CRC(void * buffer, cnc_long length)
{
	uint32_t crc = 0;
	unsigned char const * p = (unsigned char const *)buffer;
	cnc_long words = length / 4;
	for (cnc_long i = 0; i < words; i++) {
		uint32_t word = (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
			((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
		crc = (crc << 1) | (crc >> 31);
		crc += word;
		p += 4;
	}
	cnc_long rest = length & 3;
	if (rest) {
		uint32_t word = 0;
		for (cnc_long i = 0; i < rest; i++) {
			word |= (uint32_t)p[i] << (8 * i);
		}
		crc = (crc << 1) | (crc >> 31);
		crc += word;
	}
	return (cnc_long)crc;
}

/* `QUEUE.CPP` Add_CRC verbatim, with the Win32 width pinned: the
** shipped `unsigned long` is 32-bit on Win32, so the shift/add
** wrap at 32 bits. On this Linux build `unsigned long` is 64-bit;
** truncate the result to uint32_t so both builds agree bit for
** bit (the low 32 bits of `val` are the Win32
** `(unsigned long)(signed char)` byte conversion). */
void Add_CRC(cnc_ulong * crc, cnc_ulong val)
{
	int hibit;
	if ((*crc) & 0x80000000UL) {
		hibit = 1;
	} else {
		hibit = 0;
	}
	(*crc) = (cnc_ulong)(uint32_t)(((*crc) * 2) + val + (cnc_ulong)hibit);
}

/* `COORDA.ASM` Cardinal_To_Fixed / Fixed_To_Cardinal. */
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return 0xFFFF;
	}
	return (unsigned)(((uint32_t)cardinal << 8) / base);
}

unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t temp = (uint32_t)(base * fixed) + 0x80u;
	if (temp & 0xFF000000u) {
		return 0xFFFF;
	}
	return (unsigned)(temp >> 8);
}

int Version_Number(void)
{
	return Stub_VersionValue;
}

void CCDebugString(char * string)
{
	Stub_DebugStringCalls++;
	strncpy(Stub_LastDebugString, string ? string : "", sizeof(Stub_LastDebugString) - 1);
	Stub_LastDebugString[sizeof(Stub_LastDebugString) - 1] = 0;
}

void Read_MultiPlayer_Settings(void)
{
	Stub_ReadSettingsCalls++;
}

void Write_MultiPlayer_Settings(void)
{
	Stub_WriteSettingsCalls++;
}

bool Spawn_WChat(bool can_launch)
{
	(void)can_launch;
	return Stub_SpawnWChatResult != 0;
}

/* ---- keyboard ---- */

WWKeyboardClass::WWKeyboardClass(void) : MouseQX(0), MouseQY(0)
{
}

KeyNumType Keyboard::Check(void)
{
	Stub_FocusChecks++;
	if (Stub_FocusAfterChecks > 0) {
		Stub_FocusAfterChecks--;
		if (Stub_FocusAfterChecks == 0) {
			GameInFocus = true;
		}
	}
	return KN_NONE;
}

KeyNumType Keyboard::Get(void)
{
	return KN_NONE;
}

void Keyboard::Clear(void)
{
}

/* ---- window ---- */

extern "C" int ShowWindow(void * hwnd, int cmd)
{
	(void)hwnd;
	(void)cmd;
	Stub_ShowWindowCalls++;
	return 1;
}

extern "C" int SetForegroundWindow(void * hwnd)
{
	(void)hwnd;
	Stub_SetForegroundCalls++;
	return 1;
}

/* ---- IPX manager ---- */

IPXManagerClass::IPXManagerClass(void)
	: InitResult(1), ServiceCalls(0), SendCalls(0), LastAck(0), LastLen(0),
	  TimingRetry(0), TimingMaxRetries(0), TimingTimeout(0), NumSendScript(0),
	  ResponseTimeScript(0), CreateResult(true), CreateCalls(0), LastCreateID(0),
	  DeleteCalls(0), LastDeleteID(0), GetCalls(0)
{
	memset(BridgeNetNum, 0, sizeof(BridgeNetNum));
	memset(&LastSent, 0, sizeof(LastSent));
	LastCreateName[0] = 0;
	ConnNameBuf[0] = 0;
}

int IPXManagerClass::Init(void)
{
	return InitResult;
}

int IPXManagerClass::Is_IPX(void)
{
	return InitResult;
}

void IPXManagerClass::Set_Timing(cnc_ulong retrydelta, cnc_ulong maxretries, cnc_ulong timeout)
{
	TimingRetry = (int)retrydelta;
	TimingMaxRetries = (int)maxretries;
	TimingTimeout = (int)timeout;
}

void IPXManagerClass::Set_Bridge(NetNumType bridge)
{
	memcpy(BridgeNetNum, bridge, 4);
}

bool IPXManagerClass::Create_Connection(int id, char * name, IPXAddressClass * address)
{
	(void)address;
	CreateCalls++;
	LastCreateID = id;
	strncpy(LastCreateName, name ? name : "", sizeof(LastCreateName) - 1);
	LastCreateName[sizeof(LastCreateName) - 1] = 0;
	return CreateResult;
}

bool IPXManagerClass::Delete_Connection(int id)
{
	DeleteCalls++;
	LastDeleteID = id;
	return true;
}

int IPXManagerClass::Num_Connections(void)
{
	return 0;
}

int IPXManagerClass::Connection_ID(int index)
{
	return index;
}

char * IPXManagerClass::Connection_Name(int id)
{
	snprintf(ConnNameBuf, sizeof(ConnNameBuf), "CONN%d", id);
	return ConnNameBuf;
}

IPXAddressClass * IPXManagerClass::Connection_Address(int id)
{
	(void)id;
	return NULL;
}

int IPXManagerClass::Connection_Index(int id)
{
	return id;
}

int IPXManagerClass::Send_Global_Message(void * buf, int buflen, int ack_req, IPXAddressClass * address)
{
	(void)address;
	SendCalls++;
	LastAck = ack_req;
	LastLen = buflen;
	if (buf && buflen >= (int)sizeof(GlobalPacketType)) {
		LastSent = *(GlobalPacketType *)buf;
	} else {
		memset(&LastSent, 0, sizeof(LastSent));
		if (buf && buflen > 0) {
			memcpy(&LastSent, buf, buflen < (int)sizeof(LastSent) ? buflen : (int)sizeof(LastSent));
		}
	}
	return 1;
}

int IPXManagerClass::Get_Global_Message(void * buf, int * buflen, IPXAddressClass * address, unsigned short * product_id)
{
	GetCalls++;
	if (GlobalHead >= GlobalTail) {
		return 0;
	}
	GlobalPacketType packet = GlobalQueue[GlobalHead % 64];
	IPXAddressClass addr = GlobalAddrQueue[GlobalHead % 64];
	GlobalHead++;
	if (buf) {
		memcpy(buf, &packet, sizeof(packet));
	}
	if (buflen) {
		*buflen = (int)sizeof(packet);
	}
	if (address) {
		*address = addr;
	}
	if (product_id) {
		*product_id = (unsigned short)IPXGlobalConnClass::COMMAND_AND_CONQUER;
	}
	return 1;
}

int IPXManagerClass::Service(void)
{
	ServiceCalls++;
	TickCount.Now++;
	return 0;
}

int IPXManagerClass::Global_Num_Send(void)
{
	return NumSendScript;
}

int IPXManagerClass::Global_Num_Receive(void)
{
	return Stub_PendingGlobalPackets();
}

cnc_ulong IPXManagerClass::Global_Response_Time(void)
{
	return ResponseTimeScript;
}

void IPXManagerClass::Configure_Debug(int index, int offset, int size, char ** names, int maxnames)
{
	(void)index;
	(void)offset;
	(void)size;
	(void)names;
	(void)maxnames;
}

void IPXManagerClass::Mono_Debug_Print(int index, int refresh)
{
	(void)index;
	(void)refresh;
}

/* ---- TCPIP ---- */

TcpipManagerClass::TcpipManagerClass(void) : Connected(0)
{
}

int TcpipManagerClass::Get_Connected(void)
{
	return Connected;
}

/* ---- DDE ---- */

DDEServerClass::DDEServerClass(void) : GameInfo(NULL), GameInfoLength(0)
{
}

char * DDEServerClass::Get_MPlayer_Game_Info(void)
{
	return GameInfo;
}

int DDEServerClass::Get_MPlayer_Game_Info_Length(void)
{
	return GameInfoLength;
}

BOOL Send_Data_To_DDE_Server(char * data, int length, int packet_type)
{
	(void)data;
	(void)length;
	(void)packet_type;
	Stub_SendDDECalls++;
	return (BOOL)Stub_SendDDEResult;
}

/* ---- house / options / map ---- */

HouseClass::HouseClass(void) : IsHuman(0), IsStarted(0), HouseID(HOUSE_NONE)
{
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	if (house < HOUSE_GOOD || house >= HOUSE_COUNT) {
		return &HousePool[0];
	}
	return &HousePool[(int)house];
}

GameOptionsClass::GameOptionsClass(void) : GameSpeed(0)
{
}

MapClass::MapClass(void) : FlagRedrawCalls(0), LastForced(0)
{
}

void MapClass::Flag_To_Redraw(bool forced)
{
	FlagRedrawCalls++;
	LastForced = forced ? 1 : 0;
}

/* ---- messages ---- */

TextLabelClass::TextLabelClass(void) : UserData(0)
{
	memset(Text, 0, sizeof(Text));
}

MessageListClass::MessageListClass(void)
	: InitCalls(0), InitX(0), InitY(0), InitMaxMsg(0), InitMaxChars(0), InitHeight(0),
	  AddMessageCalls(0), LastColor(0), LastTimeout(0), LastMagic(0), LastCRC(0),
	  AddEditCalls(0), ManageCalls(0), InputCalls(0), DrawCalls(0), EditInitPos(0),
	  EditCurPos(0), Editing(0), PendingRemove(0), MaxChars(0)
{
	LastMessage[0] = 0;
	EditStorage[0] = 0;
}

void MessageListClass::Init(int x, int y, int max_msg, int maxchars, int height)
{
	InitCalls++;
	InitX = x;
	InitY = y;
	InitMaxMsg = max_msg;
	InitMaxChars = maxchars;
	InitHeight = height;
	MaxChars = maxchars;
	Editing = 0;
	PendingRemove = 0;
	EditStorage[0] = 0;
	EditInitPos = 0;
	EditCurPos = 0;
}

TextLabelClass * MessageListClass::Add_Message(char * txt, int color, TextPrintType style, int timeout,
	unsigned short magic_number, unsigned short crc)
{
	(void)style;
	AddMessageCalls++;
	strncpy(LastMessage, txt ? txt : "", sizeof(LastMessage) - 1);
	LastMessage[sizeof(LastMessage) - 1] = 0;
	LastColor = color;
	LastTimeout = timeout;
	LastMagic = magic_number;
	LastCRC = crc;
	return NULL;
}

TextLabelClass * MessageListClass::Add_Edit(int color, TextPrintType style, char * to, int width)
{
	(void)width;
	AddEditCalls++;
	if (Editing) {
		return NULL;
	}
	strncpy(EditStorage, to ? to : "", sizeof(EditStorage) - 1);
	EditStorage[sizeof(EditStorage) - 1] = 0;
	EditInitPos = (int)strlen(EditStorage);
	EditCurPos = EditInitPos;
	Editing = 1;
	PendingRemove = 0;
	(void)color;
	(void)style;
	return NULL;
}

char * MessageListClass::Get_Edit_Buf(void)
{
	if (!Editing) {
		return NULL;
	}
	return EditStorage + EditInitPos;
}

int MessageListClass::Manage(void)
{
	ManageCalls++;
	if (PendingRemove) {
		Editing = 0;
		PendingRemove = 0;
		return 1;
	}
	return 0;
}

int MessageListClass::Input(KeyNumType & input)
{
	InputCalls++;
	if (input == KN_NONE) {
		return 0;
	}
	if (!Editing) {
		return 0;
	}
	int ascii = input & 0xFF;
	if (ascii == (KN_ESC & 0xFF)) {
		PendingRemove = 1;
		input = KN_NONE;
		return 0;
	}
	if (ascii == (KN_RETURN & 0xFF)) {
		PendingRemove = 1;
		input = KN_NONE;
		return 3;
	}
	if (ascii == (KN_BACKSPACE & 0xFF)) {
		if (EditCurPos > EditInitPos) {
			EditCurPos--;
			EditStorage[EditCurPos] = 0;
			input = KN_NONE;
			return 2;
		}
		input = KN_NONE;
		return 0;
	}
	if (!(input & 0x1000) && !(input & KN_BUTTON) && ascii >= ' ' && ascii <= 127) {
		if ((EditCurPos - EditInitPos) < (MaxChars - 1) &&
			EditCurPos < (int)sizeof(EditStorage) - 1) {
			EditStorage[EditCurPos++] = (char)ascii;
			EditStorage[EditCurPos] = 0;
			input = KN_NONE;
			return 1;
		}
	}
	input = KN_NONE;
	return 0;
}

void MessageListClass::Draw(void)
{
	DrawCalls++;
}

int MessageListClass::Num_Messages(void)
{
	return AddMessageCalls;
}

void MessageListClass::Set_Width(int width)
{
	(void)width;
}

/* ---- message box ---- */

CCMessageBox::CCMessageBox(void)
{
}

int CCMessageBox::Process(int text)
{
	Stub_MessageBoxCalls++;
	Stub_LastMessageBoxText = text;
	Stub_LastMessageBoxCaption = 0;
	return 0;
}

int CCMessageBox::Process(int text, int caption)
{
	Stub_MessageBoxCalls++;
	Stub_LastMessageBoxText = text;
	Stub_LastMessageBoxCaption = caption;
	return 0;
}

int CCMessageBox::Process(int text, int caption, void * unused)
{
	(void)unused;
	return Process(text, caption);
}
