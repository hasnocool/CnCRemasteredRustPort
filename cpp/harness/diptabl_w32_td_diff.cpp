// Differential test: TIBERIANDAWN/WIN32LIB/_DIPTABL.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/diptabl_w32_td -isystem cpp/win32shim \
//   cpp/harness/diptabl_w32_td_diff.cpp cpp/extracted/diptabl_w32_td/diptabl.cpp \
//   rust/target/release/libcnc__diptabl_w32_td.a -lpthread -ldl -lm -o /tmp/cnc__diptabl_w32_td_diff
#include <cstdio>
#include <cstring>
#include "diptabl.h"
extern "C" {
char const *cnc__diptabl_w32_td_common_ptr(void);
char const *cnc__diptabl_w32_td_dipthong_ptr(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[256];
    const char *rs_common = cnc__diptabl_w32_td_common_ptr();
    std::snprintf(buf, sizeof buf, "Common cpp='%.16s' rs='%.16s'", Common, rs_common ? rs_common : "(null)");
    CHECK(rs_common != nullptr && std::memcmp(Common, rs_common, 16) == 0, buf);
    const char *rs_dip = cnc__diptabl_w32_td_dipthong_ptr();
    CHECK(rs_dip != nullptr && std::memcmp(Dipthong, rs_dip, 16 * 8) == 0, "Dipthong 128 bytes equal");
    // Spot-check shipped sentinels.
    CHECK(Common[0] == ' ' && Common[1] == 'e' && Common[15] == 'm', "Common shipped endpoints");
    CHECK(Dipthong[0][0] == 't' && Dipthong[15][7] == 'm', "Dipthong shipped endpoints");
    std::printf("diptabl_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
