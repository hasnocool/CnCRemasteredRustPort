// Differential test: TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/regionsz_w32_td -isystem cpp/win32shim \
//   cpp/harness/regionsz_w32_td_diff.cpp cpp/extracted/regionsz_w32_td/regionsz.cpp \
//   rust/target/release/libcnc_regionsz_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_regionsz_w32_td_diff
#include <cstdio>
#include <cstdint>
#include "regionsz_w32_td.h"
extern "C" {
int32_t cnc_regionsz_w32_td_size_of_region(int, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    static const int cases[][3] = {{3, 4, 12}, {0, 5, 0}, {5, 0, 0}, {256, 256, 65536}, {1, 1, 1}, {-2, 3, -6}, {-2, -3, 6}, {17, 19, 323}};
    char buf[256];
    for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
        int w = cases[i][0], h = cases[i][1], want = cases[i][2];
        long cppv = Size_Of_Region(w, h);
        int32_t rsv = cnc_regionsz_w32_td_size_of_region(w, h);
        std::snprintf(buf, sizeof buf, "Size_Of_Region(%d,%d) cpp=%ld rs=%d want=%d", w, h, cppv, rsv, want);
        CHECK(cppv == want && rsv == want, buf);
    }
    std::printf("regionsz_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
