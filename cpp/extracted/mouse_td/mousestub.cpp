#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the mouse's closure carries -- recorders, not a screen.
//
// `MOUSE.CPP`'s own bodies animate the pointer and load the shape file. The
// calls it makes are the closure declared in `mousestub.h`: the base
// `ScrollClass` hooks, the `CountDownTimerClass` clock, the `MOUSE.SHP` load
// path, and `Extract_Shape` / `Set_Mouse_Cursor`. This file supplies those for
// the C++ side of the differential harness, recording every argument the module
// passes so the Rust side can be compared without a display or a Win32 clock.
//
// The record layouts are repeated verbatim in `cpp/harness/mouse_td_diff.cpp`
// (one definition per translation unit, identical tokens), and mirrored by the
// Rust crate. The accessors are plain C symbols both sides declare.
#include "mouse.h"

#include <stdint.h>
#include <string.h>

/* The harness-owned clock (`Get_Ticks`) and the three load-path switches. */
cnc_long CNC_Mouse_Ticks = 0;
int CNC_Mouse_FileAvailable = 0;
int CNC_Mouse_LoadNull = 0;
int CNC_Mouse_MixNull = 0;

cnc_long Get_Ticks(void)
{
	return CNC_Mouse_Ticks;
}

struct CNC_Mouse_DisplayRecord {
	int ExtractCalls;
	int ExtractShape[8];
	int ExtractNull[8];

	int CursorCalls;
	int CursorX[8];
	int CursorY[8];
	long long CursorPtr[8];

	int LoadCalls;
	int LoadAvailable;
	char LoadName[16];

	int MixCalls;
	int MixNull;
	char MixName[16];
};

struct CNC_Mouse_BaseRecord {
	int AICalls;
	unsigned AIInput[8];
	int AIX[8];
	int AIY[8];

	int OneTimeCalls;
	int InitClearCalls;
};

static CNC_Mouse_DisplayRecord Display;
static CNC_Mouse_BaseRecord Base;

/* The shapes buffer the load path hands back; the address is a sentinel, not a
** shape file. The cursor pointer is derived from the shape number so both
** sides agree without sharing addresses. */
static const uintptr_t SHAPES_SENTINEL = 0x10000;

static void copy_name(char *dest, char const *src)
{
	int i = 0;
	if (src != 0) {
		while (i < 15 && src[i] != 0) {
			dest[i] = src[i];
			i++;
		}
	}
	dest[i] = 0;
}

void ScrollClass::AI(KeyNumType &input, int x, int y)
{
	int i = Base.AICalls;
	if (i < 8) {
		Base.AIInput[i] = (unsigned)input;
		Base.AIX[i] = x;
		Base.AIY[i] = y;
	}
	Base.AICalls++;
}

void ScrollClass::One_Time(void)
{
	Base.OneTimeCalls++;
}

void ScrollClass::Init_Clear(void)
{
	Base.InitClearCalls++;
}

RawFileClass::RawFileClass(char const *filename)
{
	Name = filename;
	copy_name(Display.LoadName, filename);
}

int RawFileClass::Is_Available(int forced)
{
	(void)forced;
	return CNC_Mouse_FileAvailable;
}

void * Load_Alloc_Data(FileClass &file)
{
	(void)file;
	Display.LoadCalls++;
	Display.LoadAvailable = CNC_Mouse_FileAvailable;
	if (CNC_Mouse_LoadNull) {
		return 0;
	}
	return (void *)SHAPES_SENTINEL;
}

void const * MixFileClass::Retrieve(char const *filename)
{
	Display.MixCalls++;
	Display.MixNull = CNC_Mouse_MixNull;
	copy_name(Display.MixName, filename);
	if (CNC_Mouse_MixNull) {
		return 0;
	}
	return (void const *)SHAPES_SENTINEL;
}

void * Extract_Shape(void const *buffer, int shape)
{
	int i = Display.ExtractCalls;
	if (i < 8) {
		Display.ExtractShape[i] = shape;
		Display.ExtractNull[i] = (buffer == 0) ? 1 : 0;
	}
	Display.ExtractCalls++;
	if (buffer == 0) {
		return 0;
	}
	return (void *)(SHAPES_SENTINEL + 0x10000 + (uintptr_t)shape);
}

void * Set_Mouse_Cursor(int hotx, int hoty, void *cursor)
{
	int i = Display.CursorCalls;
	if (i < 8) {
		Display.CursorX[i] = hotx;
		Display.CursorY[i] = hoty;
		Display.CursorPtr[i] = (long long)(intptr_t)cursor;
	}
	Display.CursorCalls++;
	return cursor;
}

/* `MOUSE.H` declares `Load`/`Save`/`Code_Pointers`/`Decode_Pointers` but
** `MOUSE.CPP` has no body for any of them -- they are pure declarations in the
** shipped header, and the vtable still needs slots. The closure supplies the
** no-op/refusal the missing bodies amount to; nothing in the unit calls them. */
bool MouseClass::Load(FileClass &file)
{
	(void)file;
	return false;
}

bool MouseClass::Save(FileClass &file)
{
	(void)file;
	return false;
}

void MouseClass::Code_Pointers(void)
{
}

void MouseClass::Decode_Pointers(void)
{
}

/* The shipped `One_Time` expression, read exactly as written over the Win32
** `sizeof(VectorClass<CellClass>)`. The value is stored in `MouseClass::VTable`
** and never read by this unit; `patch_mouse_td_output.py` keeps the Rust side a
** pinned opaque write instead of repeating an address-dependent read. */
void * Mouse_VTable_From_This(void *that)
{
	return ((void **)(((char *)that) + sizeof(VectorClass<CellClass>) - 4))[0];
}

extern "C" const CNC_Mouse_DisplayRecord *CNC_Mouse_Display_Record_Get(void)
{
	return &Display;
}

extern "C" const CNC_Mouse_BaseRecord *CNC_Mouse_Base_Record_Get(void)
{
	return &Base;
}

extern "C" void CNC_Mouse_Display_Record_Reset(void)
{
	Display.ExtractCalls = 0;
	Display.CursorCalls = 0;
	Display.LoadCalls = 0;
	Display.LoadAvailable = -1;
	memset(Display.LoadName, 0, sizeof(Display.LoadName));
	Display.MixCalls = 0;
	Display.MixNull = -1;
	memset(Display.MixName, 0, sizeof(Display.MixName));
	for (int i = 0; i < 8; i++) {
		Display.ExtractShape[i] = -1;
		Display.ExtractNull[i] = -1;
		Display.CursorX[i] = -1;
		Display.CursorY[i] = -1;
		Display.CursorPtr[i] = -1;
	}
}

extern "C" void CNC_Mouse_Base_Record_Reset(void)
{
	Base.AICalls = 0;
	Base.OneTimeCalls = 0;
	Base.InitClearCalls = 0;
	for (int i = 0; i < 8; i++) {
		Base.AIInput[i] = 0xFFFFFFFFu;
		Base.AIX[i] = -1;
		Base.AIY[i] = -1;
	}
}
