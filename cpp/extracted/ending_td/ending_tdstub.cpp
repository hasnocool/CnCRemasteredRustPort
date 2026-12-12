#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the ending screens' closure carries -- recorders, not paint.
//
// `ENDING.CPP:38-256` plays the GDI or Nod ending movie, presents the score,
// runs the "choose a target" interaction, and ends with the Red Alert teaser.
// The arithmetic that is the module is the movie choice, the target selection
// rectangle, the three-second delay loops and the `NODEND%d` filename. The
// display, movie, sample, input and file calls they make are the closure
// declared in `ending_tdstub.h`; this file supplies those calls for the C++
// side of the differential harness, recording what was asked for so the Rust
// side can be compared against it without a screen or a sound card.
//
// The record layout is repeated verbatim in `cpp/harness/ending_td_diff.cpp`
// (one definition per translation unit, identical tokens) and in
// `rust/cnc_ending_td/src/lib.rs`'s `#[repr(C)] EventRecord`. The accessors are
// plain C symbols both sides declare.
#include "ending.h"

#include <stdint.h>
#include <string.h>

#define MAX_EVENTS 1200

struct CNC_Ending_Record {
	int Calls;
	int Op[MAX_EVENTS];
	long long A[MAX_EVENTS][10];
	char Text[MAX_EVENTS][40];
};

static CNC_Ending_Record Record;

/* ---- the scripted world ------------------------------------------------ */

static int TempleIonedValue = 0;
static int TrailerAvailable = 1;
static int ClockTicks = 2;
static int KeyboardFalseCalls = 1;
static int KanefinlPlaying = 0;
static int Loopie6mPlaying = 1;
static int KeyValue = 0x1001;
static int MouseXValue = 200;
static int MouseYValue = 250;
static int SampleCounter = 0;

/* The samples and the loaded palette are identified by their addresses. */
static void *KanefinlSample = (void *)(uintptr_t)0x1001;
static void *Loopie6mSample = (void *)(uintptr_t)0x1002;
static void *LoadedPalette = (void *)(uintptr_t)0x1003;
static void *DummyFont = (void *)(uintptr_t)0x1004;

/* Object identities used in the event stream. */
enum {
	OBJ_PSEUDO = 0,
	OBJ_TEXTPRINT = 1,
	OBJ_SEEN = 2,
	OBJ_HID = 3,
	OBJ_SYSMEM = 4,
	OBJ_OTHER = 5
};

static void Copy_Text(char *dest, char const *src)
{
	int i = 0;
	if (src != NULL) {
		for (; i < 39 && src[i] != '\0'; i++) {
			dest[i] = src[i];
		}
	}
	for (; i < 40; i++) {
		dest[i] = '\0';
	}
}

static void Add(int op, char const *text, long long a0 = 0, long long a1 = 0,
	long long a2 = 0, long long a3 = 0, long long a4 = 0, long long a5 = 0,
	long long a6 = 0, long long a7 = 0, long long a8 = 0, long long a9 = 0)
{
	int i = Record.Calls;
	if (i < 0 || i >= MAX_EVENTS) {
		return;
	}
	Record.Op[i] = op;
	Record.A[i][0] = a0;
	Record.A[i][1] = a1;
	Record.A[i][2] = a2;
	Record.A[i][3] = a3;
	Record.A[i][4] = a4;
	Record.A[i][5] = a5;
	Record.A[i][6] = a6;
	Record.A[i][7] = a7;
	Record.A[i][8] = a8;
	Record.A[i][9] = a9;
	Copy_Text(Record.Text[i], text);
	Record.Calls = i + 1;
}

static int Object_Id(GraphicBufferClass *object)
{
	if (object == PseudoSeenBuff) return OBJ_PSEUDO;
	if (object == TextPrintBuffer) return OBJ_TEXTPRINT;
	if (object == &SeenBuff) return OBJ_SEEN;
	if (object == &HidPage) return OBJ_HID;
	if (object == &SysMemPage) return OBJ_SYSMEM;
	return OBJ_OTHER;
}

static int Sample_Id(void const *sample)
{
	if (sample == KanefinlSample) return 1;
	if (sample == Loopie6mSample) return 2;
	return 0;
}

/* ---- declared globals -------------------------------------------------- */

bool TempleIoned = false;
bool InterpolationPaletteChanged = false;
unsigned char *InterpolationPalette = NULL;
unsigned char *BlackPalette = (unsigned char *)(uintptr_t)0x2001;
unsigned char *Palette = (unsigned char *)(uintptr_t)0x2002;
void const *ScoreFontPtr = (void const *)(uintptr_t)0x2003;
int FontXSpacing = 2;
int PreserveVQAScreen = 0;

ScoreClass Score;
TextBlitClass BlitList;
GraphicBufferClass SeenBuff(640, 480, 0);
GraphicBufferClass HidPage(640, 480, 0);
GraphicBufferClass SysMemPage(320, 200, 0);
GraphicBufferClass *PseudoSeenBuff = NULL;
GraphicBufferClass *TextPrintBuffer = NULL;
ScorePrintClass *ScoreObjs[MAXSCOREOBJS] = { 0 };
WWKeyboardClass KbdObject;
WWKeyboardClass *_Kbd = &KbdObject;

/* ---- the file probe ---------------------------------------------------- */

CCFileClass::CCFileClass(char const *filename)
{
	Name = filename;
}

CCFileClass::~CCFileClass(void)
{
}

int CCFileClass::Is_Available(int forced)
{
	(void)forced;
	int available = TrailerAvailable;
	Add(2, Name, available);
	return available;
}

/* ---- the countdown ----------------------------------------------------- */

CountDownTimerClass::CountDownTimerClass(void)
{
	DelayTime = 0;
}

CountDownTimerClass::~CountDownTimerClass(void)
{
}

cnc_long CountDownTimerClass::Set(cnc_long set, int start)
{
	Add(7, NULL, set, start);
	DelayTime = ClockTicks;
	return set;
}

cnc_long CountDownTimerClass::Time(void)
{
	cnc_long value = DelayTime;
	Add(8, NULL, value);
	if (DelayTime > 0) {
		DelayTime--;
	}
	return value;
}

/* ---- the buffers ------------------------------------------------------- */

GraphicBufferClass::GraphicBufferClass(int w, int h, void *buffer)
{
	Width = w;
	Height = h;
	Buffer = buffer;
}

GraphicBufferClass::~GraphicBufferClass(void)
{
}

int GraphicBufferClass::Get_Width(void)
{
	return Width;
}

int GraphicBufferClass::Get_Height(void)
{
	return Height;
}

void *GraphicBufferClass::Get_Buffer(void)
{
	return Buffer;
}

void GraphicBufferClass::Clear(void)
{
	Add(13, NULL, Object_Id(this));
}

void GraphicBufferClass::Blit(GraphicBufferClass &dest)
{
	Add(16, NULL, Object_Id(this), Object_Id(&dest));
}

void GraphicBufferClass::Scale(GraphicBufferClass &dest, int src_x, int src_y,
	int dst_x, int dst_y, int src_w, int src_h, int dst_w, int dst_h)
{
	Add(5, NULL, Object_Id(this), Object_Id(&dest), src_x, src_y, dst_x,
		dst_y, src_w, src_h, dst_w, dst_h);
}

void GraphicBufferClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	Add(37, NULL, Object_Id(this), sx, sy, dx, dy, color);
}

void TextBlitClass::Clear(void)
{
	Add(14, NULL);
}

/* ---- the score text ---------------------------------------------------- */

ScorePrintClass::ScorePrintClass(void const *string, int xpos, int ypos,
	void const *palette, int background)
{
	(void)background;
	unsigned char const *pal = (unsigned char const *)palette;
	long long packed = 0;
	if (pal != NULL) {
		for (int i = 0; i < 4; i++) {
			packed |= ((long long)pal[i]) << (8 * i);
		}
	}
	Add(30, (char const *)string, xpos, ypos, packed);
}

ScorePrintClass::~ScorePrintClass(void)
{
}

int Alloc_Object(ScorePrintClass *obj)
{
	for (int i = 0; i < MAXSCOREOBJS; i++) {
		if (ScoreObjs[i] == NULL) {
			ScoreObjs[i] = obj;
			Add(31, NULL, i);
			return i;
		}
	}
	return 0;
}

void ScoreClass::Presentation(void)
{
	Add(1, NULL);
}

/* ---- the keyboard and mouse ------------------------------------------- */

int Keyboard::Get(void)
{
	Add(32, NULL, KeyValue);
	return KeyValue;
}

int Keyboard::Check(void)
{
	int checked;
	if (KeyboardFalseCalls > 0) {
		KeyboardFalseCalls--;
		checked = 0;
	} else {
		checked = 1;
	}
	Add(33, NULL, checked);
	return checked;
}

void Keyboard::Clear(void)
{
	Add(27, NULL);
}

/* ---- movies, palettes, samples and mouse ------------------------------- */

void Play_Movie(char const *name, ThemeType theme, bool clrscrn)
{
	Add(0, name, (long long)theme, clrscrn ? 1 : 0);
}

void Fade_Palette_To(void *palette1, unsigned int delay, void (*callback)())
{
	long long which = 2;
	if (palette1 == BlackPalette) which = 0;
	else if (palette1 == Palette) which = 1;
	Add(3, NULL, which, delay, callback != NULL ? 1 : 0);
}

void Call_Back(void)
{
	Add(9, NULL);
}

void Call_Back_Delay(int time)
{
	Add(10, NULL, time);
}

void Hide_Mouse(void)
{
	Add(18, NULL);
}

void Show_Mouse(void)
{
	Add(19, NULL);
}

void Wait_Vert_Blank(void)
{
	Add(20, NULL);
}

void Set_Palette(void *palette)
{
	long long which = (palette == LoadedPalette) ? 3 : 0;
	Add(21, NULL, which);
}

void Increase_Palette_Luminance(unsigned char *palette, int red, int green,
	int blue, int cap)
{
	Add(24, NULL, palette != NULL ? 1 : 0, red, green, blue, cap);
}

void Read_Interpolation_Palette(char const *palette_file_name)
{
	Add(25, palette_file_name);
}

void Interpolate_2X_Scale(GraphicBufferClass *source, GraphicBufferClass *dest,
	char const *palette_file_name)
{
	Add(26, palette_file_name, Object_Id(source), Object_Id(dest));
}

void *Set_Font(void const *fontptr)
{
	long long which = 2;
	if (fontptr == ScoreFontPtr) which = 0;
	else if (fontptr == NULL) which = 1;
	Add(11, NULL, which, 1);
	return DummyFont;
}

void Clear_KeyBuffer(void)
{
	Add(6, NULL);
}

cnc_long Load_Uncompress(CCFileClass const &file, GraphicBufferClass &uncomp_buff,
	GraphicBufferClass &dest_buff)
{
	Add(4, file.Name, 3, Object_Id(&uncomp_buff), Object_Id(&dest_buff));
	return 0;
}

cnc_long Load_Uncompress(CCFileClass const &file, GraphicBufferClass &uncomp_buff,
	GraphicBufferClass &dest_buff, void *reserved_data)
{
	long long reserved = (reserved_data == Palette) ? 1 : 0;
	Add(4, file.Name, 4, Object_Id(&uncomp_buff), Object_Id(&dest_buff), reserved);
	return 0;
}

void *Load_Alloc_Data(CCFileClass const &file)
{
	Add(15, file.Name, 1);
	LoadedPalette = new unsigned char[16];
	return LoadedPalette;
}

void *Load_Sample(char const *filename)
{
	SampleCounter++;
	void *sample = (SampleCounter == 1) ? KanefinlSample : Loopie6mSample;
	Add(17, filename, Sample_Id(sample));
	return sample;
}

void Free_Sample(void const *sample)
{
	Add(34, NULL, Sample_Id(sample));
}

int Play_Sample(void const *sample, int priority, int volume, signed short panloc)
{
	(void)panloc;
	Add(28, NULL, Sample_Id(sample), priority, volume);
	return 1;
}

int Is_Sample_Playing(void const *sample)
{
	int id = Sample_Id(sample);
	int playing;
	if (id == 1) playing = KanefinlPlaying;
	else if (id == 2) playing = Loopie6mPlaying;
	else playing = 0;
	Add(29, NULL, id, playing);
	return playing;
}

char const *Text_String(int string)
{
	if (string == TXT_SEL_TARGET) {
		return "Select a target";
	}
	return "";
}

/* ---- the harness's script and read ------------------------------------ */

extern "C" void CNC_Ending_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	KbdObject.MouseQX = MouseXValue;
	KbdObject.MouseQY = MouseYValue;
}

extern "C" const CNC_Ending_Record *CNC_Ending_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Ending_Script(int temple_ioned, int trailer_available,
	int clock_ticks, int keyboard_false_calls, int kanefinl_playing,
	int loopie6m_playing, int key, int mouse_x, int mouse_y)
{
	TempleIoned = temple_ioned != 0;
	TempleIonedValue = temple_ioned;
	TrailerAvailable = trailer_available;
	ClockTicks = clock_ticks;
	KeyboardFalseCalls = keyboard_false_calls;
	KanefinlPlaying = kanefinl_playing;
	Loopie6mPlaying = loopie6m_playing;
	KeyValue = key;
	MouseXValue = mouse_x;
	MouseYValue = mouse_y;
	KbdObject.MouseQX = mouse_x;
	KbdObject.MouseQY = mouse_y;
	SampleCounter = 0;
	PseudoSeenBuff = NULL;
	TextPrintBuffer = NULL;
	FontXSpacing = 2;
	PreserveVQAScreen = 0;
}

extern "C" int CNC_Ending_Temple_Ioned(void)
{
	return TempleIonedValue;
}
