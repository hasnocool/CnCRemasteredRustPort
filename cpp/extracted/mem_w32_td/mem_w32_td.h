// Closure TIBERIANDAWN/WIN32LIB/MEM.CPP needs, narrowed to the reached
// slice with shipped spellings (WWSTD.H PRIVATE/MAX, WWMEM.H Mem_*
// prototypes, TIMER.H TimerClass/TickCount, MEMFLAG.H Mem_Copy/
// Add_Long_To_Pointer). TimerClass mirrors TIMER.CPP over a stub tick
// source advancing by 16 on every Get_Ticks call (one paragraph per
// Time() call, so the >>4 time stamps in MEM.CPP tick deterministically);
// Mem_Copy wraps memcpy in memstub.cpp. CNC_MEM_W32_TD_* controls drive
// both sides identically.
#ifndef MEM_W32_TD_H
#define MEM_W32_TD_H
#include <windows.h>
#include <stddef.h>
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

template<class T> T MAX(T a, T b) { return (b > a) ? b : a; }

typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		long Set(long value, BOOL start = TRUE);
		long Stop(void);
		long Start(void);
		long Reset(BOOL start = TRUE) { return(Set(0, start)); }
		long Time(void);
	protected:
		long Started;
		long Accumulated;
	private:
		BaseTimerEnum TickType;
		long Get_Ticks(void);
};
extern TimerClass TickCount;

void Mem_Copy(void const *source, void *dest, unsigned long bytes_to_copy);

inline void *Add_Long_To_Pointer(void const *ptr, long size)
{
	return ((void *)((char const *)ptr + size));
}

int Mem_Init(void *buffer, long size);
void *Mem_Alloc(void *poolptr, long lsize, unsigned long id);
int Mem_Free(void *poolptr, void *buffer);
void Mem_Reference(void *node);
void Mem_Lock_Block(void *node);
void Mem_In_Use(void *node);
void *Mem_Find(void *poolptr, unsigned long id);
unsigned long Mem_Get_ID(void *node);
void *Mem_Find_Oldest(void *poolptr);
void *Mem_Free_Oldest(void *poolptr);
long Mem_Pool_Size(void *poolptr);
long Mem_Avail(void *poolptr);
long Mem_Largest_Avail(void *poolptr);
void Mem_Cleanup(void *poolptr);

void CNC_MEM_W32_TD_Reset(void);
void CNC_MEM_W32_TD_SetTick(long value);
long CNC_MEM_W32_TD_Tick(void);

#endif
