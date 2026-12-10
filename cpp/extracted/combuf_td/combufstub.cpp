// Harness TU (not translated): mono recorders.
#include "combufstub.h"

#include <cstdarg>
#include <cstdio>

extern "C" void cnc_combuf_td_mono_clear(void);
extern "C" void cnc_combuf_td_mono_set_cursor(int x, int y);
extern "C" int cnc_combuf_td_mono_printf_text(const char *text);

void Mono_Clear_Screen(void) { cnc_combuf_td_mono_clear(); }
void CCDebugString(char const *text) { (void)text; }
void Mono_Set_Cursor(int x, int y) { cnc_combuf_td_mono_set_cursor(x, y); }
int Mono_Printf(const char *fmt, ...) {
	char buf[512];
	va_list ap;
	va_start(ap, fmt);
	std::vsnprintf(buf, sizeof(buf), fmt, ap);
	va_end(ap);
	return cnc_combuf_td_mono_printf_text(buf);
}

char *ConnectionClass::Command_Name(int command) {
	static char buf[32];
	std::snprintf(buf, sizeof(buf), "C%d", command);
	return buf;
}
