// Differential test: TIBERIANDAWN/IPX.CPP (shipped shape) vs rust/cnc_ipx_td.
//
// Under shipped defines (WIN32, NOT_FOR_WIN95 undefined) the unit's only
// live code is IPX_SPX_Installed's `return (IPX_Initialise());` -- 4 own
// live lines measured. The C++ half compiles the extraction
// (cpp/extracted/ipx_td/ipx.cpp + ipxstub.cpp, vendor bodies verbatim
// with umbrella routed to ipxstub.h) with the shipped symbol renamed;
// the Rust half is cnc_ipx_td_spx_installed. Both sides' IPX_Initialise
// recorder is set to the same scripted result per case.
//
// Build/run manually:
//   cargo build --release -p cnc_ipx_td
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/ipx_td \
//     -DIPX_SPX_Installed=IPX_SPX_Installed_orig \
//     cpp/harness/ipx_td_diff.cpp cpp/extracted/ipx_td/ipx.cpp \
//     cpp/extracted/ipx_td/ipxstub.cpp \
//     rust/target/release/libcnc_ipx_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ipx_td_diff
#include <cstdio>
#include <cstdint>

int IPX_SPX_Installed_orig(void);
extern "C" int cnc_ipx_td_spx_installed(void);
extern "C" void cnc_ipx_td_initialise_set(int result);
extern "C" int cnc_ipx_td_initialise_calls(void);
extern "C" void cnc_ipx_td_initialise_reset(void);
extern "C" void CNC_IPX_Initialise_Set(int result);
extern "C" int CNC_IPX_Initialise_Calls(void);
extern "C" void CNC_IPX_Initialise_Reset(void);

namespace {
int failures = 0;
int checks = 0;
void check(bool ok, const char* what, int index) {
    checks++;
    if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}
} // namespace

int main() {
    const int results[] = {0, 1, 2, 0, 2, 1, 0, 0, 1, 2, 7, -1, 0, 1, 2, 0};
    for (int i = 0; i < 16; i++) {
        CNC_IPX_Initialise_Reset();
        cnc_ipx_td_initialise_reset();
        CNC_IPX_Initialise_Set(results[i]);
        cnc_ipx_td_initialise_set(results[i]);
        int orig = IPX_SPX_Installed_orig();
        int rust = cnc_ipx_td_spx_installed();
        check(orig == rust, "IPX_SPX_Installed agrees", i);
        check(orig == results[i], "shipped forwards IPX_Initialise result", i);
        check(CNC_IPX_Initialise_Calls() == 1, "C++ recorder saw one call", i);
        check(cnc_ipx_td_initialise_calls() == 1, "Rust recorder saw one call", i);
    }
    std::printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
