// Differential test: TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/drawrect_w32_td -isystem cpp/win32shim \
//   cpp/harness/drawrect_w32_td_diff.cpp cpp/extracted/drawrect_w32_td/drawrect.cpp \
//   cpp/extracted/drawrect_w32_td/drawrectstub.cpp \
//   rust/target/release/libcnc_drawrect_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_drawrect_w32_td_diff
#include <cstdio>
#include "drawrect.h"
extern "C" {
void *cnc_drawrect_w32_td_new(void);
void cnc_drawrect_w32_td_draw_rect(void *, int, int, int, int, unsigned char);
void cnc_drawrect_w32_td_reset(void);
int cnc_drawrect_w32_td_lock_count(void);
int cnc_drawrect_w32_td_unlock_count(void);
int cnc_drawrect_w32_td_line_count(void);
void cnc_drawrect_w32_td_line_get(int, int *, int *, int *, int *, int *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void check_lines(const char *tag, int lockc, int unlockc, int linec,
                        void (*get)(int,int*,int*,int*,int*,int*),
                        const int expected[][5], int n) {
    char buf[256];
    std::snprintf(buf, sizeof buf, "%s lock=%d unlock=%d lines=%d", tag, lockc, unlockc, linec);
    CHECK(lockc == 1 && unlockc == 1 && linec == n, buf);
    for (int i = 0; i < n; i++) {
        int sx=0, sy=0, dx=0, dy=0, c=0;
        get(i, &sx, &sy, &dx, &dy, &c);
        std::snprintf(buf, sizeof buf, "%s line%d got=(%d,%d,%d,%d,%d) want=(%d,%d,%d,%d,%d)", tag, i, sx, sy, dx, dy, c, expected[i][0], expected[i][1], expected[i][2], expected[i][3], expected[i][4]);
        CHECK(sx==expected[i][0] && sy==expected[i][1] && dx==expected[i][2] && dy==expected[i][3] && c==expected[i][4], buf);
    }
}
int main() {
    static const int expected[4][5] = {{1,2,5,2,7},{1,9,5,9,7},{1,2,1,9,7},{5,2,5,9,7}};
    GraphicViewPortClass vp;
    CNC_DRAWRECT_W32_TD_Reset();
    vp.Draw_Rect(1, 2, 5, 9, 7);
    check_lines("cpp", CNC_DRAWRECT_W32_TD_LockCount(), CNC_DRAWRECT_W32_TD_UnlockCount(), CNC_DRAWRECT_W32_TD_LineCount(), CNC_DRAWRECT_W32_TD_LineGet, expected, 4);

    cnc_drawrect_w32_td_reset();
    void *rvp = cnc_drawrect_w32_td_new();
    cnc_drawrect_w32_td_draw_rect(rvp, 1, 2, 5, 9, 7);
    check_lines("rs", cnc_drawrect_w32_td_lock_count(), cnc_drawrect_w32_td_unlock_count(), cnc_drawrect_w32_td_line_count(), cnc_drawrect_w32_td_line_get, expected, 4);
    std::printf("drawrect_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
