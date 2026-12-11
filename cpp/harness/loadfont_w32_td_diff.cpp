// Differential test: TIBERIANDAWN/WIN32LIB/LOADFONT.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/loadfont_w32_td -isystem cpp/win32shim \
//   cpp/harness/loadfont_w32_td_diff.cpp cpp/extracted/loadfont_w32_td/loadfont.cpp \
//   cpp/extracted/loadfont_w32_td/loadfontstub.cpp \
//   rust/target/release/libcnc_loadfont_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_loadfont_w32_td_diff
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include "loadfont_w32_td.h"
extern "C" {
void *cnc_loadfont_w32_td_load_font(char const *);
void cnc_loadfont_w32_td_reset(void);
int cnc_loadfont_w32_td_font_x_spacing(void);
int cnc_loadfont_w32_td_font_y_spacing(void);
void *cnc_loadfont_w32_td_font_ptr(void);
int cnc_loadfont_w32_td_font_width(void);
int cnc_loadfont_w32_td_font_height(void);
char *cnc_loadfont_w32_td_width_block_ptr(void);
int cnc_loadfont_w32_td_open_calls(void);
int cnc_loadfont_w32_td_close_calls(void);
int cnc_loadfont_w32_td_alloc_calls(void);
unsigned long cnc_loadfont_w32_td_last_alloc_size(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void make_font(const char *path, int size, int byte2, int byte3, int total) {
    unsigned char buf[64];
    std::memset(buf, 0xAB, sizeof buf);
    *(unsigned short *)buf = (unsigned short)size;
    if (total > 2) buf[2] = (unsigned char)byte2;
    if (total > 3) buf[3] = (unsigned char)byte3;
    FILE *f = std::fopen(path, "wb");
    std::fwrite(buf, 1, total, f);
    std::fclose(f);
}
static int bytes_eq(void *p, const char *path, int n) {
    unsigned char buf[64];
    FILE *f = std::fopen(path, "rb");
    int got = (int)std::fread(buf, 1, n, f);
    std::fclose(f);
    return (got == n && std::memcmp(p, buf, n) == 0);
}
int main() {
    char valid[256], invalid[256], shortf[256], missing[256];
    std::snprintf(valid, sizeof valid, "/tmp/cnc_loadfont_w32_td_valid.font");
    std::snprintf(invalid, sizeof invalid, "/tmp/cnc_loadfont_w32_td_invalid.font");
    std::snprintf(shortf, sizeof shortf, "/tmp/cnc_loadfont_w32_td_short.font");
    std::snprintf(missing, sizeof missing, "/tmp/cnc_loadfont_w32_td_missing.font");
    make_font(valid, 16, 0, 5, 16);
    make_font(invalid, 16, 0, 4, 16);
    make_font(shortf, 16, 0, 5, 1);
    std::remove(missing);

    // C++ side.
    CNC_LOADFONT_W32_TD_Reset();
    CHECK(CNC_LOADFONT_W32_TD_GetFontXSpacing() == 0 && CNC_LOADFONT_W32_TD_GetFontYSpacing() == 0 && CNC_LOADFONT_W32_TD_GetFontPtr() == nullptr && CNC_LOADFONT_W32_TD_GetFontWidth() == 8 && CNC_LOADFONT_W32_TD_GetFontHeight() == 8 && CNC_LOADFONT_W32_TD_GetWidthBlockPtr() == nullptr, "cpp defaults");
    void *cpp_p = Load_Font(valid);
    CHECK(cpp_p != nullptr && bytes_eq(cpp_p, valid, 16), "cpp valid font bytes verbatim");
    CHECK(CNC_LOADFONT_W32_TD_OpenCalls() == 1 && CNC_LOADFONT_W32_TD_CloseCalls() == 1 && CNC_LOADFONT_W32_TD_AllocCalls() == 1 && CNC_LOADFONT_W32_TD_LastAllocSize() == 16, "cpp valid counters");
    std::free(cpp_p);
    CHECK(Load_Font(invalid) == nullptr, "cpp invalid font NULL");
    CHECK(CNC_LOADFONT_W32_TD_OpenCalls() == 2 && CNC_LOADFONT_W32_TD_CloseCalls() == 2 && CNC_LOADFONT_W32_TD_AllocCalls() == 2, "cpp invalid counters");
    CHECK(Load_Font(shortf) == nullptr, "cpp short file NULL");
    CHECK(CNC_LOADFONT_W32_TD_OpenCalls() == 3 && CNC_LOADFONT_W32_TD_CloseCalls() == 2 && CNC_LOADFONT_W32_TD_AllocCalls() == 2, "cpp short file no close (original leak)");
    void *cpp_err = Load_Font(missing);
    CHECK(cpp_err != nullptr && CNC_LOADFONT_W32_TD_OpenCalls() == 4 && CNC_LOADFONT_W32_TD_CloseCalls() == 2 && CNC_LOADFONT_W32_TD_AllocCalls() == 2, "cpp missing returns errno ptr");

    // Rust side, same sequence.
    cnc_loadfont_w32_td_reset();
    CHECK(cnc_loadfont_w32_td_font_x_spacing() == 0 && cnc_loadfont_w32_td_font_y_spacing() == 0 && cnc_loadfont_w32_td_font_ptr() == nullptr && cnc_loadfont_w32_td_font_width() == 8 && cnc_loadfont_w32_td_font_height() == 8 && cnc_loadfont_w32_td_width_block_ptr() == nullptr, "rs defaults");
    void *rs_p = cnc_loadfont_w32_td_load_font(valid);
    CHECK(rs_p != nullptr && bytes_eq(rs_p, valid, 16), "rs valid font bytes verbatim");
    CHECK(cnc_loadfont_w32_td_open_calls() == 1 && cnc_loadfont_w32_td_close_calls() == 1 && cnc_loadfont_w32_td_alloc_calls() == 1 && cnc_loadfont_w32_td_last_alloc_size() == 16, "rs valid counters");
    std::free(rs_p);
    CHECK(cnc_loadfont_w32_td_load_font(invalid) == nullptr, "rs invalid font NULL");
    CHECK(cnc_loadfont_w32_td_open_calls() == 2 && cnc_loadfont_w32_td_close_calls() == 2 && cnc_loadfont_w32_td_alloc_calls() == 2, "rs invalid counters");
    CHECK(cnc_loadfont_w32_td_load_font(shortf) == nullptr, "rs short file NULL");
    CHECK(cnc_loadfont_w32_td_open_calls() == 3 && cnc_loadfont_w32_td_close_calls() == 2 && cnc_loadfont_w32_td_alloc_calls() == 2, "rs short file no close (original leak)");
    void *rs_err = cnc_loadfont_w32_td_load_font(missing);
    CHECK(rs_err != nullptr && rs_err == cpp_err && cnc_loadfont_w32_td_open_calls() == 4 && cnc_loadfont_w32_td_close_calls() == 2 && cnc_loadfont_w32_td_alloc_calls() == 2, "rs missing returns same errno ptr");
    std::printf("loadfont_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
