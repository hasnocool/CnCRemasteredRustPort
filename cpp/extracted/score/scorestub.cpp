#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour the score unit's closure carries -- recorders and scripted
// fixtures, not the object model.
//
// `TIBERIANDAWN/SCORE.CPP`'s own bodies are the `ScoreAnimClass` hierarchy,
// `TextBlitClass`, `ScoreClass::Presentation` and its graph/credit/name
// helpers, the infantry-men bar-graph helpers, `Call_Back_Delay`,
// `Cycle_Wait_Click`, `Multi_Score_Presentation` and (under the undefined
// `WRITE_LBM`) the LBM writer. Everything those bodies reach outside the
// unit is supplied here:
//
//   * every drawing/palette/animation/sound/mouse/theme call appends one
//     event to the shared record (op + six argument words, plus a rolling
//     FNV hash over every argument, including the ones the bounded event
//     array does not store) -- see `CNC_Score_Record` below; the Rust crate
//     (`rust/cnc_score_td/src/lib.rs`) repeats this layout and algorithm
//     verbatim, and the differential harness compares them;
//   * the countdown timers run over one global tick that `Call_Back`
//     advances, which is the shipped system-timer relationship;
//   * houses, logic owners, infantry controls, the hall-of-fame file, the
//     multiplayer table, the keyboard queue and the random source are
//     scripted fixtures the harness presets identically on both sides.
//
// Pointer-valued arguments are never recorded raw: shapes, samples and
// text are content hashes, remap/palette tables are fixed-length content
// hashes, and the named pages/palettes are small integer identities.
#include "score.h"

#include <stdint.h>
#include <string.h>

// --- the shared record -----------------------------------------------------
// Layout repeated verbatim in rust/cnc_gamedlg_td's sibling
// rust/cnc_score_td/src/lib.rs and cpp/harness/score_td_diff.cpp.

struct CNC_Score_Event {
	int op;
	int a;
	int b;
	int c;
	int d;
	int e;
	int f;
};

struct CNC_Score_Record {
	unsigned int Hash;
	int TotalEvents;
	int OpCounts[64];
	int CallBacks;
	int GetKeyCalls;
	int CheckKeyCalls;
	int KeyboardClears;
	int InputExhausted;
	int FirstGetKeyTick;
	int TextStringCalls;
	int StringWidthCalls;
	int HallScore[7];
	int HallLevel[7];
	unsigned int HallNameHash[7];
	cnc_long Ticks;
	CNC_Score_Event Events[512];
};

enum CNC_Score_Op {
	CNC_OP_Callback = 1,
	CNC_OP_PlaySample = 2,
	CNC_OP_SoundEffect = 3,
	CNC_OP_DrawShape = 4,
	CNC_OP_PrintText = 5,
	CNC_OP_PrintInt = 6,
	CNC_OP_FillRect = 7,
	CNC_OP_DrawLine = 8,
	CNC_OP_Blit = 9,
	CNC_OP_Scale = 10,
	CNC_OP_ClearPage = 11,
	CNC_OP_Retrieve = 12,
	CNC_OP_SetLogicPage = 13,
	CNC_OP_SetPalette = 14,
	CNC_OP_SetFontPalette = 15,
	CNC_OP_SetFont = 16,
	CNC_OP_FadePalette = 17,
	CNC_OP_ReadInterpPal = 18,
	CNC_OP_IncreaseLum = 19,
	CNC_OP_Interpolate = 20,
	CNC_OP_OpenAnim = 21,
	CNC_OP_AnimateFrame = 22,
	CNC_OP_CloseAnim = 23,
	CNC_OP_BitIt = 24,
	CNC_OP_HideMouse = 25,
	CNC_OP_ShowMouse = 26,
	CNC_OP_ShakeScreen = 27,
	CNC_OP_QueueSong = 28,
	CNC_OP_OverrideMouse = 29,
	CNC_OP_EraseMouse = 30,
	CNC_OP_DrawMouse = 31,
	CNC_OP_Lock = 32,
	CNC_OP_Unlock = 33,
	CNC_OP_GetBuffer = 34,
	CNC_OP_FileOpen = 35,
	CNC_OP_FileClose = 36,
	CNC_OP_FileRead = 37,
	CNC_OP_FileWrite = 38,
	CNC_OP_ShapeCount = 39,
	CNC_OP_AnimFrameCount = 40,
	CNC_OP_Random = 41,
	CNC_OP_FileAvailable = 42,
	CNC_OP_AsPointer = 43,
	CNC_OP_NewBuffer = 44,
	CNC_OP_BlitHidToSeen = 45,
	CNC_OP_DisableUncompressed = 46,
	CNC_OP_EnableUncompressed = 47
};

namespace {

CNC_Score_Record Record;
cnc_long TickValue;
uint32_t RandomState;
int NextPageId;
int ShapeCountResult;
int AnimFrameCountResult;

unsigned int HashBytes(void const * data, int maxlen, bool stop_at_nul)
{
	unsigned int hash = 2166136261u;
	if (data == 0) {
		return (0u);
	}
	unsigned char const * p = (unsigned char const *)data;
	for (int i = 0; i < maxlen; i++) {
		unsigned char ch = p[i];
		if (stop_at_nul && ch == 0) {
			break;
		}
		hash ^= (unsigned int)ch;
		hash *= 16777619u;
	}
	return (hash);
}

unsigned int HashText(char const * text)
{
	return (HashBytes(text, 64, true));
}

void HashWord(int word)
{
	Record.Hash ^= (unsigned int)word;
	Record.Hash *= 16777619u;
}

void Rec(int op, int a, int b, int c, int d, int e, int f, int extra1 = 0, int extra2 = 0, int extra3 = 0, int extra4 = 0)
{
	HashWord(op);
	HashWord(a);
	HashWord(b);
	HashWord(c);
	HashWord(d);
	HashWord(e);
	HashWord(f);
	HashWord(extra1);
	HashWord(extra2);
	HashWord(extra3);
	HashWord(extra4);
	if (Record.TotalEvents < 512) {
		CNC_Score_Event & ev = Record.Events[Record.TotalEvents];
		ev.op = op;
		ev.a = a;
		ev.b = b;
		ev.c = c;
		ev.d = d;
		ev.e = e;
		ev.f = f;
	}
	Record.TotalEvents++;
	if (op >= 0 && op < 64) {
		Record.OpCounts[op]++;
	}
}

int PageIdOf(GraphicViewPortClass * page)
{
	return (page ? page->CNC_PageId : 0);
}

unsigned char PaletteData[768];
unsigned char BlackData[768];
unsigned char GameData[768];

int PaletteIdOf(unsigned char * palette)
{
	if (palette == PaletteData) return (1);
	if (palette == BlackData) return (2);
	if (palette == GameData) return (3);
	return (0);
}

int FontIdOf(void const * font)
{
	if (font == ScoreFontPtr) return (1);
	if (font == (void const *)0x0BADF00D) return (2);
	return (0);
}

char const * TextForId(int id)
{
	switch (id) {
		case TXT_CLICK_CONTINUE: return ("CLICK TO CONTINUE");
		case TXT_SCORE_TIME: return ("TIME:");
		case TXT_SCORE_LEAD: return ("LEADERSHIP:");
		case TXT_SCORE_EFFI: return ("EFFICIENCY:");
		case TXT_SCORE_TOTA: return ("TOTAL SCORE:");
		case TXT_SCORE_CASU: return ("CASUALTIES:");
		case TXT_SCORE_BUIL: return ("BUILDINGS LOST");
		case TXT_SCORE_BUIL1: return ("BUILDINGS");
		case TXT_SCORE_BUIL2: return ("LOST:");
		case TXT_SCORE_TOP: return ("TOP SCORES");
		case TXT_SCORE_ENDCRED: return ("ENDING CREDITS:");
		case TXT_SCORE_TIMEFORMAT1: return ("%dh %dm");
		case TXT_SCORE_TIMEFORMAT2: return ("%dm");
		case TXT_KILLS_COLON: return ("VICT.:");
		case TXT_ALLIES: return ("ALLIES:");
		case TXT_SOVIET: return ("SOVIET:");
		case TXT_COMMANDER: return ("COMMANDER:");
		case TXT_BATTLES_WON: return ("BATTLES WON:");
		default: return ("#");
	}
}

struct TextSlot {
	int id;
	char buf[48];
};
TextSlot TextPool[32];
int TextPoolCount;

struct ShapeSlot {
	char buf[64];
};
ShapeSlot ShapePool[32];
int ShapePoolCount;

HouseTypeClass HouseTypes[20];
HouseClass Houses[20];
ObjectClass LogicObjects[64];
int LogicOwnerValues[64];
int LogicOwnerCount;

InfantryTypeClass InfantryE1;
InfantryTypeClass InfantryE5;
InfantryTypeClass InfantryC1;
InfantryTypeClass InfantryTanya;

void InitInfantry(InfantryTypeClass & obj)
{
	for (int a = 0; a < DO_COUNT; a++) {
		obj.DoControls[a].Frame = a * 20;
		obj.DoControls[a].Count = 4;
		obj.DoControls[a].Jump = 6;
	}
}

unsigned char FileData[4096];
int FileAvailableFlag;
cnc_long FileSizeValue;

struct KeyEntry {
	cnc_long tick;
	int key;
};
KeyEntry KeyQueue[64];
int KeyHead;
int KeyTail;
int DownCtrl;
int DownQ;

MouseClass MouseObject;

} // namespace

cnc_long CNC_Tick;

GraphicBufferClass SeenBuff;
GraphicBufferClass SeenPage;
GraphicBufferClass HidPage;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicBufferClass SysMemPage;
GraphicBufferClass * LogicPage;
cnc_long CNC_Tick_Value(void) { return TickValue; }
void const * MFCD::Retrieve(char const *name) { return (void const *)name; }
HouseClass * PlayerPtr;
LogicClass Logic;
MapClass Map;
ThemeClass Theme;
SpecialClass Special;
MouseClass * WWMouse;
static KeyboardClass KeyboardObj;
NonCriticalRandomClass NonCriticalRandomNumber;
static cnc_ulong CNC_RandomValue = 0;
NonCriticalRandomClass::operator cnc_ulong(void) const { return CNC_RandomValue; }
extern "C" void CNC_Score_Random_Set(cnc_ulong v) { CNC_RandomValue = v; }
KeyboardClass * Keyboard = &KeyboardObj;
PaletteClass ScorePalette;
OptionsClass Options;
MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
int MPlayerCurGame;
unsigned BuildLevel;
unsigned Scenario;
int AreThingiesEnabled;
int FontXSpacing;
void const * ScoreFontPtr;
int GameToPlay;
unsigned char * Palette;
unsigned char * BlackPalette;
unsigned char * GamePalette;
unsigned char * InterpolationPalette;
int InterpolationPaletteChanged;
TimerClass TickCount;

// --- timers ----------------------------------------------------------------

cnc_long TimerClass::Set(cnc_long value, BOOL start)
{
	Accumulated = value;
	StartedTick = TickValue;
	StartedFlag = start ? 1 : 0;
	return (Time());
}

cnc_long TimerClass::Stop(void)
{
	cnc_long t = Time();
	Accumulated = t;
	StartedFlag = 0;
	return (t);
}

cnc_long TimerClass::Start(void)
{
	if (!StartedFlag) {
		StartedFlag = 1;
		StartedTick = TickValue;
	}
	return (Time());
}

cnc_long TimerClass::Time(void)
{
	if (StartedFlag) {
		return (Accumulated + (TickValue - StartedTick));
	}
	return (Accumulated);
}

cnc_long CountDownTimerClass::Set(cnc_long value, BOOL start)
{
	DelayTime = value;
	Accumulated = 0;
	StartedTick = TickValue;
	StartedFlag = start ? 1 : 0;
	return (Time());
}

cnc_long CountDownTimerClass::Stop(void)
{
	StartedFlag = 0;
	return (Time());
}

cnc_long CountDownTimerClass::Start(void)
{
	if (!StartedFlag) {
		StartedFlag = 1;
		StartedTick = TickValue;
	}
	return (Time());
}

cnc_long CountDownTimerClass::Time(void)
{
	cnc_long elapsed = StartedFlag ? (TickValue - StartedTick) : 0;
	cnc_long ticks = DelayTime - elapsed;
	return (ticks < 0 ? 0 : ticks);
}

// --- graphic pages ---------------------------------------------------------

GraphicBufferClass::GraphicBufferClass(void)
	: GraphicViewPortClass()
{
	Width = 0;
	Height = 0;
	CNC_PageId = 0;
	CNC_Buffer = 0;
}

GraphicBufferClass::GraphicBufferClass(int w, int h, void * buffer)
	: GraphicViewPortClass()
{
	(void)buffer;
	Width = w;
	Height = h;
	CNC_PageId = NextPageId++;
	CNC_Buffer = 0;
	Rec(CNC_OP_NewBuffer, CNC_PageId, w, h, 0, 0, 0);
}

void GraphicViewPortClass::Clear(unsigned char color)
{
	Rec(CNC_OP_ClearPage, CNC_PageId, (int)color, 0, 0, 0, 0);
}

cnc_ulong GraphicViewPortClass::Print(char const * string, int x, int y, int fcolor, int bcolor)
{
	Rec(CNC_OP_PrintText, CNC_PageId, (int)HashText(string), x, y, fcolor, bcolor);
	return (0);
}

cnc_ulong GraphicViewPortClass::Print(int num, int x, int y, int fcolor, int bcolor)
{
	Rec(CNC_OP_PrintInt, CNC_PageId, num, x, y, fcolor, bcolor);
	return (0);
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	Rec(CNC_OP_FillRect, CNC_PageId, sx, sy, dx, dy, (int)color);
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy, unsigned char color)
{
	Rec(CNC_OP_DrawLine, CNC_PageId, sx, sy, dx, dy, (int)color);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest)
{
	Rec(CNC_OP_Blit, CNC_PageId, dest.CNC_PageId, 0, 0, 0, 0);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h)
{
	Rec(CNC_OP_Blit, CNC_PageId, dest.CNC_PageId, sx, sy, dx, dy, w, h, 0);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, bool trans)
{
	Rec(CNC_OP_Blit, CNC_PageId, dest.CNC_PageId, sx, sy, dx, dy, w, h, trans ? 1 : 0);
}

BOOL GraphicViewPortClass::Scale(GraphicViewPortClass & dest, int src_x, int src_y, int dst_x, int dst_y, int src_w, int src_h, int dst_w, int dst_h, bool trans)
{
	Rec(CNC_OP_Scale, CNC_PageId, dest.CNC_PageId, src_x, src_y, dst_x, dst_y, src_w, src_h, dst_w, trans ? 1 : 0);
	return (TRUE);
}

unsigned char * GraphicViewPortClass::Get_Buffer(void)
{
	Rec(CNC_OP_GetBuffer, CNC_PageId, 0, 0, 0, 0, 0);
	if (CNC_Buffer == 0) {
		CNC_Buffer = new unsigned char[65536]();
	}
	return (CNC_Buffer);
}

bool GraphicViewPortClass::Lock(void)
{
	Rec(CNC_OP_Lock, CNC_PageId, 0, 0, 0, 0, 0);
	return (true);
}

void GraphicViewPortClass::Unlock(void)
{
	Rec(CNC_OP_Unlock, CNC_PageId, 0, 0, 0, 0, 0);
}

GraphicBufferClass * Set_Logic_Page(GraphicBufferClass * ptr)
{
	GraphicBufferClass * old = LogicPage;
	LogicPage = ptr;
	Rec(CNC_OP_SetLogicPage, PageIdOf(ptr), 0, 0, 0, 0, 0);
	return (old);
}

GraphicBufferClass * Set_Logic_Page(GraphicBufferClass & ptr)
{
	return (Set_Logic_Page(&ptr));
}

// --- file ------------------------------------------------------------------

FileClass::FileClass(void)
	: CNC_OpenMode(0), CNC_Pos(0)
{
	CNC_Name[0] = 0;
}

int FileClass::Open(int rights)
{
	CNC_OpenMode = rights;
	CNC_Pos = 0;
	Rec(CNC_OP_FileOpen, rights, (int)HashText(CNC_Name), 0, 0, 0, 0);
	return (1);
}

int FileClass::Is_Available(int forced)
{
	(void)forced;
	int result = FileAvailableFlag ? 1 : 0;
	Rec(CNC_OP_FileAvailable, result, 0, 0, 0, 0, 0);
	return (result);
}

cnc_long FileClass::Read(void * buffer, cnc_long size)
{
	Rec(CNC_OP_FileRead, (int)size, (int)CNC_Pos, 0, 0, 0, 0);
	if (buffer) {
		if (CNC_Pos + size <= FileSizeValue) {
			memcpy(buffer, FileData + CNC_Pos, (size_t)size);
		} else {
			memset(buffer, 0, (size_t)size);
		}
	}
	CNC_Pos += size;
	return (size);
}

cnc_long FileClass::Seek(cnc_long pos, int dir)
{
	if (dir == SEEK_SET) CNC_Pos = pos;
	else if (dir == SEEK_END) CNC_Pos = FileSizeValue;
	else CNC_Pos += pos;
	return (CNC_Pos);
}

cnc_long FileClass::Write(void const * buffer, cnc_long size)
{
	Rec(CNC_OP_FileWrite, (int)size, (int)CNC_Pos, 0, 0, 0, 0);
	if (buffer && CNC_Pos + size <= (cnc_long)sizeof(FileData)) {
		memcpy(FileData + CNC_Pos, buffer, (size_t)size);
	}
	CNC_Pos += size;
	if (CNC_Pos > FileSizeValue) FileSizeValue = CNC_Pos;
	FileAvailableFlag = 1;
	return (size);
}

void FileClass::Close(void)
{
	Rec(CNC_OP_FileClose, CNC_OpenMode, 0, 0, 0, 0, 0);
	CNC_OpenMode = 0;
}

CCFileClass::CCFileClass(char const * filename)
	: FileClass()
{
	if (filename) {
		strncpy(CNC_Name, filename, sizeof(CNC_Name) - 1);
		CNC_Name[sizeof(CNC_Name) - 1] = 0;
	}
}

CCFileClass::CCFileClass(void)
	: FileClass()
{
}

// --- houses / logic / infantry ---------------------------------------------

cnc_long HouseClass::Available_Money(void) const
{
	return (CNC_AvailableMoney);
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	int index = (int)house;
	Rec(CNC_OP_AsPointer, index, 0, 0, 0, 0, 0);
	if (index < 0 || index >= HOUSE_COUNT) index = 0;
	return (&Houses[index]);
}

int LogicClass::Count(void)
{
	return (LogicOwnerCount);
}

ObjectClass * LogicClass::operator[](int index)
{
	if (index < 0) index = 0;
	if (index > 63) index = 63;
	return (&LogicObjects[index]);
}

InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType type)
{
	if (type == INFANTRY_E4) return (InfantryE5);
	if (type == INFANTRY_C1) return (InfantryC1);
	if (type == INFANTRY_TANYA) return (InfantryTanya);
	return (InfantryE1);
}

void const * MixFileClass::Retrieve(char const * name)
{
	Rec(CNC_OP_Retrieve, (int)HashText(name), 0, 0, 0, 0, 0);
	for (int i = 0; i < ShapePoolCount; i++) {
		if (strcmp(ShapePool[i].buf, name ? name : "") == 0) {
			return (ShapePool[i].buf);
		}
	}
	if (ShapePoolCount >= 32) {
		return (ShapePool[0].buf);
	}
	ShapeSlot & slot = ShapePool[ShapePoolCount++];
	memset(slot.buf, 0, sizeof(slot.buf));
	if (name) {
		strncpy(slot.buf, name, sizeof(slot.buf) - 1);
	}
	return (slot.buf);
}

// --- theme / map / mouse / keyboard ----------------------------------------

void ThemeClass::Queue_Song(int index)
{
	Rec(CNC_OP_QueueSong, index, 0, 0, 0, 0, 0);
}

void MapClass::Override_Mouse_Shape(int mouse)
{
	Rec(CNC_OP_OverrideMouse, mouse, 0, 0, 0, 0, 0);
}

void MouseClass::Erase_Mouse(GraphicViewPortClass * page, int hide)
{
	Rec(CNC_OP_EraseMouse, PageIdOf(page), hide, 0, 0, 0, 0);
}

void MouseClass::Draw_Mouse(GraphicViewPortClass * page)
{
	Rec(CNC_OP_DrawMouse, PageIdOf(page), 0, 0, 0, 0, 0);
}

namespace {

bool KeyAvailable(void)
{
	return (KeyHead < KeyTail && TickValue >= KeyQueue[KeyHead].tick);
}

}

void KeyboardClass::Clear(void)
{
	Record.KeyboardClears++;
	// Flush only keys already pressed; future-scheduled keys have not
	// been pressed yet and survive, as on the real keyboard.
	while (KeyHead < KeyTail && KeyQueue[KeyHead].tick <= TickValue) {
		KeyHead++;
	}
}

bool KeyboardClass::Check(void)
{
	Record.CheckKeyCalls++;
	if (KeyAvailable()) {
		return (true);
	}
	// Safety valve: a misconfigured scenario must terminate (and the
	// harness then sees InputExhausted set by Get_Key).
	return (TickValue > 200000);
}

int KeyboardClass::Get(void)
{
	return (Get_Key());
}

int KeyboardClass::To_ASCII(int key)
{
	return (key);
}

bool KeyboardClass::Down(int key)
{
	if (key == KN_LCTRL) return (DownCtrl != 0);
	if (key == KN_Q) return (DownQ != 0);
	return (false);
}

// --- free functions ----------------------------------------------------------

void Call_Back(void)
{
	TickValue++;
	CNC_Tick = TickValue;
	Record.CallBacks++;
	Rec(CNC_OP_Callback, (int)TickValue, 0, 0, 0, 0, 0);
}

void Hide_Mouse(void)
{
	Rec(CNC_OP_HideMouse, 0, 0, 0, 0, 0, 0);
}

void Show_Mouse(void)
{
	Rec(CNC_OP_ShowMouse, 0, 0, 0, 0, 0, 0);
}

void Play_Sample(void const * sample, int volume, int pan)
{
	Rec(CNC_OP_PlaySample, (int)HashBytes(sample, 32, true), volume, pan, 0, 0, 0);
}

int Sound_Effect(int sample, int volume, int variation, int pan)
{
	Rec(CNC_OP_SoundEffect, sample, volume, pan, variation, 0, 0);
	return (1);
}

void Shake_The_Screen(int magnitude)
{
	Rec(CNC_OP_ShakeScreen, magnitude, 0, 0, 0, 0, 0);
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, int window, int flags, void const * fadingdata, void const * ghostdata)
{
	int remaphash = fadingdata ? (int)HashBytes(fadingdata, 16, false) : 0;
	int ghosthash = ghostdata ? (int)HashBytes(ghostdata, 16, false) : 0;
	Rec(CNC_OP_DrawShape, (int)HashBytes(shapefile, 32, true), shapenum, x, y, flags, remaphash, window, ghosthash, 0);
}

int Extract_Shape_Count(void const * shapefile)
{
	Rec(CNC_OP_ShapeCount, (int)HashBytes(shapefile, 32, true), ShapeCountResult, 0, 0, 0, 0);
	return (ShapeCountResult);
}

void * Open_Animation(char const * file_name, char * user_buffer, cnc_long user_buffer_size, int user_flags, unsigned char * palette)
{
	(void)user_buffer;
	(void)user_buffer_size;
	(void)palette;
	Rec(CNC_OP_OpenAnim, (int)HashText(file_name), user_flags, 0, 0, 0, 0);
	return ((void *)0xA11CE);
}

BOOL Animate_Frame(void * handle, GraphicViewPortClass & view, int frame)
{
	(void)handle;
	Rec(CNC_OP_AnimateFrame, view.CNC_PageId, frame, 0, 0, 0, 0);
	return (TRUE);
}

int Get_Animation_Frame_Count(void * handle)
{
	(void)handle;
	Rec(CNC_OP_AnimFrameCount, AnimFrameCountResult, 0, 0, 0, 0, 0);
	return (AnimFrameCountResult);
}

void Close_Animation(void * handle)
{
	(void)handle;
	Rec(CNC_OP_CloseAnim, 0, 0, 0, 0, 0, 0);
}

void Bit_It_In_Scale(int x, int y, int w, int h, GraphicBufferClass * src, GraphicBufferClass * dest, GraphicViewPortClass * seen, int delay)
{
	Rec(CNC_OP_BitIt, x, y, w, h, PageIdOf(src), PageIdOf(dest), PageIdOf(seen), delay, 0);
}

void Interpolate_2X_Scale(GraphicBufferClass * source, GraphicViewPortClass * dest, char const * palette_file_name)
{
	Rec(CNC_OP_Interpolate, PageIdOf(source), PageIdOf(dest), palette_file_name ? (int)HashText(palette_file_name) : 0, 0, 0, 0);
}

void Blit_Hid_Page_To_Seen_Buff(void)
{
	Rec(CNC_OP_BlitHidToSeen, 0, 0, 0, 0, 0, 0);
}

void Set_Palette(unsigned char * palette)
{
	Rec(CNC_OP_SetPalette, PaletteIdOf(palette), palette ? (int)HashBytes(palette, 16, false) : 0, 0, 0, 0, 0);
}

void * Set_Font(void const * font)
{
	Rec(CNC_OP_SetFont, FontIdOf(font), 0, 0, 0, 0, 0);
	return ((void *)0x0BADF00D);
}

void Set_Font_Palette(void const * palette)
{
	Rec(CNC_OP_SetFontPalette, palette ? (int)HashBytes(palette, 16, false) : 0, 0, 0, 0, 0, 0);
}

void Increase_Palette_Luminance(unsigned char * palette, int start, int end, int color, int steps)
{
	Rec(CNC_OP_IncreaseLum, PaletteIdOf(palette), start, end, color, steps, 0);
}

void Fade_Palette_To(unsigned char * palette, int speed, void (*callback)(void))
{
	Rec(CNC_OP_FadePalette, PaletteIdOf(palette), speed, callback ? 1 : 0, 0, 0, 0);
}

void Read_Interpolation_Palette(char const * file_name)
{
	Rec(CNC_OP_ReadInterpPal, (int)HashText(file_name), 0, 0, 0, 0, 0);
}

char const * Text_String(int text)
{
	Record.TextStringCalls++;
	for (int i = 0; i < TextPoolCount; i++) {
		if (TextPool[i].id == text) {
			return (TextPool[i].buf);
		}
	}
	if (TextPoolCount >= 32) {
		return (TextPool[0].buf);
	}
	TextSlot & slot = TextPool[TextPoolCount++];
	slot.id = text;
	memset(slot.buf, 0, sizeof(slot.buf));
	strncpy(slot.buf, TextForId(text), sizeof(slot.buf) - 1);
	return (slot.buf);
}

int String_Pixel_Width(char const * text)
{
	Record.StringWidthCalls++;
	if (text == 0) {
		return (0);
	}
	return (6 * (int)strlen(text));
}

int Random(void)
{
	RandomState = RandomState * 1103515245u + 12345u;
	int result = (int)((RandomState >> 16) & 0x7FFFu);
	Rec(CNC_OP_Random, result, 0, 0, 0, 0, 0);
	return (result);
}

bool Check_Key(void)
{
	Record.CheckKeyCalls++;
	if (KeyAvailable()) {
		return (true);
	}
	return (TickValue > 200000);
}

int Get_Key(void)
{
	Record.GetKeyCalls++;
	if (Record.FirstGetKeyTick == 0) {
		Record.FirstGetKeyTick = (int)TickValue;
	}
	if (KeyAvailable()) {
		int key = KeyQueue[KeyHead].key;
		KeyHead++;
		return (key);
	}
	Record.InputExhausted = 1;
	return (KA_RETURN);
}

void Disable_Uncompressed_Shapes(void)
{
	Rec(CNC_OP_DisableUncompressed, 0, 0, 0, 0, 0, 0);
}

void Enable_Uncompressed_Shapes(void)
{
	Rec(CNC_OP_EnableUncompressed, 0, 0, 0, 0, 0, 0);
}

// --- reset / configuration (the harness presets both sides identically) -----

namespace {

void ResetPages(void)
{
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	SeenBuff.CNC_PageId = 1;
	SeenBuff.CNC_Buffer = 0;
	HidPage.Width = 320;
	HidPage.Height = 200;
	HidPage.CNC_PageId = 2;
	HidPage.CNC_Buffer = 0;
	VisiblePage.Width = 320;
	VisiblePage.Height = 200;
	VisiblePage.CNC_PageId = 4;
	VisiblePage.CNC_Buffer = 0;
	HiddenPage.Width = 320;
	HiddenPage.Height = 200;
	HiddenPage.CNC_PageId = 5;
	HiddenPage.CNC_Buffer = 0;
	SysMemPage.Width = 320;
	SysMemPage.Height = 200;
	SysMemPage.CNC_PageId = 3;
	SeenPage.Width = 320;
	SeenPage.Height = 200;
	SeenPage.CNC_PageId = 7;
	SeenPage.CNC_Buffer = 0;
	SysMemPage.CNC_Buffer = 0;
	LogicPage = &SeenBuff;
}

}

extern "C" void CNC_Score_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	Record.Hash = 2166136261u;
	Record.FirstGetKeyTick = 0;
	TickValue = 0;
	CNC_Tick = 0;
	RandomState = 12345u;
	NextPageId = 6;
	ShapeCountResult = 12;
	AnimFrameCountResult = 3;
	TextPoolCount = 0;
	ShapePoolCount = 0;
	memset(TextPool, 0, sizeof(TextPool));
	memset(ShapePool, 0, sizeof(ShapePool));
	memset(FileData, 0, sizeof(FileData));
	FileAvailableFlag = 0;
	FileSizeValue = 0;
	KeyHead = 0;
	KeyTail = 0;
	memset(KeyQueue, 0, sizeof(KeyQueue));
	DownCtrl = 0;
	DownQ = 0;
	ResetPages();
	memset(Map.UnitShadow, 0, sizeof(Map.UnitShadow));
	WWMouse = &MouseObject;
	Palette = PaletteData;
	BlackPalette = BlackData;
	GamePalette = GameData;
	InterpolationPalette = PaletteData;
	InterpolationPaletteChanged = 0;
	for (int i = 0; i < 768; i++) {
		PaletteData[i] = (unsigned char)(i & 0xFF);
		BlackData[i] = 0;
		GameData[i] = (unsigned char)((i * 7) & 0xFF);
	}
	ScoreFontPtr = (void const *)0xF00D;
	FontXSpacing = 0;
	GameToPlay = GAME_NORMAL;
	Options.Volume = 0xFF;
	BuildLevel = 0;
	Scenario = 0;
	AreThingiesEnabled = 0;
	Special.IsJurassic = 0;
	MPlayerCurGame = 0;
	memset(MPlayerScore, 0, sizeof(MPlayerScore));
	LogicOwnerCount = 0;
	memset(LogicOwnerValues, 0, sizeof(LogicOwnerValues));
	memset(LogicObjects, 0, sizeof(LogicObjects));
	for (int i = 0; i < 20; i++) {
		HouseTypes[i].House = (HousesType)i;
		memset(&Houses[i], 0, sizeof(HouseClass));
		Houses[i].Class = &HouseTypes[i];
	}
	PlayerPtr = &Houses[0];
	InitInfantry(InfantryE1);
	InitInfantry(InfantryE5);
	InitInfantry(InfantryC1);
	InitInfantry(InfantryTanya);
	TickCount.Accumulated = 0;
	TickCount.StartedTick = 0;
	TickCount.StartedFlag = 1;
}

extern "C" void CNC_Score_Set_Player_House(int house)
{
	if (house < 0 || house >= HOUSE_COUNT) house = 0;
	PlayerPtr = &Houses[house];
}

extern "C" void CNC_Score_Set_House_Stats(int index, int units_lost, int buildings_lost, int harvested, int initial_credits, int money)
{
	if (index < 0 || index > 2) return;
	Houses[index].UnitsLost = (unsigned)units_lost;
	Houses[index].BuildingsLost = (unsigned)buildings_lost;
	Houses[index].HarvestedCredits = (unsigned)harvested;
	Houses[index].InitialCredits = initial_credits;
	Houses[index].CNC_AvailableMoney = money;
}

extern "C" void CNC_Score_Set_Logic(int count, int const * owners)
{
	if (count < 0) count = 0;
	if (count > 64) count = 64;
	LogicOwnerCount = count;
	for (int i = 0; i < count; i++) {
		LogicOwnerValues[i] = owners ? owners[i] : 0;
		LogicObjects[i].CNC_Owner = LogicOwnerValues[i];
	}
}

extern "C" void CNC_Score_Push_Key_At(cnc_long tick, int key)
{
	if (KeyTail >= 64) return;
	KeyQueue[KeyTail].tick = tick;
	KeyQueue[KeyTail].key = key;
	KeyTail++;
}

extern "C" void CNC_Score_Set_Down(int ctrl, int q)
{
	DownCtrl = ctrl;
	DownQ = q;
}

extern "C" void CNC_Score_Set_Shape_Count(int count)
{
	ShapeCountResult = count;
}

extern "C" void CNC_Score_Set_Anim_Frame_Count(int count)
{
	AnimFrameCountResult = count;
}

extern "C" void CNC_Score_Set_Hall_Available(int available)
{
	FileAvailableFlag = available ? 1 : 0;
}

extern "C" void CNC_Score_Set_Hall_Entry(int index, int score, int level, char const * name)
{
	if (index < 0 || index > 6) return;
	// `struct Fame { char name[12]; int score; int level; }` -- 20 bytes.
	unsigned char * entry = FileData + index * 20;
	memset(entry, 0, 20);
	if (name) {
		strncpy((char *)entry, name, 11);
	}
	memcpy(entry + 12, &score, sizeof(int));
	memcpy(entry + 16, &level, sizeof(int));
	if (FileSizeValue < (index + 1) * 20) FileSizeValue = (index + 1) * 20;
}

extern "C" void CNC_Score_Set_MPlayer(int index, char const * name, int wins, int color, int k0, int k1, int k2, int k3)
{
	if (index < 0 || index >= MAX_MULTI_NAMES) return;
	memset(&MPlayerScore[index], 0, sizeof(MPlayerScoreType));
	if (name) {
		strncpy(MPlayerScore[index].Name, name, MPLAYER_NAME_MAX - 1);
	}
	MPlayerScore[index].Wins = wins;
	MPlayerScore[index].Color = color;
	MPlayerScore[index].Kills[0] = k0;
	MPlayerScore[index].Kills[1] = k1;
	MPlayerScore[index].Kills[2] = k2;
	MPlayerScore[index].Kills[3] = k3;
}

extern "C" void CNC_Score_Set_MPlayer_Cur_Game(int cur)
{
	MPlayerCurGame = cur;
}

extern "C" void CNC_Score_Set_Build_Level(unsigned level)
{
	BuildLevel = level;
}

extern "C" void CNC_Score_Set_Scenario(unsigned scenario)
{
	Scenario = scenario;
}

extern "C" void CNC_Score_Set_Game_To_Play(int game)
{
	GameToPlay = game;
}

extern "C" void CNC_Score_Set_Volume(int volume)
{
	Options.Volume = volume;
}

extern "C" void CNC_Score_Set_Thingies(int enabled)
{
	AreThingiesEnabled = enabled;
}

extern "C" void CNC_Score_Set_Jurassic(int jurassic)
{
	Special.IsJurassic = (unsigned)(jurassic ? 1 : 0);
}

extern "C" const CNC_Score_Record * CNC_Score_Record_Get(void)
{
	Record.Ticks = TickValue;
	return (&Record);
}

extern "C" void CNC_Score_Snapshot_Hall(void)
{
	for (int i = 0; i < 7; i++) {
		unsigned char const * entry = FileData + i * 20;
		memcpy(&Record.HallScore[i], entry + 12, sizeof(int));
		memcpy(&Record.HallLevel[i], entry + 16, sizeof(int));
		Record.HallNameHash[i] = HashBytes(entry, 12, true);
	}
	Record.Ticks = TickValue;
}

unsigned char DisplayClass::UnitShadow[256];

ColorRemapClass ColorRemaps[PCOLOR_COUNT];
