// Differential test: REDALERT/IPX.CPP (shipped WIN32 shape) vs rust/cnc_ipx.
//
// Under shipped defines (WIN32) the unit's only live code is
// IPX_SPX_Installed's `return false;` -- 4 own live lines measured. The
// C++ half compiles the extraction (cpp/extracted/ipx/ipx.cpp, vendor
// bodies verbatim with umbrella routed to ipxstub.h) with the shipped
// symbol renamed; the Rust half is cnc_ipx_spx_installed.
//
// Build/run manually:
//   cargo build --release -p cnc_ipx
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/ipx \
//     -DIPX_SPX_Installed=IPX_SPX_Installed_orig \
//     cpp/harness/ipx_diff.cpp cpp/extracted/ipx/ipx.cpp \
//     rust/target/release/libcnc_ipx.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ipx_diff
#include <cstdio>
#include <cstdint>

int IPX_SPX_Installed_orig(void);
extern "C" int cnc_ipx_spx_installed(void);

namespace {
int failures = 0;
int checks = 0;
void check(bool ok, const char* what, int index) {
    checks++;
    if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}
} // namespace

int main() {
    for (int i = 0; i < 16; i++) {
        int orig = IPX_SPX_Installed_orig();
        int rust = cnc_ipx_spx_installed();
        check(orig == rust, "IPX_SPX_Installed agrees", i);
        check(orig == 0, "shipped returns not-installed (0)", i);
    }
    std::printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
