// The input closure the gadget unit's differential harness drives -- the C++
// half.
//
// `TIBERIANDAWN/GADGET.CPP` is the gadget arithmetic: the constructor and
// field order, the click test, the focus/sticky bookkeeping, the list sweeps
// and the `Input` dispatch. Everything that is not that arithmetic is here:
// the scripted key queue, the button state `Keyboard::Down` reports, and the
// queue/live mouse positions. `rust/cnc_gadget_td` holds the same state on
// the Rust side, so both implementations see the same stream.
#include "gadget.h"

#define CNC_QUEUE_SIZE 64

static KeyNumType InputQueue[CNC_QUEUE_SIZE];
static int InputHead;
static int InputTail;

static int HeldLeft;
static int HeldRight;

static int LiveMouseX;
static int LiveMouseY;
static int QueueMouseX;
static int QueueMouseY;

static KeyboardState KbdState = {0, 0};
KeyboardState * _Kbd = &KbdState;

KeyNumType CNC_Keyboard_Check(void)
{
	if (InputHead == InputTail) {
		return(KN_NONE);
	}
	return(InputQueue[InputHead]);
}

KeyNumType CNC_Keyboard_Get(void)
{
	if (InputHead == InputTail) {
		return(KN_NONE);
	}
	KeyNumType key = InputQueue[InputHead];
	InputHead = (InputHead + 1) % CNC_QUEUE_SIZE;
	return(key);
}

int CNC_Keyboard_Down(KeyNumType key)
{
	if (key == KN_LMOUSE) return(HeldLeft);
	if (key == KN_RMOUSE) return(HeldRight);
	return(0);
}

int Get_Mouse_X(void)
{
	return(LiveMouseX);
}

int Get_Mouse_Y(void)
{
	return(LiveMouseY);
}

extern "C" void CNC_Gadget_Input_Reset(void)
{
	InputHead = 0;
	InputTail = 0;
	HeldLeft = 0;
	HeldRight = 0;
	LiveMouseX = 0;
	LiveMouseY = 0;
	QueueMouseX = 0;
	QueueMouseY = 0;
	KbdState.MouseQX = 0;
	KbdState.MouseQY = 0;
}

extern "C" void CNC_Gadget_Push_Key(int key)
{
	InputQueue[InputTail] = (KeyNumType)key;
	InputTail = (InputTail + 1) % CNC_QUEUE_SIZE;
}

extern "C" void CNC_Gadget_Set_Mouse(int x, int y)
{
	LiveMouseX = x;
	LiveMouseY = y;
}

extern "C" void CNC_Gadget_Set_Mouse_Queue(int x, int y)
{
	QueueMouseX = x;
	QueueMouseY = y;
	KbdState.MouseQX = x;
	KbdState.MouseQY = y;
}

extern "C" void CNC_Gadget_Set_Held(int left, int right)
{
	HeldLeft = left;
	HeldRight = right;
}
