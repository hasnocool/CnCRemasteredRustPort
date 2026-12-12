#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The scripted environment for `mapsel_td.cpp`: real pixel buffers, a
// recorder event log, and the scripted keyboard/mouse/timer/RNG devices
// both sides share. See `mapsel_tdstub.h` for the closure rationale.

#include "mapsel_tdstub.h"

static CNC_MapselTD_Record CNC_Record;
static int CNC_NextBufferId = 0;

static int CNC_Hash(char const * text)
{
	unsigned int hash = 5381;
	if (!text) return 0;
	while (*text) {
		hash = hash * 33 + (unsigned char)*text;
		text++;
	}
	return (int)(hash & 0x7fffffff);
}

static int CNC_PalHash(unsigned char const * pal, int bytes)
{
	unsigned int hash = 0;
	int i;
	if (!pal) return 0;
	// The unit's local/new palettes are uninitialised in the shipped
	// code, so their contents cannot be compared across sides; the
	// three global palettes are zeroed on both sides and keep a
	// content hash. Everything else hashes by identity class.
	if (pal == BlackPalette) return 1001;
	if (pal == Palette) return 1002;
	if (pal == CurrentPalette) return 1003;
	(void)bytes;
	(void)i;
	return 1009;
}

static void CNC_Rec(int code, int a, int b, int c, int d, int e)
{
	if (CNC_Record.EventsCount < 8192) {
		CNC_MapselTD_Event * ev = &CNC_Record.Events[CNC_Record.EventsCount];
		ev->Code = code;
		ev->A = a;
		ev->B = b;
		ev->C = c;
		ev->D = d;
		ev->E = e;
		CNC_Record.EventsCount++;
	} else {
		CNC_Record.Overflow++;
	}
}

static void CNC_Ensure(GraphicViewPortClass * page)
{
	if (!page->Pixels) {
		if (page->Width <= 0) page->Width = 640;
		if (page->Height <= 0) page->Height = 400;
		page->Pixels = new unsigned char[page->Width * page->Height];
		memset(page->Pixels, 0, page->Width * page->Height);
	}
}

GraphicViewPortClass::GraphicViewPortClass(void)
	: Width(640), Height(400), Pixels(0), CNC_ID(CNC_NextBufferId++)
{
	CNC_Ensure(this);
}

GraphicViewPortClass::GraphicViewPortClass(int w, int h)
	: Width(w), Height(h), Pixels(0), CNC_ID(CNC_NextBufferId++)
{
	CNC_Ensure(this);
}

GraphicBufferClass::GraphicBufferClass(void)
{
}

GraphicBufferClass::GraphicBufferClass(int w, int h)
	: GraphicViewPortClass(w, h)
{
}

GraphicBufferClass::GraphicBufferClass(int w, int h, void * buffer)
	: GraphicViewPortClass(w, h)
{
	(void)buffer;
}

GraphicBufferClass::GraphicBufferClass(int w, int h, GBC_Enum flags)
	: GraphicViewPortClass(w, h)
{
	(void)flags;
}

GraphicBufferClass::~GraphicBufferClass(void)
{
	CNC_Rec(EV_DeleteBuffer, CNC_ID, Width, Height, 0, 0);
	delete[] Pixels;
	Pixels = 0;
}

int GraphicViewPortClass::Get_Width(void)
{
	return Width;
}

int GraphicViewPortClass::Get_Height(void)
{
	return Height;
}

int GraphicViewPortClass::Get_Pixel(int x, int y)
{
	CNC_Ensure(this);
	if (x < 0 || y < 0 || x >= Width || y >= Height) return 0;
	return Pixels[y * Width + x];
}

void GraphicViewPortClass::Put_Pixel(int x, int y, int color)
{
	CNC_Ensure(this);
	CNC_Rec(EV_PutPixel, CNC_ID, x, y, color, 0);
	if (x < 0 || y < 0 || x >= Width || y >= Height) return;
	Pixels[y * Width + x] = (unsigned char)color;
}

void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	int x, y;
	CNC_Ensure(this);
	CNC_Rec(EV_FillRect, CNC_ID, x1, y1, x2, y2);
	CNC_Rec(EV_PutPixel, color, 0, 0, 0, 0);
	if (x2 < x1) { int t = x1; x1 = x2; x2 = t; }
	if (y2 < y1) { int t = y1; y1 = y2; y2 = t; }
	if (x1 < 0) x1 = 0;
	if (y1 < 0) y1 = 0;
	if (x2 >= Width) x2 = Width - 1;
	if (y2 >= Height) y2 = Height - 1;
	for (y = y1; y <= y2; y++) {
		for (x = x1; x <= x2; x++) {
			Pixels[y * Width + x] = (unsigned char)color;
		}
	}
}

void GraphicViewPortClass::Clear(void)
{
	CNC_Ensure(this);
	CNC_Rec(EV_Clear, CNC_ID, Width, Height, 0, 0);
	memset(Pixels, 0, Width * Height);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h)
{
	int x, y;
	CNC_Ensure(this);
	CNC_Ensure(&dest);
	CNC_Rec(EV_Blit, CNC_ID, dest.CNC_ID, sx, sy, dx);
	CNC_Rec(EV_BlitWhole, dy, w, h, 0, 0);
	for (y = 0; y < h; y++) {
		int yy = sy + y;
		int dy2 = dy + y;
		if (yy < 0 || dy2 < 0 || yy >= Height || dy2 >= dest.Height) continue;
		for (x = 0; x < w; x++) {
			int xx = sx + x;
			int dx2 = dx + x;
			if (xx < 0 || dx2 < 0 || xx >= Width || dx2 >= dest.Width) continue;
			dest.Pixels[dy2 * dest.Width + dx2] = Pixels[yy * Width + xx];
		}
	}
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest)
{
	int w = Width < dest.Width ? Width : dest.Width;
	int h = Height < dest.Height ? Height : dest.Height;
	Blit(dest, 0, 0, 0, 0, w, h);
}

int GraphicViewPortClass::Lock(void)
{
	CNC_Ensure(this);
	return 1;
}

void GraphicViewPortClass::Unlock(void)
{
}

unsigned char Buffer_Get_Pixel(GraphicBufferClass * page, int x, int y)
{
	if (!page) return 0;
	return (unsigned char)page->Get_Pixel(x, y);
}

void Buffer_Put_Pixel(GraphicBufferClass * page, int x, int y, unsigned char color)
{
	// The inner loop of `Bit_It_In_Scale`: writes directly, without a
	// record event per pixel (the harness compares the pixels).
	if (!page) return;
	CNC_Ensure(page);
	if (x < 0 || y < 0 || x >= page->Width || y >= page->Height) return;
	page->Pixels[y * page->Width + x] = color;
}

CCFileClass::CCFileClass(char const * name)
{
	Name[0] = 0;
	if (name) strncpy(Name, name, 63);
	Name[63] = 0;
}

void CCFileClass::Read(void * buffer, int size)
{
	CNC_Rec(EV_FileRead, CNC_Hash(Name), size, 0, 0, 0);
	if (buffer && size > 0) memset(buffer, 0, size);
}

static char CNC_MixNames[32][64];
static int CNC_MixCount = 0;

void const * MixFileClass::Retrieve(char const * name)
{
	int i;
	for (i = 0; i < CNC_MixCount; i++) {
		if (strcmp(CNC_MixNames[i], name) == 0) {
			CNC_Rec(EV_Retrieve, i, CNC_Hash(name), 0, 0, 0);
			return (void const *)(uintptr_t)(i + 1);
		}
	}
	i = CNC_MixCount;
	if (i < 32) {
		strncpy(CNC_MixNames[i], name, 63);
		CNC_MixNames[i][63] = 0;
		CNC_MixCount++;
	}
	CNC_Rec(EV_Retrieve, i, CNC_Hash(name), 0, 0, 0);
	return (void const *)(uintptr_t)(i + 1);
}

static int CNC_Keys[256];
static int CNC_KeyHead = 0;
static int CNC_KeyCount = 0;
static int CNC_PendingKey = 0;
static int CNC_ArmAfterClears = -1;
static int CNC_ArmedKey = 0;
static int CNC_ClearsSeen = 0;

void KeyboardClass::Clear(void)
{
	CNC_Rec(EV_KeyboardClear, CNC_KeyCount, CNC_PendingKey, 0, 0, 0);
	CNC_Record.KeyboardClears++;
	CNC_KeyHead = 0;
	CNC_KeyCount = 0;
	CNC_ClearsSeen++;
	if (CNC_ArmAfterClears >= 0 && CNC_ClearsSeen >= CNC_ArmAfterClears) {
		CNC_PendingKey = CNC_ArmedKey;
		CNC_ArmAfterClears = -1;
	}
}

int KeyboardClass::Check(void)
{
	CNC_Record.KeyboardChecks++;
	return (CNC_PendingKey != 0 || CNC_KeyCount > 0) ? 1 : 0;
}

int KeyboardClass::Get(void)
{
	int key;
	CNC_Record.KeyboardGets++;
	if (CNC_PendingKey != 0) {
		key = CNC_PendingKey;
		CNC_PendingKey = 0;
		return key;
	}
	if (CNC_KeyCount <= 0) return 0;
	key = CNC_Keys[CNC_KeyHead];
	CNC_KeyHead = (CNC_KeyHead + 1) & 255;
	CNC_KeyCount--;
	return key;
}

static MouseClass CNC_MouseObject;
MouseClass * WWMouse = &CNC_MouseObject;

void MouseClass::Erase_Mouse(GraphicBufferClass * page, int forced)
{
	CNC_Rec(EV_EraseMouse, page ? page->CNC_ID : -1, forced, 0, 0, 0);
}

ThemeClass Theme;

void ThemeClass::Queue_Song(int theme)
{
	CNC_Rec(EV_QueueSong, theme, 0, 0, 0, 0);
}

OptionsClass Options;

int OptionsClass::Normalize_Sound(int volume)
{
	CNC_Rec(EV_NormalizeSound, volume, volume, 0, 0, 0);
	return volume;
}

BlitListClass BlitList;

void BlitListClass::Clear(void)
{
	CNC_Rec(EV_BlitListClear, 0, 0, 0, 0, 0);
}

static int CNC_Countdown = 0;

CDTimerClass CountDownTimer;

int CDTimerClass::Time(void)
{
	return CNC_Countdown;
}

void CDTimerClass::Set(int value)
{
	CNC_Countdown = value;
}

HouseTypeClass CNC_PlayerType;

HouseTypeClass::HouseTypeClass(void) : House(HOUSE_GOOD)
{
}

static HouseClass CNC_Player;

HouseClass::HouseClass(void) : Class(&CNC_PlayerType)
{
}

HouseClass * PlayerPtr = &CNC_Player;

ScorePrintClass::ScorePrintClass(int text, int x, int y, char const * pal)
	: Kind(0), TextId(text), X(x), Y(y), Pal(pal)
{
	Text[0] = 0;
}

ScorePrintClass::ScorePrintClass(char const * text, int x, int y, char const * pal)
	: Kind(1), TextId(0), X(x), Y(y), Pal(pal)
{
	Text[0] = 0;
	if (text) strncpy(Text, text, 63);
	Text[63] = 0;
}

MultiStagePrintClass::MultiStagePrintClass(char const * text, int x, int y, char const * pal)
	: X(x), Y(y), Pal(pal)
{
	Text[0] = 0;
	if (text) strncpy(Text, text, 63);
	Text[63] = 0;
}

void * ScoreObjs[MAXSCOREOBJS];

void * Alloc_Object(ScorePrintClass * object)
{
	int slot;
	CNC_Rec(EV_AllocScore, object->Kind, object->TextId, object->X, object->Y,
		object->Kind == 1 ? CNC_Hash(object->Text) : CNC_PalHash((unsigned char const *)object->Pal, 16));
	for (slot = 0; slot < MAXSCOREOBJS; slot++) {
		if (!ScoreObjs[slot]) {
			ScoreObjs[slot] = object;
			break;
		}
	}
	return object;
}

void * Alloc_Object(MultiStagePrintClass * object)
{
	CNC_Rec(EV_AllocMulti, CNC_Hash(object->Text), object->X, object->Y,
		CNC_PalHash((unsigned char const *)object->Pal, 16), 0);
	return object;
}

GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass SysMemPage;
GraphicBufferClass HiddenPage;
GraphicBufferClass * PseudoSeenBuff = 0;
GraphicBufferClass * TextPrintBuffer = 0;

static unsigned char CNC_BlackPal[768];
static unsigned char CNC_GamePal[768];
static unsigned char CNC_CurPal[768];

unsigned char * BlackPalette = CNC_BlackPal;
unsigned char * Palette = CNC_GamePal;
unsigned char * CurrentPalette = CNC_CurPal;
unsigned char * InterpolationPalette = 0;
int InterpolationPaletteChanged = 0;

int Scenario = 0;
ScenarioDirType ScenDir = SCEN_DIR_EAST;
ScenarioVarType ScenVar = SCEN_VAR_NONE;
int ControlQ = 0;
void * ScoreFontPtr = (void *)(uintptr_t)1;

void * Set_Font(void * font)
{
	int code = 0;
	if (font == ScoreFontPtr) code = 1;
	else if (font == (void *)(uintptr_t)2) code = 2;
	CNC_Rec(EV_SetFont, code, 0, 0, 0, 0);
	return (void *)(uintptr_t)(code == 1 ? 2 : 1);
}

void Set_Font_Palette(char const * pal)
{
	CNC_Rec(EV_SetFontPalette, CNC_PalHash((unsigned char const *)pal, 16), 0, 0, 0, 0);
}

void Set_Palette(unsigned char * pal)
{
	int which = 0;
	if (pal == BlackPalette) which = 1;
	else if (pal == Palette) which = 2;
	else if (pal == CurrentPalette) which = 3;
	CNC_Rec(EV_SetPalette, CNC_PalHash(pal, 768), which, 0, 0, 0);
}

void Increase_Palette_Luminance(unsigned char * pal, int r, int g, int b, int lum)
{
	CNC_Rec(EV_IncreaseLum, CNC_PalHash(pal, 768), r, g, b, lum);
}

void Read_Interpolation_Palette(char const * name)
{
	CNC_Rec(EV_ReadInterpPal, CNC_Hash(name), 0, 0, 0, 0);
}

void Write_Interpolation_Palette(char const * name)
{
	CNC_Rec(EV_WriteInterpPal, CNC_Hash(name), 0, 0, 0, 0);
}

void Interpolate_2X_Scale(GraphicBufferClass * src, GraphicViewPortClass * dest, char const * palname)
{
	CNC_Rec(EV_Interp2X, src ? src->CNC_ID : -1, dest ? dest->CNC_ID : -1, CNC_Hash(palname), 0, 0);
}

void Fade_Palette_To(unsigned char * pal, int time, void (*callback)(void))
{
	CNC_Rec(EV_FadePalette, CNC_PalHash(pal, 768), time, callback ? 1 : 0, 0, 0);
}

char const * Text_String(int id)
{
	static char buffer[32];
	sprintf(buffer, "T%d", id);
	return buffer;
}

int String_Pixel_Width(char const * text)
{
	return (int)strlen(text) * 6;
}

void Call_Back(void)
{
	CNC_Record.CallbackCalls++;
	if (CNC_Countdown > 0) CNC_Countdown--;
}

void Call_Back_Delay(int time)
{
	int slot;
	CNC_Record.DelayCalls++;
	CNC_Record.DelayTotal += time;
	for (slot = 0; slot < MAXSCOREOBJS; slot++) {
		if (ScoreObjs[slot]) {
			ScoreObjs[slot] = 0;
			break;
		}
	}
}

static unsigned CNC_RngState = 12345;

int IRandom(int lo, int hi)
{
	unsigned range;
	CNC_RngState = CNC_RngState * 1103515245u + 12345u;
	if (hi <= lo) return lo;
	range = (unsigned)(hi - lo + 1);
	return lo + (int)(((CNC_RngState >> 16) & 0x7fff) % range);
}

void Wait_Vert_Blank(void)
{
	CNC_Rec(EV_WaitVertBlank, 0, 0, 0, 0, 0);
}

void Hide_Mouse(void)
{
	CNC_Rec(EV_HideMouse, 0, 0, 0, 0, 0);
}

static int CNC_MouseX = 0;
static int CNC_MouseY = 0;
static int CNC_MouseState = 0;

void Show_Mouse(void)
{
	CNC_Rec(EV_ShowMouse, CNC_MouseState, 0, 0, 0, 0);
	if (CNC_MouseState > 0) CNC_MouseState--;
}

int Get_Mouse_X(void)
{
	return CNC_MouseX;
}

int Get_Mouse_Y(void)
{
	return CNC_MouseY;
}

int Get_Mouse_State(void)
{
	CNC_Record.MouseStateCalls++;
	return CNC_MouseState;
}

void Play_Sample(void const * sample, int volume, int priority)
{
	int id = sample ? (int)(uintptr_t)sample - 1 : -1;
	CNC_Rec(EV_PlaySample, id, volume, priority, 0, 0);
}

struct CNC_AnimRec {
	char Name[64];
	int Frames;
};

static CNC_AnimRec CNC_Anims[16];
static int CNC_AnimCount = 0;

static int CNC_AnimFramesFor(char const * name)
{
	if (strstr(name, "GREYERTH") || strstr(name, "E-BWTOCL")) return 3;
	if (strstr(name, "HEARTH")) return 80;
	return 40;
}

void * Open_Animation(char const * name, char * buffer, cnc_long size, WSAOpenType flags, unsigned char * pal)
{
	int index;
	(void)buffer;
	(void)size;
	index = CNC_AnimCount;
	if (index < 16) {
		strncpy(CNC_Anims[index].Name, name, 63);
		CNC_Anims[index].Name[63] = 0;
		CNC_Anims[index].Frames = CNC_AnimFramesFor(name);
		CNC_AnimCount++;
	}
	CNC_Rec(EV_OpenAnim, index, CNC_Hash(name), (int)flags, CNC_PalHash(pal, 768), 0);
	return (void *)(uintptr_t)(index + 1);
}

int Get_Animation_Frame_Count(void * handle)
{
	int index = handle ? (int)(uintptr_t)handle - 1 : -1;
	if (index < 0 || index >= CNC_AnimCount) return 0;
	return CNC_Anims[index].Frames;
}

void Animate_Frame(void * handle, GraphicBufferClass & page, int frame)
{
	int index = handle ? (int)(uintptr_t)handle - 1 : -1;
	CNC_Rec(EV_AnimateFrame, index, page.CNC_ID, frame, 0, 0);
}

void Close_Animation(void * handle)
{
	int index = handle ? (int)(uintptr_t)handle - 1 : -1;
	CNC_Rec(EV_CloseAnim, index, 0, 0, 0, 0);
}

static int CNC_ClickPixX = 10;
static int CNC_ClickPixY = 10;
static int CNC_ClickPixColor = 0x80;

void Load_Uncompress(CCFileClass file, GraphicBufferClass & src, GraphicBufferClass & dest)
{
	CNC_Rec(EV_LoadUncompress, CNC_Hash(file.Name), src.CNC_ID, dest.CNC_ID, 0, 0);
	CNC_Ensure(&dest);
	if (CNC_ClickPixX >= 0 && CNC_ClickPixY >= 0 && CNC_ClickPixX < dest.Width && CNC_ClickPixY < dest.Height) {
		dest.Pixels[CNC_ClickPixY * dest.Width + CNC_ClickPixX] = (unsigned char)CNC_ClickPixColor;
	}
}

void CC_Draw_Shape(void const * shape, int index, int x, int y, int window, int flags, int param1, int param2)
{
	int id = shape ? (int)(uintptr_t)shape - 1 : -1;
	(void)param1;
	(void)param2;
	CNC_Rec(EV_CCDrawShape, id, index, x, y, window + (flags << 8));
}

GraphicViewPortClass * Set_Logic_Page(GraphicBufferClass & page)
{
	CNC_Rec(EV_SetLogicPage, page.CNC_ID, 0, 0, 0, 0);
	return &page;
}

int Is_Speaking(void)
{
	CNC_Rec(EV_IsSpeaking, 0, 0, 0, 0, 0);
	return 0;
}

void Stop_Speaking(void)
{
	CNC_Rec(EV_StopSpeaking, 0, 0, 0, 0, 0);
}

extern "C" {

const CNC_MapselTD_Record *CNC_MapselTD_Record_Get(void)
{
	return &CNC_Record;
}

void CNC_MapselTD_Record_Reset(void)
{
	int i;
	memset(&CNC_Record, 0, sizeof(CNC_Record));
	for (i = 0; i < MAXSCOREOBJS; i++) ScoreObjs[i] = 0;
	CNC_KeyHead = 0;
	CNC_KeyCount = 0;
	CNC_PendingKey = 0;
	CNC_ArmAfterClears = -1;
	CNC_ArmedKey = 0;
	CNC_ClearsSeen = 0;
	CNC_MouseX = 0;
	CNC_MouseY = 0;
	CNC_MouseState = 0;
	CNC_Countdown = 0;
	CNC_RngState = 12345;
	CNC_MixCount = 0;
	CNC_AnimCount = 0;
	CNC_ClickPixX = 10;
	CNC_ClickPixY = 10;
	CNC_ClickPixColor = 0x80;
	SeenBuff.CNC_ID = 0;
	HidPage.CNC_ID = 1;
	SysMemPage.CNC_ID = 2;
	HiddenPage.CNC_ID = 3;
	CNC_NextBufferId = 4;
}

void CNC_MapselTD_Set_House(int house)
{
	CNC_PlayerType.House = (HousesType)house;
}

void CNC_MapselTD_Set_Scenario(int scenario)
{
	Scenario = scenario;
}

void CNC_MapselTD_Set_Scen_Dir(int dir)
{
	ScenDir = (ScenarioDirType)dir;
}

void CNC_MapselTD_Set_Mouse(int x, int y)
{
	CNC_MouseX = x;
	CNC_MouseY = y;
}

void CNC_MapselTD_Set_Mouse_State(int state)
{
	CNC_MouseState = state;
}

void CNC_MapselTD_Arm_Click_After_Clears(int clears, int key)
{
	CNC_ArmAfterClears = clears;
	CNC_ArmedKey = key;
	CNC_ClearsSeen = 0;
}

void CNC_MapselTD_Set_Control_Q(int value)
{
	ControlQ = value;
}

void CNC_MapselTD_Set_Countdown(int value)
{
	CNC_Countdown = value;
}

void CNC_MapselTD_Reset_Rng(unsigned seed)
{
	CNC_RngState = seed;
}

void CNC_MapselTD_Set_Click_Pixel(int x, int y, int color)
{
	CNC_ClickPixX = x;
	CNC_ClickPixY = y;
	CNC_ClickPixColor = color;
}

void CNC_MapselTD_Push_Key(int key)
{
	if (CNC_KeyCount < 256) {
		CNC_Keys[(CNC_KeyHead + CNC_KeyCount) & 255] = key;
		CNC_KeyCount++;
	}
}

int CNC_MapselTD_Scen_Dir(void)
{
	return (int)ScenDir;
}

int CNC_MapselTD_Scen_Var(void)
{
	return (int)ScenVar;
}

}
