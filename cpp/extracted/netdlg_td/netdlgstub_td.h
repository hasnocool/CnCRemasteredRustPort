#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/NETDLG.CPP` needs from the object model.
//
// `NETDLG.CPP` (5433 lines) includes `function.h`, `tcpip.h` and
// `ccdde.h`. Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/NETDLG.CPP`: **2733 own live lines** reaching
// ColorListClass, CountDownTimerClass, DDEServerClass, EditClass,
// EventClass, GadgetClass, GaugeClass, HouseClass, IPXAddressClass,
// IPXGlobalConnClass, ListClass, TextButtonClass and TimerClass.
// Unlike the Red Alert twin (six `//PG` stubs over an `#if (0)` body),
// the TD body is live: Init/Shutdown_Network, Process_Global_Packet,
// Destroy_Connection, Remote/Server/Client_Remote_Connect, the
// Join/New/Fake dialogs, Compute_Name_CRC, Net_Reconnect_Dialog and
// Wait_For_Focus all ship compiled in.
//
// This stub supplies exactly the reached slice, flattened the way the
// other TD dialog stubs flatten it (confdlg_td/gamedlg_td/mplayer_td):
//
//   * the gadget hierarchy (Gadget/Control/Toggle/TextButton/Edit/
//     List/ColorList/Gauge) de-virtualised, with LinkClass folded into
//     GadgetClass (Next/Prev/Add_Tail) and a scripted Input queue
//     (`Stub_PushKey`) in place of the mouse/keyboard loop;
//   * GlobalPacketType and NodeNameType as the shipped union
//     overlays (the named structs alias one storage, as
//     DEFINES.H/SESSION.H declare; the GameInfo.Version and
//     Game.Version fields NETDLG.CPP writes are supplied here, as
//     the shipped SESSION.H in this tree does not declare them)
//     and IPXAddressClass over net/node byte arrays;
//   * IPXManagerClass (Ipx) and TcpipManagerClass (Winsock) as
//     recorders over scripted global-packet queues
//     (`Stub_PushGlobalPacket`), a scripted Init result and a
//     scripted response time; `Service()` advances the scripted
//     TickCount by one tick so the dialog wait loops terminate
//     deterministically on both sides;
//   * the EXTERNS.H multiplayer globals (MPlayer*, Games/Players
//     vectors, GPacket/GAddress, MetaPacket, NetOpen/NetStealth,
//     IsBridge/BridgeNet) with the shipped GLOBALS.CPP values;
//   * MessageListClass (Messages) narrowed to the reached surface
//     with the shipped Add_Edit/Get_Edit_Buf/Input(1=redraw,
//     2=refresh, 3=send)/Manage semantics, Map, HouseClass pool,
//     Options/Special/Scenario globals;
//   * the window/display layer (Fancy_Text_Print, Dialog_Box,
//     Draw_Caption, Draw_Box, Format_Window_String,
//     Load_Title_Screen, Blit_Hid_Page_To_Seen_Buff, Set_Palette,
//     Set_Logic_Page, Hires_Retrieve, String_Pixel_Width, mouse
//     recorders) and the free helpers (Text_String, Version_Number,
//     Calculate_CRC -- the shipped MiscAsm rol/add hash -- Add_CRC
//     verbatim from QUEUE.CPP, Cardinal/Fixed conversions from
//     COORDA.ASM, Bound, Build_MPlayerID/MPlayerID_To_ColorIndex
//     verbatim from FUNCTION.H, Read/Write_MultiPlayer_Settings,
//     Spawn_WChat, Send_Data_To_DDE_Server, CCDebugString,
//     CCMessageBox) as recorders over harness-set inputs.
//
// Shipped values pinned here (asserted by
// tools/prepare_netdlg_td.py): TXT_* ids (CONQUER.H), TPF_* flags
// (DEFINES.H TextPrintType), KN_* codes (WIN32LIB/KEYBOARD.H:
// KN_ESC = VK_ESCAPE|0x1000, KN_RETURN = VK_RETURN|0x1000,
// KN_LMOUSE = VK_LBUTTON|0x1000, KN_F4 = VK_F4|0x1000,
// KN_BUTTON = 0x8000, KN_M = KA_m), colors (WIN32LIB/WWSTD.H
// ColorType order, DEFINES.H CCPaletteType), BOXSTYLE_* order
// (DEFINES.H BoxStyleEnum), HousesType order (DEFINES.H), the
// NetCommandType order (SESSION.H), and the limits
// (MAX_PLAYERS/MPLAYER_NAME_MAX/MAX_MPLAYER_COLORS/
// COMPAT_MESSAGE_LENGTH/MAX_MESSAGE_LENGTH/
// MESSAGE_HEAD_MAGIC_NUMBER/MAX_EVENTS, DEFINES.H).
#ifndef NETDLGSTUB_TD_H
#define NETDLGSTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdio.h>
#include <stdlib.h>

#define PATCH 1

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define MAX_PLAYERS 6
#define MPLAYER_NAME_MAX 12
#define MAX_MPLAYER_COLORS 6
#define COMPAT_MESSAGE_LENGTH 28
#define MAX_MESSAGE_LENGTH (COMPAT_MESSAGE_LENGTH * 3)
#define MESSAGE_HEAD_MAGIC_NUMBER 0xFACE
#define MAX_EVENTS 256
#define CREDITSBUF_MAX 5
#define MPLAYER_BUILD_LEVEL_MAX 7

/* `WIN32LIB/WWSTD.H` ColorType order. */
enum {
	TBLACK = 0,
	PURPLE,
	CYAN,
	GREEN,
	LTGREEN,
	YELLOW,
	PINK,
	BROWN,
	RED,
	LTCYAN,
	LTBLUE,
	BLUE,
	BLACK,
	GREY,
	LTGREY,
	WHITE
};

/* `DEFINES.H` CCPaletteType (reached names). */
enum {
	CC_GDI_COLOR = YELLOW,
	CC_NOD_COLOR = RED,
	CC_BLUE_GREEN = CYAN,
	CC_BLUE_GREY = LTBLUE,
	CC_ORANGE = PURPLE,
	CC_GREEN = GREEN,
	CC_TAN = BROWN,
	CC_GREEN_SHADOW = 140,
	CC_GREEN_BKGD = 141,
	CC_LIGHT_GREEN = 159,
	CC_BRIGHT_GREEN = 167
};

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

/* `DEFINES.H` PlayerColorType, trimmed to the reached shape. */
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,
	PCOLOR_COUNT,
	PCOLOR_FIRST = 0
} PlayerColorType;

/* `SESSION.H` GameType order. */
typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `SESSION.H` NetCommandType order. */
typedef enum NetCommandType {
	NET_QUERY_GAME,
	NET_ANSWER_GAME,
	NET_QUERY_PLAYER,
	NET_ANSWER_PLAYER,
	NET_CHAT_ANNOUNCE,
	NET_CHAT_REQUEST,
	NET_QUERY_JOIN,
	NET_CONFIRM_JOIN,
	NET_REJECT_JOIN,
	NET_GAME_OPTIONS,
	NET_SIGN_OFF,
	NET_GO,
	NET_MESSAGE,
	NET_PING,
	NET_LOADGAME
} NetCommandType;

/* `DEFINES.H` TextPrintType (reached flags). */
typedef unsigned short TextPrintType;
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_NOSHADOW = 0x0010,
	TPF_FULLSHADOW = 0x0040,
	TPF_CENTER = 0x0100,
	TPF_RIGHT = 0x0200,
	TPF_USE_GRAD_PAL = 0x4000
};

/* `DEFINES.H` BoxStyleEnum order. */
typedef enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN,
	BOXSTYLE_RAISED,
	BOXSTYLE_BLUE_UP,
	BOXSTYLE_DIS_DOWN,
	BOXSTYLE_DIS_RAISED,
	BOXSTYLE_RAISED_ARROW,
	BOXSTYLE_GREEN_DOWN,
	BOXSTYLE_GREEN_RAISED,
	BOXSTYLE_GREEN_DIS_DOWN,
	BOXSTYLE_GREEN_DIS_RAISED,
	BOXSTYLE_GREEN_BOX,
	BOXSTYLE_GREEN_BORDER,
	BOXSTYLE_COUNT
} BoxStyleEnum;

/* `WIN32LIB/KEYBOARD.H` KeyNumType (reached codes). VK_* values are
** the win32shim windows.h ones (VK_ESCAPE 0x1B, VK_RETURN 0x0D,
** VK_LBUTTON 0x01, VK_F4 0x73); WWKEY_VK_BIT = 0x1000,
** WWKEY_BTN_BIT = 0x8000. KA_m is 'm' in the shipped KA_ enum
** (KA_SPACE = 32 anchor, KA_m = 109). */
typedef int KeyNumType;
enum {
	KN_NONE = 0,
	KN_RETURN = 0x100D,
	KN_ESC = 0x101B,
	KN_BACKSPACE = 0x1008,
	KN_LMOUSE = 0x1001,
	KN_F4 = 0x1073,
	KN_M = 109,
	KN_BUTTON = 0x8000
};

/* TXT_* ids, `CONQUER.H` verbatim (reached names). */
#define TXT_NONE 0
#define TXT_CANCEL 27
#define TXT_OK 37
#define TXT_ON 189
#define TXT_OFF 190
#define TXT_G_D_I 241
#define TXT_N_O_D 242
#define TXT_JOIN_NETWORK_GAME 254
#define TXT_NEW 255
#define TXT_JOIN 256
#define TXT_SEND_MESSAGE 257
#define TXT_YOUR_NAME 258
#define TXT_SIDE_COLON 259
#define TXT_COLOR_COLON 260
#define TXT_GAMES 261
#define TXT_PLAYERS 262
#define TXT_SCENARIO_COLON 263
#define TXT_NOT_FOUND 264
#define TXT_START_CREDITS_COLON 265
#define TXT_BASES_COLON 266
#define TXT_TIBERIUM_COLON 267
#define TXT_CRATES_COLON 268
#define TXT_AI_PLAYERS_COLON 269
#define TXT_REQUEST_DENIED 270
#define TXT_UNABLE_PLAY_WAAUGH 271
#define TXT_NOTHING_TO_JOIN 272
#define TXT_NAME_ERROR 273
#define TXT_YOURGAME_OUTDATED 275
#define TXT_DESTGAME_OUTDATED 276
#define TXT_THATGUYS_GAME 277
#define TXT_THATGUYS_GAME_BRACKET 278
#define TXT_NETGAME_SETUP 279
#define TXT_REJECT 280
#define TXT_CANT_REJECT_SELF 281
#define TXT_SELECT_PLAYER_REJECT 282
#define TXT_BASES_ON 283
#define TXT_BASES_OFF 284
#define TXT_CRATES_ON 285
#define TXT_CRATES_OFF 286
#define TXT_AI_PLAYERS_ON 287
#define TXT_AI_PLAYERS_OFF 288
#define TXT_SCENARIOS 289
#define TXT_ONLY_ONE 291
#define TXT_OOPS 292
#define TXT_TO_ALL 294
#define TXT_CONNECTION_LOST 296
#define TXT_LEFT_GAME 297
#define TXT_FROM 337
#define TXT_COUNT 638
#define TXT_LEVEL 639
#define TXT_CAPTURE_THE_FLAG 644
#define TXT_GAME_IS_CLOSED 664
#define TXT_NAME_MUSTBE_UNIQUE 665
#define TXT_RECONNECTING_TO 666
#define TXT_TIME_ALLOWED 668
#define TXT_PRESS_ESC 669
#define TXT_JUST_YOU_AND_ME 670
#define TXT_CONNECTING 728
#define TXT_TIBERIUM_ON 67
#define TXT_TIBERIUM_OFF 68
#define TXT_CAPTURE_THE_FLAG_COLON 671
#define TXT_GAMENAME_MUSTBE_UNIQUE 663
#define TXT_WAITING_FOR_CONNECTIONS 667

/* `IPX.H` address element types. */
typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

/* `IPXADDR.H` IPXAddressClass, flattened (members public here). */
class IPXAddressClass {
	public:
		IPXAddressClass(void);
		IPXAddressClass(NetNumType net, NetNodeType node);
		void Set_Address(NetNumType net, NetNodeType node);
		void Get_Address(NetNumType net, NetNodeType node);
		bool Is_Broadcast(void);
		int operator==(IPXAddressClass const & addr) const;
		int operator!=(IPXAddressClass const & addr) const;
		unsigned char NetworkNumber[4];
		unsigned char NodeAddress[6];
};

/* `SPECIAL.H` SpecialClass, reached bit fields as plain fields. */
class SpecialClass {
	public:
		SpecialClass(void);
		unsigned int IsCaptureTheFlag;
		unsigned int IsTGrowth;
		unsigned int IsTSpread;
};

/* `SESSION.H` GlobalPacketType, reached members, as the shipped
** union (DEFINES.H:2715ff / SESSION.H:276ff): the named structs
** overlay one storage. GameInfo carries the Version field
** NETDLG.CPP writes (DEFINES.H GameInfo; SESSION.H's lacks it).
** NameCRC is `unsigned long` in the shipped headers -- 32-bit on
** Win32 -- pinned to uint32_t here so the Linux build truncates
** exactly where Win32 wraps. */
typedef struct GlobalPacketType {
	NetCommandType Command;
	char Name[MPLAYER_NAME_MAX];
	union {
	struct {
		unsigned int IsOpen;
		cnc_ulong Version;
	} GameInfo;
	struct {
		HousesType House;
		unsigned int Color;
		uint32_t NameCRC;
		cnc_ulong MinVersion;
		cnc_ulong MaxVersion;
	} PlayerInfo;
	struct {
		unsigned char Scenario;
		unsigned int Credits;
		unsigned int IsBases;
		unsigned int IsTiberium;
		unsigned int IsGoodies;
		unsigned int IsGhosties;
		unsigned char BuildLevel;
		unsigned char UnitCount;
		int Seed;
		SpecialClass Special;
		unsigned int GameSpeed;
		cnc_ulong Version;
	} ScenarioInfo;
	struct {
		char Buf[COMPAT_MESSAGE_LENGTH];
		unsigned char Color;
		uint32_t NameCRC;
		cnc_ulong ID;
	} Message;
	struct {
		int OneWay;
	} ResponseTime;
	struct {
		int Why;
	} Reject;
	struct {
		cnc_ulong ID;
		unsigned char Color;
	} Chat;
	};
	GlobalPacketType(void) {}
} GlobalPacketType;

/* `SESSION.H:230-249` NodeNameType, reached members, as the shipped
** union: Game/Player/Chat overlay one storage after Name/Address
** (the same shape GlobalPacketType above keeps). Game carries the
** Version field NETDLG.CPP writes (`who->Game.Version`,
** `Games[i]->Game.Version`); SESSION.H's Game has only
** IsOpen/LastTime -- the same stub merge GlobalPacketType.GameInfo
** needed for its Version (DEFINES.H has no NodeNameType at all;
** SESSION.H is the sole original). Player and Chat match
** SESSION.H member-for-member, order and types included. */
typedef struct NodeNameType {
	char Name[MPLAYER_NAME_MAX];
	IPXAddressClass Address;
	union {
	struct {
		unsigned char IsOpen;
		cnc_ulong LastTime;
		cnc_ulong Version;
	} Game;
	struct {
		HousesType House;
		unsigned char Color;
		HousesType ID;
	} Player;
	struct {
		cnc_ulong LastTime;
		unsigned char LastChance;
		unsigned char Color;
	} Chat;
	};
	NodeNameType(void);
} NodeNameType;

/* Bounded vector standing in for `VECTOR.H` DynamicVectorClass<T>:
** Add appends, Delete(int) erases by index, Delete(T) erases by
** value, Clear empties. Storage zero-initialised. */
template <typename T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ItemCount(0) {}
		int Count(void) const { return ItemCount; }
		T & operator[](int index) { return Items[index]; }
		T const & operator[](int index) const { return Items[index]; }
		void Add(T item) {
			if (ItemCount < 64) {
				Items[ItemCount++] = item;
			}
		}
		void Delete(int index) {
			if (index < 0 || index >= ItemCount) {
				return;
			}
			for (int i = index; i + 1 < ItemCount; i++) {
				Items[i] = Items[i + 1];
			}
			ItemCount--;
		}
		void Delete(NodeNameType * item) {
			for (int i = 0; i < ItemCount; i++) {
				if (Items[i] == (T)item) {
					Delete(i);
					return;
				}
			}
		}
		void Clear(void) { ItemCount = 0; }
		T Items[64];
		int ItemCount;
};

/* ---- gadget hierarchy, de-virtualised (LinkClass folded in) ---- */

class GadgetClass {
	public:
		enum FlagEnum {
			LEFTPRESS = 0x0001,
			LEFTHELD = 0x0002,
			LEFTRELEASE = 0x0004,
			LEFTUP = 0x0008,
			RIGHTPRESS = 0x0010,
			RIGHTHELD = 0x0020,
			RIGHTRELEASE = 0x0040,
			RIGHTUP = 0x0080,
			KEYBOARD = 0x0100
		};
		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky = false);
		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass & Add_Head(GadgetClass & object);
		GadgetClass * Get_Next(void) const;
		GadgetClass * Get_Prev(void) const;
		GadgetClass * Remove(void);
		void Zap(void);
		KeyNumType Input(void);
		void Draw_All(bool forced = true);
		int Draw_Me(int forced = false);
		void Flag_To_Redraw(void);
		void Flag_List_To_Redraw(void);
		void Clear_Focus(void);
		void Set_Focus(void);
		bool Has_Focus(void);
		void Disable(void);
		void Enable(void);
		unsigned Get_ID(void) const { return 0; }
		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
		GadgetClass * Next;
		GadgetClass * Prev;
		int CNC_Kind;
		int CNC_DrawAllCalls;
		int CNC_FlagRedrawCalls;
};

class ControlClass : public GadgetClass {
	public:
		ControlClass(void);
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags = LEFTPRESS | RIGHTPRESS, int sticky = false);
		unsigned Get_ID(void) const { return ID; }
		unsigned ID;
		GadgetClass * Peer;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(void);
		ToggleClass(unsigned id, int x, int y, int w, int h,
			unsigned flags = LEFTPRESS | RIGHTPRESS, int sticky = false);
		void Turn_On(void);
		void Turn_Off(void);
		unsigned IsPressed;
		unsigned IsOn;
};

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(void);
		TextButtonClass(unsigned id, char const * text, TextPrintType style,
			int x, int y, int w = -1, int h = -1, int blackborder = false);
		TextButtonClass(unsigned id, int text, TextPrintType style,
			int x, int y, int w = -1, int h = -1, int blackborder = false);
		void Set_Text(char const * text, bool resize = false);
		void Set_Text(int text, bool resize = false);
		void Set_Style(TextPrintType style) { PrintFlags = style; }
		int TextID;
		char const * String;
		TextPrintType PrintFlags;
		unsigned IsBlackBorder;
};

class EditClass : public ControlClass {
	public:
		typedef enum EditStyle {
			ALPHA = 0x0001,
			NUMERIC = 0x0002,
			MISC = 0x0004,
			UPPERCASE = 0x0008,
			ALPHANUMERIC = (int)ALPHA | (int)NUMERIC | (int)MISC
		} EditStyle;
		EditClass(void);
		EditClass(int id, char * text, int max_len, TextPrintType flags,
			int x, int y, int w = -1, int h = -1, EditStyle style = ALPHANUMERIC);
		void Set_Text(char * text, int max_len);
		void Set_Color(int color) { Color = color; }
		char * String;
		int MaxLength;
		int Length;
		int Color;
		TextPrintType TextFlags;
		EditStyle EditFlags;
		int IsReadOnly;
};

class ListClass : public ControlClass {
	public:
		ListClass(void);
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);
		int Add_Item(char const * text);
		int Add_Item(int text);
		int Count(void) const { return ItemCount; }
		int Current_Index(void);
		char const * Current_Item(void);
		char const * Get_Item(int index) const;
		void Remove_Item(char const * text);
		void Set_Selected_Index(int index);
		void Set_Tabs(int const * tabs);
		int Set_View_Index(int index);
		char const * Items[64];
		int ItemCount;
		int SelectedIndex;
		int const * Tabs;
		TextPrintType TextFlags;
		void const * UpShape;
		void const * DownShape;
};

class ColorListClass : public ListClass {
	public:
		typedef enum SelectEnum {
			SELECT_NONE,
			SELECT_HIGHLIGHT,
			SELECT_BOX,
			SELECT_BAR,
			SELECT_INVERT
		} SelectStyleType;
		ColorListClass(void);
		ColorListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);
		int Add_Item(char const * text, char color = WHITE);
		int Add_Item(int text, char color = WHITE);
		void Remove_Item(char const * text);
		void Set_Selected_Style(SelectStyleType style, int color = -1);
		DynamicVectorClass<char> Colors;
		SelectStyleType Style;
		int SelectColor;
};

class GaugeClass : public ControlClass {
	public:
		GaugeClass(void);
		GaugeClass(unsigned id, int x, int y, int w, int h);
		int Set_Maximum(int value);
		int Set_Value(int value);
		int Get_Value(void) const { return CurValue; }
		int MaxValue;
		int CurValue;
		unsigned IsColorized;
};

/* ---- timers ---- */

class TimerClass {
	public:
		TimerClass(void);
		cnc_long Time(void);
		cnc_long Set(cnc_long value, int start = true);
		cnc_long Now;
};

class CountDownTimerClass {
	public:
		CountDownTimerClass(void);
		CountDownTimerClass(int timer, cnc_long set, int on = false);
		cnc_long Set(cnc_long set, int start = true);
		cnc_long Time(void);
		cnc_long DelayTime;
		cnc_long Started;
		int ActiveFlag;
};

/* ---- display / window layer ---- */

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		int Get_Width(void);
		int Get_Height(void);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		int Width;
		int Height;
		int FillCalls;
		int FillX0;
		int FillY0;
		int FillX1;
		int FillY1;
		int FillColor;
};

class AllSurfacesClass {
	public:
		AllSurfacesClass(void);
		int SurfacesRestored;
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass * LogicPage;
extern AllSurfacesClass AllSurfaces;
extern unsigned char * Palette;

void Fancy_Text_Print(char const * text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag);
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, int filled);
int Format_Window_String(char * string, int maxlinelen, int & width, int & height);
void Load_Title_Screen(char * name, GraphicViewPortClass * video_page, unsigned char * palette);
void Blit_Hid_Page_To_Seen_Buff(void);
void Set_Palette(unsigned char * palette);
void Set_Logic_Page(GraphicViewPortClass & page);
void const * Hires_Retrieve(char * name);
unsigned String_Pixel_Width(char const * string);
char const * Text_String(int string);
void Show_Mouse(void);
void Hide_Mouse(void);
int Get_Mouse_State(void);
int Bound(int original, int min, int max);
char * strupr(char * str);
int stricmp(char const * first, char const * second);
cnc_long Calculate_CRC(void * buffer, cnc_long length);
void Add_CRC(cnc_ulong * crc, cnc_ulong val);
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal);
unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed);
int Version_Number(void);
void CCDebugString(char * string);
void Read_MultiPlayer_Settings(void);
void Write_MultiPlayer_Settings(void);
bool Spawn_WChat(bool can_launch);

template <class T>
inline T MAX(T a, T b)
{
	return (a > b) ? a : b;
}
template <class T>
inline T MIN(T a, T b)
{
	return (a < b) ? a : b;
}

/* `FUNCTION.H` verbatim helpers. */
inline PlayerColorType MPlayerID_To_ColorIndex(unsigned short id)
{
	return (PlayerColorType)(id >> 4);
}
inline unsigned short Build_MPlayerID(int c_idx, HousesType htype)
{
	return (unsigned short)((c_idx << 4) | htype);
}

/* ---- keyboard / mouse state ---- */

class WWKeyboardClass {
	public:
		WWKeyboardClass(void);
		int MouseQX;
		int MouseQY;
};
extern WWKeyboardClass * _Kbd;

class Keyboard {
	public:
		static KeyNumType Check(void);
		static KeyNumType Get(void);
		static void Clear(void);
};

extern bool GameInFocus;
extern bool InMainLoop;
extern void * MainWindow;

/* ---- IPX / TCPIP managers ---- */

class IPXManagerClass {
	public:
		IPXManagerClass(void);
		int Init(void);
		int Is_IPX(void);
		void Set_Timing(cnc_ulong retrydelta, cnc_ulong maxretries, cnc_ulong timeout);
		void Set_Bridge(NetNumType bridge);
		bool Create_Connection(int id, char * name, IPXAddressClass * address);
		bool Delete_Connection(int id);
		int Num_Connections(void);
		int Connection_ID(int index);
		char * Connection_Name(int id);
		IPXAddressClass * Connection_Address(int id);
		int Connection_Index(int id);
		int Send_Global_Message(void * buf, int buflen, int ack_req = 0, IPXAddressClass * address = NULL);
		int Get_Global_Message(void * buf, int * buflen, IPXAddressClass * address, unsigned short * product_id);
		int Service(void);
		int Global_Num_Send(void);
		int Global_Num_Receive(void);
		cnc_ulong Global_Response_Time(void);
		void Configure_Debug(int index, int offset, int size, char ** names, int maxnames);
		void Mono_Debug_Print(int index, int refresh = 0);
		/* scripted/recorder state, harness-visible */
		int InitResult;
		int ServiceCalls;
		int SendCalls;
		int LastAck;
		int LastLen;
		GlobalPacketType LastSent;
		int TimingRetry;
		int TimingMaxRetries;
		int TimingTimeout;
		unsigned char BridgeNetNum[4];
		int NumSendScript;
		cnc_ulong ResponseTimeScript;
		bool CreateResult;
		int CreateCalls;
		int LastCreateID;
		char LastCreateName[64];
		int DeleteCalls;
		int LastDeleteID;
		char ConnNameBuf[64];
		int GetCalls;
};

extern IPXManagerClass Ipx;

class TcpipManagerClass {
	public:
		TcpipManagerClass(void);
		int Get_Connected(void);
		int Connected;
};
extern TcpipManagerClass Winsock;

/* ---- DDE ---- */

class DDEServerClass {
	public:
		enum {
			DDE_PACKET_START_MPLAYER_GAME,
			DDE_PACKET_GAME_RESULTS,
			DDE_PACKET_HEART_BEAT,
			DDE_TICKLE,
			DDE_CONNECTION_FAILED
		};
		DDEServerClass(void);
		char * Get_MPlayer_Game_Info(void);
		int Get_MPlayer_Game_Info_Length(void);
		char * GameInfo;
		int GameInfoLength;
};
extern DDEServerClass DDEServer;
typedef int BOOL;
BOOL Send_Data_To_DDE_Server(char * data, int length, int packet_type);

/* ---- game objects / globals ---- */

class HouseClass {
	public:
		HouseClass(void);
		static HouseClass * As_Pointer(HousesType house);
		unsigned int IsHuman;
		unsigned int IsStarted;
		HousesType HouseID;
};

class EventClass {
	public:
		char Opaque[64];
};

/* `OPTIONS.H` GameOptionsClass, reached field. */
class GameOptionsClass {
	public:
		GameOptionsClass(void);
		unsigned int GameSpeed;
};
extern GameOptionsClass Options;

class MapClass {
	public:
		MapClass(void);
		void Flag_To_Redraw(bool forced);
		int FlagRedrawCalls;
		int LastForced;
};
extern MapClass Map;

class TextLabelClass {
	public:
		TextLabelClass(void);
		char Text[256];
		int UserData;
};

class MessageListClass {
	public:
		MessageListClass(void);
		void Init(int x, int y, int max_msg, int maxchars, int height);
		TextLabelClass * Add_Message(char * txt, int color, TextPrintType style, int timeout,
			unsigned short magic_number, unsigned short crc);
		TextLabelClass * Add_Edit(int color, TextPrintType style, char * to, int width);
		char * Get_Edit_Buf(void);
		int Manage(void);
		int Input(KeyNumType & input);
		void Draw(void);
		int Num_Messages(void);
		void Set_Width(int width);
		/* recorder state */
		int InitCalls;
		int InitX;
		int InitY;
		int InitMaxMsg;
		int InitMaxChars;
		int InitHeight;
		int AddMessageCalls;
		char LastMessage[256];
		int LastColor;
		int LastTimeout;
		unsigned short LastMagic;
		unsigned short LastCRC;
		int AddEditCalls;
		int ManageCalls;
		int InputCalls;
		int DrawCalls;
		char EditStorage[256];
		int EditInitPos;
		int EditCurPos;
		int Editing;
		int PendingRemove;
		int MaxChars;
};
extern MessageListClass Messages;

class CCMessageBox {
	public:
		CCMessageBox(void);
		int Process(int text);
		int Process(int text, int caption);
		int Process(int text, int caption, void * unused);
};

extern TimerClass TickCount;
extern SpecialClass Special;
extern GameType GameToPlay;
extern unsigned int Scenario;
extern int ScenarioIdx;
extern bool IsV107;
extern bool NetOpen;
extern bool NetStealth;
extern int IsBridge;
extern IPXAddressClass BridgeNet;
extern char * MetaPacket;
extern int MetaSize;
extern GlobalPacketType GPacket;
extern int GPacketlen;
extern IPXAddressClass GAddress;
extern unsigned short GProductID;

extern char MPlayerName[MPLAYER_NAME_MAX];
extern char MPlayerGameName[MPLAYER_NAME_MAX];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern int MPlayerCount;
extern unsigned char MPlayerLocalID;
extern int MPlayerColorIdx;
extern int MPlayerPrefColor;
extern HousesType MPlayerHouse;
extern int MPlayerBases;
extern int MPlayerCredits;
extern int MPlayerTiberium;
extern int MPlayerGoodies;
extern int MPlayerGhosts;
extern int MPlayerSolo;
extern int MPlayerUnitCount;
extern cnc_ulong MPlayerMaxAhead;
extern int MPlayerCountMin[2];
extern int MPlayerCountMax[2];
extern int MPlayerTColors[MAX_MPLAYER_COLORS];
extern int MPlayerGColors[MAX_MPLAYER_COLORS];
extern int ColorUsed[MAX_MPLAYER_COLORS];
extern int TheirProcessTime[MAX_PLAYERS - 1];
extern unsigned int BuildLevel;
extern int Seed;
extern int CustomSeed;
extern int MPlayerMax;
extern bool GameStatisticsPacketSent;
extern DynamicVectorClass<NodeNameType *> Games;
extern DynamicVectorClass<NodeNameType *> Players;
extern DynamicVectorClass<char *> MPlayerScenarios;
extern DynamicVectorClass<int> MPlayerFilenum;

/* `IPXGCONN.H:70` product id every global packet must carry. */
class IPXGlobalConnClass {
	public:
		enum { COMMAND_AND_CONQUER = 0xaa01 };
};

/* Declarations the shipped FUNCTION.H/EXTERNS.H carry for this unit's
** own definitions (NETDLG.CPP defines them below the early callers). */
bool Init_Network(void);
void Shutdown_Network(void);
bool Remote_Connect(void);
bool Client_Remote_Connect(void);
bool Server_Remote_Connect(void);
void Destroy_Connection(int id, int error);
bool Process_Global_Packet(GlobalPacketType * packet, IPXAddressClass * address);
cnc_ulong Compute_Name_CRC(char * name);
void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, cnc_ulong timeval);
void Wait_For_Focus(void);
void Call_Back(void);
extern int Stub_CallBackCalls;

#ifndef SW_SHOWMAXIMIZED
#define SW_SHOWMAXIMIZED 3
#endif
extern "C" int ShowWindow(void * hwnd, int cmd);
extern "C" int SetForegroundWindow(void * hwnd);

/* ---- stub script controls (harness-visible, both sides) ---- */

void Stub_PushKey(int key);
void Stub_ClearKeys(void);
void Stub_PushGlobalPacket(GlobalPacketType const & packet, IPXAddressClass const & address);
void Stub_ClearGlobalPackets(void);
int Stub_PendingGlobalPackets(void);
void Stub_ResetAll(void);
void Stub_SetTick(cnc_long now);
void Stub_SetMouseState(int count);
void Stub_SetFocusAfterChecks(int count);
extern int Stub_VersionValue;
extern int Stub_ReadSettingsCalls;
extern int Stub_WriteSettingsCalls;
extern int Stub_SpawnWChatResult;
extern int Stub_SendDDECalls;
extern int Stub_SendDDEResult;
extern int Stub_MessageBoxCalls;
extern int Stub_LastMessageBoxText;
extern int Stub_LastMessageBoxCaption;
extern int Stub_DebugStringCalls;
extern char Stub_LastDebugString[256];
extern int Stub_TextPrintCalls;
extern char Stub_LastPrintText[256];
extern int Stub_LastPrintX;
extern int Stub_LastPrintY;
extern int Stub_LastPrintFore;
extern int Stub_LastPrintBack;
extern unsigned short Stub_LastPrintFlags;
extern int Stub_DialogBoxCalls;
extern int Stub_DrawBoxCalls;
extern int Stub_LoadTitleCalls;
extern int Stub_SetPaletteCalls;
extern int Stub_BlitCalls;
extern int Stub_MouseState;
extern int Stub_ShowMouseCalls;
extern int Stub_HideMouseCalls;
extern int Stub_FocusChecks;
extern int Stub_FocusAfterChecks;
extern int Stub_ShowWindowCalls;
extern int Stub_SetForegroundCalls;

#endif
