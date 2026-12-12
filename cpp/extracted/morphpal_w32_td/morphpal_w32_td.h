#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/MORPHPAL.CPP needs, narrowed to the reached
// slice with shipped spellings (WWSTD.H PRIVATE, TIMER.H TimerClass/TickCount,
// PALETTE.H Set_Palette/Morph_Palette). TimerClass mirrors TIMER.CPP over a
// stub tick source advancing by one on every Get_Ticks call, with TickCount
// started at construction so Morph_Palette's loop terminates deterministically;
// cb_ptr and Set_Palette are recorders in morphpalstub.cpp.
// CNC_MORPHPAL_W32_TD_* controls drive both sides identically.
#ifndef MORPHPAL_W32_TD_H
#define MORPHPAL_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef PRIVATE
#define PRIVATE static
#endif
#ifndef cdecl
#define cdecl __cdecl
#endif

typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Reset(BOOL start = TRUE) { return(Set(0, start)); }
		cnc_long Time(void);
	protected:
		cnc_long Started;
		cnc_long Accumulated;
	private:
		BaseTimerEnum TickType;
		cnc_long Get_Ticks(void);
};
extern TimerClass TickCount;

extern void (*cb_ptr) (void);

void __cdecl Set_Palette(void *palette);
void __cdecl Morph_Palette(void *src_palette, void *dst_palette, unsigned int delay, void (*callback) (void));

void CNC_MORPHPAL_W32_TD_Reset(void);
int CNC_MORPHPAL_W32_TD_SetPaletteCount(void);
void *CNC_MORPHPAL_W32_TD_LastPalettePtr(void);
unsigned char CNC_MORPHPAL_W32_TD_PaletteByte(int index);
void *CNC_MORPHPAL_W32_TD_CbPtr(void);

#endif
