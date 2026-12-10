// Differential test: TIBERIANDAWN/WIN32LIB/LOADPAL.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/loadpal_w32_td -isystem cpp/win32shim \
//   cpp/harness/loadpal_w32_td_diff.cpp cpp/extracted/loadpal_w32_td/loadpal.cpp \
//   cpp/extracted/loadpal_w32_td/loadpalstub.cpp \
//   rust/target/release/libcnc_loadpal_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_loadpal_w32_td_diff
#include <cstdio>
#include <cstring>
#include "loadpal_w32_td.h"
extern "C" {
void cnc_loadpal_w32_td_load_palette(char *, void *);
void cnc_loadpal_w32_td_reset(void);
int cnc_loadpal_w32_td_call_count(void);
unsigned long cnc_loadpal_w32_td_last_size(void);
void *cnc_loadpal_w32_td_last_ptr(void);
char const *cnc_loadpal_w32_td_last_name(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];
    static unsigned char dest_a[768];
    static unsigned char dest_b[768];

    CNC_LOADPAL_W32_TD_Reset();
    Load_Palette((char *)"test.pal", dest_a);
    std::snprintf(buf, sizeof buf, "cpp Load_Palette count=%d size=%lu ptr=%p name=%s", CNC_LOADPAL_W32_TD_CallCount(), CNC_LOADPAL_W32_TD_LastSize(), CNC_LOADPAL_W32_TD_LastPtr(), CNC_LOADPAL_W32_TD_LastName());
    CHECK(CNC_LOADPAL_W32_TD_CallCount() == 1 && CNC_LOADPAL_W32_TD_LastSize() == 768 && CNC_LOADPAL_W32_TD_LastPtr() == dest_a && std::strcmp(CNC_LOADPAL_W32_TD_LastName(), "test.pal") == 0, buf);
    Load_Palette((char *)"two.pal", dest_b);
    CHECK(CNC_LOADPAL_W32_TD_CallCount() == 2 && CNC_LOADPAL_W32_TD_LastSize() == 768 && CNC_LOADPAL_W32_TD_LastPtr() == dest_b && std::strcmp(CNC_LOADPAL_W32_TD_LastName(), "two.pal") == 0, "cpp second call overwrites recorder");

    cnc_loadpal_w32_td_reset();
    cnc_loadpal_w32_td_load_palette((char *)"test.pal", dest_a);
    std::snprintf(buf, sizeof buf, "rs Load_Palette count=%d size=%lu ptr=%p name=%s", cnc_loadpal_w32_td_call_count(), cnc_loadpal_w32_td_last_size(), cnc_loadpal_w32_td_last_ptr(), cnc_loadpal_w32_td_last_name());
    CHECK(cnc_loadpal_w32_td_call_count() == 1 && cnc_loadpal_w32_td_last_size() == 768 && cnc_loadpal_w32_td_last_ptr() == dest_a && std::strcmp(cnc_loadpal_w32_td_last_name(), "test.pal") == 0, buf);
    cnc_loadpal_w32_td_load_palette((char *)"two.pal", dest_b);
    CHECK(cnc_loadpal_w32_td_call_count() == 2 && cnc_loadpal_w32_td_last_size() == 768 && cnc_loadpal_w32_td_last_ptr() == dest_b && std::strcmp(cnc_loadpal_w32_td_last_name(), "two.pal") == 0, "rs second call overwrites recorder");
    std::printf("loadpal_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
