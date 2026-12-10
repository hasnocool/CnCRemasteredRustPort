// Differential test: TIBERIANDAWN/WIN32LIB/WINDOWS.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/windows_w32_td -isystem cpp/win32shim \
//   cpp/harness/windows_w32_td_diff.cpp cpp/extracted/windows_w32_td/windows.cpp \
//   cpp/extracted/windows_w32_td/windowsstub.cpp \
//   rust/target/release/libcnc_windows_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_windows_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "windows_w32_td.h"
extern "C" {
void cnc_windows_w32_td_window_print_text(char const *);
void cnc_windows_w32_td_window_print_int(int);
void cnc_windows_w32_td_window_print_str(char const *);
void cnc_windows_w32_td_window_int_print(int);
void cnc_windows_w32_td_standard_more_prompt(char const *, int, int, int);
void cnc_windows_w32_td_set_more_prompt(char const *, int, int, int);
void cnc_windows_w32_td_set_more_on(void);
void cnc_windows_w32_td_set_more_off(void);
int cnc_windows_w32_td_change_window(int);
int cnc_windows_w32_td_change_new_window(int);
void cnc_windows_w32_td_new_window(void);
void *cnc_windows_w32_td_new_viewport(void);
void cnc_windows_w32_td_window_list_set(unsigned long, unsigned long, int);
int cnc_windows_w32_td_window_list_get(unsigned long, unsigned long);
unsigned int cnc_windows_w32_td_win_x(void);
unsigned int cnc_windows_w32_td_win_y(void);
unsigned int cnc_windows_w32_td_win_w(void);
unsigned int cnc_windows_w32_td_win_h(void);
unsigned int cnc_windows_w32_td_win_cx(void);
unsigned int cnc_windows_w32_td_win_cy(void);
unsigned int cnc_windows_w32_td_win_c(void);
unsigned int cnc_windows_w32_td_win_b(void);
int cnc_windows_w32_td_window_columns(void);
int cnc_windows_w32_td_window_lines(void);
int cnc_windows_w32_td_window_width(void);
int cnc_windows_w32_td_more_on(void);
void cnc_windows_w32_td_reset(void);
void cnc_windows_w32_td_set_width_block(void *);
void cnc_windows_w32_td_set_spacing_x(int);
void cnc_windows_w32_td_set_spacing_y(int);
void cnc_windows_w32_td_set_logic_page(void *);
int cnc_windows_w32_td_print_calls(void);
void cnc_windows_w32_td_print_last_text(char *, int);
int cnc_windows_w32_td_print_last_x(void);
int cnc_windows_w32_td_print_last_y(void);
int cnc_windows_w32_td_print_last_f(void);
int cnc_windows_w32_td_print_last_b(void);
int cnc_windows_w32_td_fill_calls(void);
int cnc_windows_w32_td_fill_last_x1(void);
int cnc_windows_w32_td_fill_last_y1(void);
int cnc_windows_w32_td_fill_last_x2(void);
int cnc_windows_w32_td_fill_last_y2(void);
int cnc_windows_w32_td_fill_last_color(void);
int cnc_windows_w32_td_blit_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static unsigned char widths[256];
static char last_text[512];
static const char *rs_last_text(void) {
    cnc_windows_w32_td_print_last_text(last_text, sizeof last_text);
    return last_text;
}
static void setup_cpp(void) {
    CNC_WINDOWS_W32_TD_Reset();
    CNC_WINDOWS_W32_TD_SetWidthBlock(widths);
    static GraphicViewPortClass vp;
    CNC_WINDOWS_W32_TD_SetLogicPage(&vp);
    Set_More_On();
    int w0[9] = {0, 0, 40, 25, 15, 0, 0, 0, 0};
    int w1[9] = {5, 10, 20, 16, 7, 3, 0, 0, 0};
    for (int i = 0; i < 9; i++) { WindowList[0][i] = w0[i]; WindowList[1][i] = w1[i]; }
    Change_Window(0);
}
static void setup_rs(void) {
    cnc_windows_w32_td_reset();
    cnc_windows_w32_td_set_width_block(widths);
    void *vp = cnc_windows_w32_td_new_viewport();
    cnc_windows_w32_td_set_logic_page(vp);
    cnc_windows_w32_td_set_more_on();
    int w0[9] = {0, 0, 40, 25, 15, 0, 0, 0, 0};
    int w1[9] = {5, 10, 20, 16, 7, 3, 0, 0, 0};
    for (int i = 0; i < 9; i++) { cnc_windows_w32_td_window_list_set(0, i, w0[i]); cnc_windows_w32_td_window_list_set(1, i, w1[i]); }
    cnc_windows_w32_td_change_window(0);
}
int main() {
    char buf[640];
    for (int i = 0; i < 256; i++) widths[i] = (unsigned char)((i % 13) + 1);

    // Change_Window globals both sides.
    setup_cpp();
    int cpp_old0 = Change_Window(0);
    int cpp_cols = WindowColumns, cpp_lines = WindowLines, cpp_ww = WindowWidth;
    unsigned int cpp_x = WinX, cpp_y = WinY, cpp_w = WinW, cpp_h = WinH, cpp_c = WinC, cpp_b = WinB;
    int cpp_old1 = Change_Window(1);
    setup_rs();
    int rs_old0 = cnc_windows_w32_td_change_window(0);
    int rs_cols = cnc_windows_w32_td_window_columns(), rs_lines = cnc_windows_w32_td_window_lines(), rs_ww = cnc_windows_w32_td_window_width();
    unsigned int rs_x = cnc_windows_w32_td_win_x(), rs_y = cnc_windows_w32_td_win_y(), rs_w = cnc_windows_w32_td_win_w(), rs_h = cnc_windows_w32_td_win_h(), rs_c = cnc_windows_w32_td_win_c(), rs_b = cnc_windows_w32_td_win_b();
    int rs_old1 = cnc_windows_w32_td_change_window(1);
    std::snprintf(buf, sizeof buf, "change cpp(old=%d,%d cols=%d lines=%d ww=%d x=%u y=%u w=%u h=%u c=%u b=%u) rs(old=%d,%d cols=%d lines=%d ww=%d x=%u y=%u w=%u h=%u c=%u b=%u)", cpp_old0, cpp_old1, cpp_cols, cpp_lines, cpp_ww, cpp_x, cpp_y, cpp_w, cpp_h, cpp_c, cpp_b, rs_old0, rs_old1, rs_cols, rs_lines, rs_ww, rs_x, rs_y, rs_w, rs_h, rs_c, rs_b);
    // Note: x/y/w/h/c/b snapshot above was taken after Change_Window(0) on
    // the cpp side but after Change_Window(1) values overwritten below;
    // re-derive expectations from window 0 values instead.
    CHECK(cpp_old0 == 0 && rs_old0 == 0 && cpp_old1 == 0 && rs_old1 == 0, buf);
    CHECK(cpp_cols == 40 && rs_cols == 40 && cpp_lines == 3 && rs_lines == 3 && cpp_ww == 320 && rs_ww == 320, buf);
    CHECK(WinX == 5 && cnc_windows_w32_td_win_x() == 5 && WinY == 10 && cnc_windows_w32_td_win_y() == 10 && WinW == 20 && cnc_windows_w32_td_win_w() == 20 && WinH == 16 && cnc_windows_w32_td_win_h() == 16 && WinC == 7 && cnc_windows_w32_td_win_c() == 7 && WinB == 3 && cnc_windows_w32_td_win_b() == 3, "window1 globals both");

    // New_Window both sides.
    setup_cpp();
    New_Window();
    int cpp_fill = CNC_WINDOWS_W32_TD_FillCalls();
    int cpp_fx1 = CNC_WINDOWS_W32_TD_FillLastX1(), cpp_fy1 = CNC_WINDOWS_W32_TD_FillLastY1(), cpp_fx2 = CNC_WINDOWS_W32_TD_FillLastX2(), cpp_fy2 = CNC_WINDOWS_W32_TD_FillLastY2(), cpp_fc = CNC_WINDOWS_W32_TD_FillLastColor();
    setup_rs();
    cnc_windows_w32_td_new_window();
    std::snprintf(buf, sizeof buf, "new_window cpp(fill=%d,%d,%d,%d,%d,%d) rs(fill=%d,%d,%d,%d,%d,%d)", cpp_fill, cpp_fx1, cpp_fy1, cpp_fx2, cpp_fy2, cpp_fc, cnc_windows_w32_td_fill_calls(), cnc_windows_w32_td_fill_last_x1(), cnc_windows_w32_td_fill_last_y1(), cnc_windows_w32_td_fill_last_x2(), cnc_windows_w32_td_fill_last_y2(), cnc_windows_w32_td_fill_last_color());
    CHECK(cpp_fill == 1 && cpp_fx1 == 0 && cpp_fy1 == 0 && cpp_fx2 == 319 && cpp_fy2 == 24 && cpp_fc == 0, buf);
    CHECK(cnc_windows_w32_td_fill_calls() == 1 && cnc_windows_w32_td_fill_last_x1() == 0 && cnc_windows_w32_td_fill_last_y1() == 0 && cnc_windows_w32_td_fill_last_x2() == 319 && cnc_windows_w32_td_fill_last_y2() == 24 && cnc_windows_w32_td_fill_last_color() == 0, buf);
    CHECK(WinCx == 0 && WinCy == 0 && cnc_windows_w32_td_win_cx() == 0 && cnc_windows_w32_td_win_cy() == 0, "new_window homes both");

    // Plain print both sides.
    setup_cpp();
    Window_Print("hi");
    int cpp_pc = CNC_WINDOWS_W32_TD_PrintCalls();
    char cpp_text[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_text, sizeof cpp_text);
    int cpp_px = CNC_WINDOWS_W32_TD_PrintLastX(), cpp_py = CNC_WINDOWS_W32_TD_PrintLastY(), cpp_pf = CNC_WINDOWS_W32_TD_PrintLastF(), cpp_pb = CNC_WINDOWS_W32_TD_PrintLastB();
    unsigned int cpp_cx = WinCx;
    setup_rs();
    cnc_windows_w32_td_window_print_text("hi");
    std::snprintf(buf, sizeof buf, "hi cpp(calls=%d text='%s' at=%d,%d,%d,%d cx=%u) rs(calls=%d text='%s' at=%d,%d,%d,%d cx=%u)", cpp_pc, cpp_text, cpp_px, cpp_py, cpp_pf, cpp_pb, cpp_cx, cnc_windows_w32_td_print_calls(), rs_last_text(), cnc_windows_w32_td_print_last_x(), cnc_windows_w32_td_print_last_y(), cnc_windows_w32_td_print_last_f(), cnc_windows_w32_td_print_last_b(), cnc_windows_w32_td_win_cx());
    CHECK(cpp_pc == 1 && std::strcmp(cpp_text, "hi") == 0 && cpp_px == 0 && cpp_py == 0 && cpp_pf == 15 && cpp_pb == 0 && cpp_cx == 3, buf);
    CHECK(cnc_windows_w32_td_print_calls() == 1 && std::strcmp(rs_last_text(), "hi") == 0 && cnc_windows_w32_td_print_last_x() == 0 && cnc_windows_w32_td_print_last_y() == 0 && cnc_windows_w32_td_print_last_f() == 15 && cnc_windows_w32_td_print_last_b() == 0 && cnc_windows_w32_td_win_cx() == 3, buf);
    CHECK(WindowList[0][WINDOWCURSORX] == 3 && cnc_windows_w32_td_window_list_get(0, 6) == 3, "cursorx recorded both");

    // %d / %s / int print both sides.
    setup_cpp();
    Window_Print("%d", 42);
    char cpp_t1[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_t1, sizeof cpp_t1);
    Window_Int_Print(-7);
    char cpp_t2[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_t2, sizeof cpp_t2);
    Window_Print("%s", "hello");
    char cpp_t3[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_t3, sizeof cpp_t3);
    setup_rs();
    cnc_windows_w32_td_window_print_int(42);
    char rs_t1[512];
    cnc_windows_w32_td_print_last_text(rs_t1, sizeof rs_t1);
    cnc_windows_w32_td_window_int_print(-7);
    char rs_t2[512];
    cnc_windows_w32_td_print_last_text(rs_t2, sizeof rs_t2);
    cnc_windows_w32_td_window_print_str("hello");
    char rs_t3[512];
    cnc_windows_w32_td_print_last_text(rs_t3, sizeof rs_t3);
    std::snprintf(buf, sizeof buf, "subst cpp(%s,%s,%s) rs(%s,%s,%s)", cpp_t1, cpp_t2, cpp_t3, rs_t1, rs_t2, rs_t3);
    CHECK(std::strcmp(cpp_t1, "42") == 0 && std::strcmp(rs_t1, "42") == 0 && std::strcmp(cpp_t2, "-7") == 0 && std::strcmp(rs_t2, "-7") == 0 && std::strcmp(cpp_t3, "hello") == 0 && std::strcmp(rs_t3, "hello") == 0, buf);

    // Wrap with wide spacing both sides (uniform width-1 block: char=101px).
    static unsigned char widths1[256];
    std::memset(widths1, 1, sizeof widths1);
    setup_cpp();
    CNC_WINDOWS_W32_TD_SetWidthBlock(widths1);
    CNC_WINDOWS_W32_TD_SetFontXSpacing(100);
    Change_Window(0);
    Window_Print("aaaa");
    int cpp_wpc = CNC_WINDOWS_W32_TD_PrintCalls();
    char cpp_wt[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_wt, sizeof cpp_wt);
    int cpp_wy = CNC_WINDOWS_W32_TD_PrintLastY();
    unsigned int cpp_wcx = WinCx, cpp_wcy = WinCy;
    setup_rs();
    cnc_windows_w32_td_set_width_block(widths1);
    cnc_windows_w32_td_set_spacing_x(100);
    cnc_windows_w32_td_change_window(0);
    cnc_windows_w32_td_window_print_text("aaaa");
    std::snprintf(buf, sizeof buf, "wrap cpp(calls=%d last='%s' y=%d cx=%u cy=%u) rs(calls=%d last='%s' y=%d cx=%u cy=%u)", cpp_wpc, cpp_wt, cpp_wy, cpp_wcx, cpp_wcy, cnc_windows_w32_td_print_calls(), rs_last_text(), cnc_windows_w32_td_print_last_y(), cnc_windows_w32_td_win_cx(), cnc_windows_w32_td_win_cy());
    CHECK(cpp_wpc == 2 && std::strcmp(cpp_wt, "a") == 0 && cpp_wy == 8 && cpp_wcx == 101 && cpp_wcy == 1, buf);
    CHECK(cnc_windows_w32_td_print_calls() == 2 && std::strcmp(rs_last_text(), "a") == 0 && cnc_windows_w32_td_print_last_y() == 8 && cnc_windows_w32_td_win_cx() == 101 && cnc_windows_w32_td_win_cy() == 1, buf);

    // KA_SETX + dead KA_RETURN + KA_FORMFEED both sides.
    unsigned char setx_src[5] = {'a', 25, 5, 'b', 0};
    setup_cpp();
    Window_Print((char *)setx_src);
    int cpp_sx_calls = CNC_WINDOWS_W32_TD_PrintCalls();
    int cpp_sx_x = CNC_WINDOWS_W32_TD_PrintLastX();
    setup_rs();
    cnc_windows_w32_td_window_print_text((char *)setx_src);
    std::snprintf(buf, sizeof buf, "setx cpp(calls=%d lastx=%d) rs(calls=%d lastx=%d)", cpp_sx_calls, cpp_sx_x, cnc_windows_w32_td_print_calls(), cnc_windows_w32_td_print_last_x());
    CHECK(cpp_sx_calls == 2 && cpp_sx_x == 40 && cnc_windows_w32_td_print_calls() == 2 && cnc_windows_w32_td_print_last_x() == 40, buf);

    unsigned char ret_src[4] = {'a', '\r', 'b', 0};
    setup_cpp();
    Window_Print((char *)ret_src);
    char cpp_rt[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_rt, sizeof cpp_rt);
    setup_rs();
    cnc_windows_w32_td_window_print_text((char *)ret_src);
    std::snprintf(buf, sizeof buf, "dead-return cpp(calls=%d bytes=%02x %02x %02x) rs(calls=%d)", CNC_WINDOWS_W32_TD_PrintCalls(), (unsigned char)cpp_rt[0], (unsigned char)cpp_rt[1], (unsigned char)cpp_rt[2], cnc_windows_w32_td_print_calls());
    CHECK(CNC_WINDOWS_W32_TD_PrintCalls() == 1 && (unsigned char)cpp_rt[0] == 'a' && (unsigned char)cpp_rt[1] == '\r' && (unsigned char)cpp_rt[2] == 'b', buf);
    CHECK(cnc_windows_w32_td_print_calls() == 1 && std::memcmp(rs_last_text(), cpp_rt, 4) == 0, buf);

    unsigned char ff_src[4] = {'a', 12, 'b', 0};
    setup_cpp();
    Window_Print((char *)ff_src);
    int cpp_ff_fill = CNC_WINDOWS_W32_TD_FillCalls();
    char cpp_fft[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_fft, sizeof cpp_fft);
    setup_rs();
    cnc_windows_w32_td_window_print_text((char *)ff_src);
    std::snprintf(buf, sizeof buf, "formfeed cpp(fill=%d text='%s') rs(fill=%d text='%s')", cpp_ff_fill, cpp_fft, cnc_windows_w32_td_fill_calls(), rs_last_text());
    CHECK(cpp_ff_fill == 1 && std::strcmp(cpp_fft, "ab") == 0 && cnc_windows_w32_td_fill_calls() == 1 && std::strcmp(rs_last_text(), "ab") == 0, buf);

    // Standard_More_Prompt geometry both sides.
    setup_cpp();
    WindowList[0][WINDOWCURSORY] = 2;
    Change_Window(0);
    Standard_More_Prompt("--More--", 7, 0, 0);
    int cpp_mx = CNC_WINDOWS_W32_TD_PrintLastX(), cpp_my = CNC_WINDOWS_W32_TD_PrintLastY(), cpp_mf = CNC_WINDOWS_W32_TD_PrintLastF(), cpp_mb = CNC_WINDOWS_W32_TD_PrintLastB();
    int cpp_mfx1 = CNC_WINDOWS_W32_TD_FillLastX1(), cpp_mfy1 = CNC_WINDOWS_W32_TD_FillLastY1(), cpp_mfx2 = CNC_WINDOWS_W32_TD_FillLastX2(), cpp_mfy2 = CNC_WINDOWS_W32_TD_FillLastY2(), cpp_fc2 = CNC_WINDOWS_W32_TD_FillLastColor();
    setup_rs();
    cnc_windows_w32_td_window_list_set(0, 7, 2);
    cnc_windows_w32_td_change_window(0);
    cnc_windows_w32_td_standard_more_prompt("--More--", 7, 0, 0);
    std::snprintf(buf, sizeof buf, "more cpp(print=%d,%d,%d,%d fill=%d,%d,%d,%d,%d) rs(print=%d,%d,%d,%d fill=%d,%d,%d,%d,%d)", cpp_mx, cpp_my, cpp_mf, cpp_mb, cpp_mfx1, cpp_mfy1, cpp_mfx2, cpp_mfy2, cpp_fc2, cnc_windows_w32_td_print_last_x(), cnc_windows_w32_td_print_last_y(), cnc_windows_w32_td_print_last_f(), cnc_windows_w32_td_print_last_b(), cnc_windows_w32_td_fill_last_x1(), cnc_windows_w32_td_fill_last_y1(), cnc_windows_w32_td_fill_last_x2(), cnc_windows_w32_td_fill_last_y2(), cnc_windows_w32_td_fill_last_color());
    CHECK(cpp_mx == 272 && cpp_my == 8 && cpp_mf == 0 && cpp_mb == 15 && cpp_mfx1 == 272 && cpp_mfy1 == 8 && cpp_mfx2 == 319 && cpp_mfy2 == 15 && cpp_fc2 == 0, buf);
    CHECK(cnc_windows_w32_td_print_last_x() == 272 && cnc_windows_w32_td_print_last_y() == 8 && cnc_windows_w32_td_print_last_f() == 0 && cnc_windows_w32_td_print_last_b() == 15 && cnc_windows_w32_td_fill_last_x1() == 272 && cnc_windows_w32_td_fill_last_y1() == 8 && cnc_windows_w32_td_fill_last_x2() == 319 && cnc_windows_w32_td_fill_last_y2() == 15 && cnc_windows_w32_td_fill_last_color() == 0, buf);

    // KA_MORE through Window_Print both sides.
    unsigned char more_src[4] = {'a', 1, 'b', 0};
    setup_cpp();
    Window_Print((char *)more_src);
    int cpp_mc = CNC_WINDOWS_W32_TD_PrintCalls();
    char cpp_mt[512];
    CNC_WINDOWS_W32_TD_PrintLastText(cpp_mt, sizeof cpp_mt);
    setup_rs();
    cnc_windows_w32_td_window_print_text((char *)more_src);
    std::snprintf(buf, sizeof buf, "KA_MORE cpp(calls=%d last='%s' fill=%d) rs(calls=%d last='%s' fill=%d)", cpp_mc, cpp_mt, CNC_WINDOWS_W32_TD_FillCalls(), cnc_windows_w32_td_print_calls(), rs_last_text(), cnc_windows_w32_td_fill_calls());
    CHECK(cpp_mc == 3 && std::strcmp(cpp_mt, "b") == 0 && cnc_windows_w32_td_print_calls() == 3 && std::strcmp(rs_last_text(), "b") == 0, buf);

    // Set_More_Prompt reset/custom both sides (TXT_MoreText observable via KA_MORE text is covered by geometry test; check globals cpp-side + rs via more prompt call).
    setup_cpp();
    Set_More_Prompt(">>", 3, 9, 8);
    CHECK(std::strcmp(TXT_MoreText, ">>") == 0, "cpp Set_More_Prompt custom text");
    Set_More_Prompt(nullptr, 0, 0, 0);
    CHECK(std::strcmp(TXT_MoreText, "<MORE>") == 0, "cpp Set_More_Prompt reset text");
    setup_rs();
    cnc_windows_w32_td_set_more_prompt(">>", 3, 9, 8);
    unsigned char msrc[4] = {'a', 1, 'b', 0};
    cnc_windows_w32_td_window_print_text((char *)msrc);
    std::snprintf(buf, sizeof buf, "rs custom more prompt sequence calls=%d (prompt text is middle print, last is b)", cnc_windows_w32_td_print_calls());
    CHECK(cnc_windows_w32_td_print_calls() == 3 && std::strcmp(rs_last_text(), "b") == 0, buf);
    std::printf("windows_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
