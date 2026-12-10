// Stub closure for TIBERIANDAWN/COMBUF.CPP: mono debug output.
// `WWLIB32_H` is defined (the shipped build includes wwlib32.h via the
// umbrella), so the Mono_Debug_Print bodies are live; the mono entry
// points are recorders in combufstub.cpp (the harness TU, not
// translated) forwarding formatted text to the Rust ABI.
#ifndef COMBUFSTUB_H
#define COMBUFSTUB_H

#define WWLIB32_H 1

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdio.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

void Mono_Clear_Screen(void);
void CCDebugString(char const *text);
void Mono_Set_Cursor(int x, int y);
int Mono_Printf(const char *fmt, ...);

class ConnectionClass {
public:
	static char *Command_Name(int command);
};

#endif
