#include "loadpal_w32_td.h"
#include <cstring>

static int CallCount = 0;
static unsigned long LastSize = 0;
static void *LastPtr = NULL;
static char LastName[128];

unsigned long __cdecl Load_Data(char const *name, void *ptr, unsigned long size)
{
	CallCount++;
	LastSize = size;
	LastPtr = ptr;
	if (name) {
		std::strncpy(LastName, name, sizeof(LastName) - 1);
		LastName[sizeof(LastName) - 1] = '\0';
	} else {
		LastName[0] = '\0';
	}
	return(size);
}

void CNC_LOADPAL_W32_TD_Reset(void)
{
	CallCount = 0;
	LastSize = 0;
	LastPtr = NULL;
	LastName[0] = '\0';
}

int CNC_LOADPAL_W32_TD_CallCount(void) { return(CallCount); }
unsigned long CNC_LOADPAL_W32_TD_LastSize(void) { return(LastSize); }
void *CNC_LOADPAL_W32_TD_LastPtr(void) { return(LastPtr); }
char const *CNC_LOADPAL_W32_TD_LastName(void) { return(LastName); }
