#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the static button's drawing closure carries -- recorders, not
// paint, and the shipped `Buffer` bodies.
//
// `STATBTN.CPP` reaches the display and font layers through `LogicPage`,
// `Buffer_To_Page`, `Fancy_Text_Print`, `String_Pixel_Width`,
// `Conditional_Hide_Mouse` / `Conditional_Show_Mouse` and `Buffer`. Those are
// declared in `statbtnstub.h`; this file supplies them for the C++ side of the
// differential harness, recording what the button asked for so the Rust side
// can be compared against it without a screen.
//
// `Buffer` is not a recorder: its pointer/size/ownership contract is what
// `Draw_Background` and `Set_Text(resize)` read. Every body below is the
// shipped `REDALERT/BUFF.CPP` body, with `long` pinned to `int32_t`.
//
// The record layout is repeated verbatim in `cpp/harness/statbtn_diff.cpp` and
// in `rust/cnc_statbtn/src/lib.rs` (one definition per side, identical
// `#[repr(C)]`/plain-struct tokens). The accessor is a plain C symbol.
#include "statbtn.h"

struct CNC_StatButton_Record {
	int32_t HideCalls;
	int32_t HideX1;
	int32_t HideY1;
	int32_t HideX2;
	int32_t HideY2;
	int32_t ShowCalls;

	int32_t ToBufferCalls;
	int32_t ToBufferX;
	int32_t ToBufferY;
	int32_t ToBufferW;
	int32_t ToBufferH;
	int64_t ToBufferSize;
	int32_t ToBufferNull;

	int32_t LockCalls;
	int32_t UnlockCalls;
	int32_t LockResult;

	int32_t BufferToPageCalls;
	int32_t BufferToPageX;
	int32_t BufferToPageY;
	int32_t BufferToPageW;
	int32_t BufferToPageH;
	int32_t BufferToPageNull;

	int32_t FancyCalls;
	uint32_t FancyX;
	uint32_t FancyY;
	int32_t FancyForeNull;
	int32_t FancyForeIsScheme;
	uint32_t FancyBack;
	uint16_t FancyFlag;
	const char *FancyText;

	int32_t PixelCalls;
	uint32_t PixelWidth;
	const char *PixelText;
};

static CNC_StatButton_Record Record;

GraphicViewPortClass SeenBuff;
static GraphicViewPortClass OtherPage;
GraphicViewPortClass *LogicPage = &SeenBuff;
RemapControlType *GadgetClass::ColorScheme = 0;
int FontYSpacing = 3;
char FontHeight = 12;

cnc_long GraphicViewPortClass::To_Buffer(int x, int y, int w, int h, void *buff,
	cnc_long size)
{
	if (Record.ToBufferCalls < 1) {
		Record.ToBufferX = x;
		Record.ToBufferY = y;
		Record.ToBufferW = w;
		Record.ToBufferH = h;
		Record.ToBufferSize = (int64_t)size;
		Record.ToBufferNull = (buff == 0);
	}
	Record.ToBufferCalls++;
	return(0);
}

int GraphicViewPortClass::Lock(void)
{
	Record.LockCalls++;
	return(Record.LockResult);
}

int GraphicViewPortClass::Unlock(void)
{
	Record.UnlockCalls++;
	return(1);
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	if (Record.HideCalls < 1) {
		Record.HideX1 = x1;
		Record.HideY1 = y1;
		Record.HideX2 = x2;
		Record.HideY2 = y2;
	}
	Record.HideCalls++;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowCalls++;
}

unsigned int String_Pixel_Width(char const *string)
{
	unsigned int width = 0;
	if (string != 0) {
		width = (unsigned int)(strlen(string) * 6);
	}
	Record.PixelCalls++;
	Record.PixelWidth = width;
	Record.PixelText = string;
	return(width);
}

void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...)
{
	if (Record.FancyCalls < 1) {
		Record.FancyX = x;
		Record.FancyY = y;
		Record.FancyForeNull = (fore == 0);
		Record.FancyForeIsScheme = (fore == GadgetClass::ColorScheme);
		Record.FancyBack = back;
		Record.FancyFlag = flag;
		Record.FancyText = text;
	}
	Record.FancyCalls++;
}

cnc_long Buffer_To_Page(int x, int y, int w, int h, void *Buffer,
	GraphicViewPortClass &view)
{
	(void)view;
	if (Record.BufferToPageCalls < 1) {
		Record.BufferToPageX = x;
		Record.BufferToPageY = y;
		Record.BufferToPageW = w;
		Record.BufferToPageH = h;
		Record.BufferToPageNull = (Buffer == 0);
	}
	Record.BufferToPageCalls++;
	return(0);
}

/* The shipped `BUFF.CPP` bodies, with `long` pinned to `int32_t`. */

Buffer::Buffer(void * ptr, int32_t size) :
	BufferPtr(ptr),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(char * ptr, int32_t size) :
	BufferPtr(ptr),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(void const * ptr, int32_t size) :
	BufferPtr((void *)ptr),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(int32_t size) :
	BufferPtr(0),
	Size(size),
	IsAllocated(false)
{
	if (size > 0) {
		BufferPtr = new char[size];
		IsAllocated = true;
	}
}

Buffer::Buffer(Buffer const & buffer) :
	BufferPtr(buffer.BufferPtr),
	Size(buffer.Size),
	IsAllocated(false)
{
}

Buffer::~Buffer(void)
{
	Reset();
}

Buffer & Buffer::operator = (Buffer const & buffer)
{
	if (&buffer != this) {
		if (IsAllocated) {
			delete [] (char *)BufferPtr;
		}
		IsAllocated = false;
		BufferPtr = buffer.BufferPtr;
		Size = buffer.Size;
	}
	return(*this);
}

void Buffer::Reset(void)
{
	if (IsAllocated) {
		delete [] (char *)BufferPtr;
	}
	BufferPtr = 0;
	Size = 0;
	IsAllocated = false;
}

extern "C" const CNC_StatButton_Record *CNC_StatButton_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_StatButton_Record_Reset(void)
{
	Record = CNC_StatButton_Record();
	Record.HideX1 = Record.HideY1 = Record.HideX2 = Record.HideY2 = -1;
	Record.ToBufferX = Record.ToBufferY = -1;
	Record.ToBufferW = Record.ToBufferH = -1;
	Record.ToBufferSize = -1;
	Record.BufferToPageX = Record.BufferToPageY = -1;
	Record.BufferToPageW = Record.BufferToPageH = -1;
	Record.FancyX = Record.FancyY = 0;
	Record.FancyBack = 0;
	Record.FancyFlag = 0;
	Record.FancyText = 0;
	Record.PixelWidth = 0;
	Record.PixelText = 0;
	Record.LockResult = 1;
}

/* The shipped global points at the seen buffer; the harness can move it away
** to observe the `LogicPage == &SeenBuff` gate's other branch. */
extern "C" void CNC_StatButton_Set_Logic_Page(int on_seen)
{
	LogicPage = on_seen ? &SeenBuff : &OtherPage;
}

extern "C" void CNC_StatButton_Set_Lock_Result(int result)
{
	Record.LockResult = result;
}
