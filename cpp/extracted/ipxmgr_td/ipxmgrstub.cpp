// The C++ side's second TU for the `ipxmgr_td` extraction: the `Winsock`
// object and the variadic `Mono_Printf` (formatted here with vsnprintf,
// forwarded as text to the stub ABI). Not translated.
#include "ipxmgrstub.h"

#include <cstdarg>
#include <cstdio>

TcpipManagerClass Winsock;

extern "C" int Mono_Printf(const char *fmt, ...) {
	char buf[256];
	va_list ap;
	va_start(ap, fmt);
	std::vsnprintf(buf, sizeof(buf), fmt, ap);
	va_end(ap);
	return cnc_ipxmgr_td_mono_printf_text(buf);
}
