// Differential test: TIBERIANDAWN/WIN32LIB/WINHIDE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/winhide_w32_td -isystem cpp/win32shim \
//   cpp/harness/winhide_w32_td_diff.cpp cpp/extracted/winhide_w32_td/winhide.cpp \
//   cpp/extracted/winhide_w32_td/winhidestub.cpp \
//   rust/target/release/libcnc_winhide_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_winhide_w32_td_diff
#include <cstdio>
#include "winhide_w32_td.h"
extern "C" {
void cnc_winhide_w32_td_window_hide_mouse(int);
void cnc_winhide_w32_td_window_show_mouse(void);
void cnc_winhide_w32_td_reset(void);
void cnc_winhide_w32_td_set_cell(int, int, int);
int cnc_winhide_w32_td_get_cell(int, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    // C++ side.
    CNC_WINHIDE_W32_TD_Reset();
    CHECK(CNC_WINHIDE_W32_TD_GetCell(3, WINDOWX) == 0 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWHEIGHT) == 0, "cpp defaults zeroed");
    CNC_WINHIDE_W32_TD_SetCell(3, WINDOWX, 2);
    CNC_WINHIDE_W32_TD_SetCell(3, WINDOWY, 5);
    CNC_WINHIDE_W32_TD_SetCell(3, WINDOWWIDTH, 10);
    CNC_WINHIDE_W32_TD_SetCell(3, WINDOWHEIGHT, 7);
    CNC_WINHIDE_W32_TD_SetCell(3, WINDOWFCOL, 9);
    Window_Hide_Mouse(3);
    Window_Show_Mouse();
    CHECK(CNC_WINHIDE_W32_TD_GetCell(3, WINDOWX) == 2 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWY) == 5 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWWIDTH) == 10 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWHEIGHT) == 7 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWFCOL) == 9, "cpp hide/show leave WindowList unchanged");
    Window_Hide_Mouse(0);
    CHECK(CNC_WINHIDE_W32_TD_GetCell(0, WINDOWX) == 0 && CNC_WINHIDE_W32_TD_GetCell(3, WINDOWX) == 2, "cpp hide window 0 no-op");

    // Rust side, same sequence.
    cnc_winhide_w32_td_reset();
    CHECK(cnc_winhide_w32_td_get_cell(3, WINDOWX) == 0 && cnc_winhide_w32_td_get_cell(3, WINDOWHEIGHT) == 0, "rs defaults zeroed");
    cnc_winhide_w32_td_set_cell(3, WINDOWX, 2);
    cnc_winhide_w32_td_set_cell(3, WINDOWY, 5);
    cnc_winhide_w32_td_set_cell(3, WINDOWWIDTH, 10);
    cnc_winhide_w32_td_set_cell(3, WINDOWHEIGHT, 7);
    cnc_winhide_w32_td_set_cell(3, WINDOWFCOL, 9);
    cnc_winhide_w32_td_window_hide_mouse(3);
    cnc_winhide_w32_td_window_show_mouse();
    CHECK(cnc_winhide_w32_td_get_cell(3, WINDOWX) == 2 && cnc_winhide_w32_td_get_cell(3, WINDOWY) == 5 && cnc_winhide_w32_td_get_cell(3, WINDOWWIDTH) == 10 && cnc_winhide_w32_td_get_cell(3, WINDOWHEIGHT) == 7 && cnc_winhide_w32_td_get_cell(3, WINDOWFCOL) == 9, "rs hide/show leave WindowList unchanged");
    cnc_winhide_w32_td_window_hide_mouse(0);
    CHECK(cnc_winhide_w32_td_get_cell(0, WINDOWX) == 0 && cnc_winhide_w32_td_get_cell(3, WINDOWX) == 2, "rs hide window 0 no-op");
    cnc_winhide_w32_td_reset();
    CHECK(cnc_winhide_w32_td_get_cell(3, WINDOWX) == 0, "rs reset zeroes");
    std::printf("winhide_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
