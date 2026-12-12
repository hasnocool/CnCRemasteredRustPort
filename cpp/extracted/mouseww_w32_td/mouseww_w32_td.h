#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP needs, narrowed to the reached slice
// with shipped spellings (MOUSE.H WWMouseClass layout, GBUFFER.H viewport
// accessors). All WWMouseClass fields are public here so the harness can
// read/write them directly on both sides. GetCursorPos, the critical
// section functions and the mmsystem timer functions are recorders in
// mousewwstub.cpp (identical semantics in the generated stub TU);
// CNC_MOUSEWW_W32_TD_* controls drive both sides identically. The heavy
// rendering paths in the shipped unit are #if(0) and stay excluded.
#ifndef MOUSEWW_W32_TD_H
#define MOUSEWW_W32_TD_H
#include <stdint.h>
// Win32 LONG is 32-bit; the shared shim spells LONG as host `long`
// (64-bit), so its tagPOINT/tagRECT are 16/32 bytes. Mangle the shim
// names on include (its MSG.pt becomes the unused *_shim64 spelling;
// no unit here uses MSG) and define the Win32 layouts below.
#define tagPOINT tagPOINT_shim64
#define tagRECT tagRECT_shim64
#define POINT POINT_shim64
#define RECT RECT_shim64
#include <windows.h>
#undef tagPOINT
#undef tagRECT
#undef POINT
#undef RECT
typedef struct tagPOINT {
	int32_t x;
	int32_t y;
} POINT;
typedef struct tagRECT {
	int32_t left;
	int32_t top;
	int32_t right;
	int32_t bottom;
} RECT;
static_assert(sizeof(POINT) == 8, "Win32 POINT is 8 bytes");
static_assert(sizeof(RECT) == 16, "Win32 RECT is 16 bytes");
#include <mmsystem.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

template<class T> T MAX(T a, T b) { return (b > a) ? b : a; }
template<class T> T MIN(T a, T b) { return (b < a) ? b : a; }

typedef struct {
	cnc_long EnterCount;
	cnc_long LeaveCount;
	cnc_long InitCount;
	cnc_long DeleteCount;
} CRITICAL_SECTION;
typedef CRITICAL_SECTION *LPCRITICAL_SECTION;
void InitializeCriticalSection(LPCRITICAL_SECTION cs);
void DeleteCriticalSection(LPCRITICAL_SECTION cs);
void EnterCriticalSection(LPCRITICAL_SECTION cs);
void LeaveCriticalSection(LPCRITICAL_SECTION cs);

BOOL GetCursorPos(POINT *pt);

class GraphicBufferClass {
	public:
		GraphicBufferClass(void) : StubId(0) {}
		~GraphicBufferClass(void) {}
		cnc_long StubId; // dummy field: Rust ZST instances would all share one address
};

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		GraphicViewPortClass(GraphicBufferClass *gbuf, int width, int height);
		int Get_Width(void) { return(Width); }
		int Get_Height(void) { return(Height); }
		int Get_LockCount(void) { return(LockCount); }
		GraphicBufferClass *Get_Graphic_Buffer(void) { return(GfxBuff); }
		GraphicBufferClass *GfxBuff;
		int Width;
		int Height;
		int LockCount;
};

class WWMouseClass {
	public:
		enum {
			CONDHIDE = 1,
			CONDHIDDEN = 2,
		};
		WWMouseClass(GraphicViewPortClass *scr, int mouse_max_width, int mouse_max_height);
		~WWMouseClass();
		void *Set_Cursor(int xhotspot, int yhotspot, void *cursor);
		void Process_Mouse(void);
		void Hide_Mouse(void);
		void Show_Mouse(void);
		void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
		void Conditional_Show_Mouse(void);
		int Get_Mouse_State(void);
		int Get_Mouse_X(void);
		int Get_Mouse_Y(void);
		void Get_Mouse_XY(int &x, int &y);
		void Draw_Mouse(GraphicViewPortClass *scr);
		void Erase_Mouse(GraphicViewPortClass *scr, int forced = FALSE);
		void Block_Mouse(GraphicBufferClass *buffer);
		void Unblock_Mouse(GraphicBufferClass *buffer);
		void Set_Cursor_Clip(void);
		void Clear_Cursor_Clip(void);
		void Low_Hide_Mouse(void);
		void Low_Show_Mouse(int x, int y);

		char *MouseCursor;
		int MouseXHot;
		int MouseYHot;
		int CursorWidth;
		int CursorHeight;
		char *MouseBuffer;
		int MouseBuffX;
		int MouseBuffY;
		int MaxWidth;
		int MaxHeight;
		int MouseCXLeft;
		int MouseCYUpper;
		int MouseCXRight;
		int MouseCYLower;
		char MCFlags;
		char MCCount;
		GraphicViewPortClass *Screen;
		char *PrevCursor;
		int MouseUpdate;
		int State;
		char *EraseBuffer;
		int EraseBuffX;
		int EraseBuffY;
		int EraseBuffHotX;
		int EraseBuffHotY;
		int EraseFlags;
		CRITICAL_SECTION MouseCriticalSection;
		unsigned TimerHandle;
};

void Block_Mouse(GraphicBufferClass *buffer);
void Unblock_Mouse(GraphicBufferClass *buffer);
void Hide_Mouse(void);
void Show_Mouse(void);
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
int Get_Mouse_State(void);
void *Set_Mouse_Cursor(int hotx, int hoty, void *cursor);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void CALLBACK Process_Mouse(UINT event_id, UINT res1, uint32_t user, uint32_t res2, uint32_t res3);

void CNC_MOUSEWW_W32_TD_Reset(void);
void CNC_MOUSEWW_W32_TD_SetCursorPos(int32_t x, int32_t y);
int32_t CNC_MOUSEWW_W32_TD_CursorPosCalls(void);
void CNC_MOUSEWW_W32_TD_SetForceMouseX(int value);
void CNC_MOUSEWW_W32_TD_SetForceMouseY(int value);
int CNC_MOUSEWW_W32_TD_BeginCalls(void);
int CNC_MOUSEWW_W32_TD_EndCalls(void);
int CNC_MOUSEWW_W32_TD_KillCalls(void);

#endif
