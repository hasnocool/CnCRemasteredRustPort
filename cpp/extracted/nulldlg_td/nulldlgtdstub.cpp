// Harness TU (not translated): the mono recorder `Mono_Printf` the
// live `Smart_Printf` body reaches.
//
// The three closure globals (`Debug_Heap_Dump`, `Debug_Smart_Print`,
// `Special`) are owned by the Rust translation
// (`rust/cnc_nulldlg_td/src/lib.rs` exports them under their plain
// C++ symbol names, the `cnc_getcpu` precedent): one storage both
// sides read, and the crate's own parity tests link without a C++ TU.
//
// `Mono_Printf` formats with `vsnprintf` and forwards the text to
// the Rust recorder (`cnc_nulldlg_td_mono_printf_text`), so the C++
// side and the Rust side append to the one log the harness compares
// (the `combuf_td` precedent).
#include "nulldlgtdstub.h"

#include <cstdarg>
#include <cstdio>

extern "C" int cnc_nulldlg_td_mono_printf_text(char const *text);

int Mono_Printf(char const *fmt, ...) {
	char buf[512];
	va_list ap;
	va_start(ap, fmt);
	std::vsnprintf(buf, sizeof(buf), fmt, ap);
	va_end(ap);
	return cnc_nulldlg_td_mono_printf_text(buf);
}
