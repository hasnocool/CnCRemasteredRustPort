// Differential test: TIBERIANDAWN/WIN32LIB/FONT.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/font_w32_td -isystem cpp/win32shim \
//   cpp/harness/font_w32_td_diff.cpp cpp/extracted/font_w32_td/font.cpp \
//   cpp/extracted/font_w32_td/fontstub.cpp \
//   rust/target/release/libcnc_font_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_font_w32_td_diff
#include <cstdio>
#include <cstring>
#include "font_w32_td.h"
extern "C" {
int cnc_font_w32_td_char_pixel_width(char);
unsigned int cnc_font_w32_td_string_pixel_width(char const *);
void cnc_font_w32_td_get_next_text_print_xy(GraphicViewPortClass *, unsigned long, INT *, INT *);
void *cnc_font_w32_td_new_viewport(void);
void cnc_font_w32_td_viewport_set_width(void *, int);
void cnc_font_w32_td_viewport_set_xadd(void *, int);
void cnc_font_w32_td_viewport_set_offset(void *, long);
void cnc_font_w32_td_reset(void);
void cnc_font_w32_td_set_spacing(int);
void cnc_font_w32_td_set_width_block(void *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];
    static unsigned char widths[256];
    for (int i = 0; i < 256; i++) widths[i] = (unsigned char)((i % 13) + 1);

    CNC_FONT_W32_TD_Reset();
    CNC_FONT_W32_TD_SetWidthBlockPtr(widths);
    int cpp_a = Char_Pixel_Width('A');
    int cpp_ff = Char_Pixel_Width((char)-1);
    CNC_FONT_W32_TD_SetFontXSpacing(3);
    int cpp_a3 = Char_Pixel_Width('A');
    unsigned int cpp_s1 = String_Pixel_Width("AB\rCDEF");
    unsigned int cpp_snull = String_Pixel_Width(nullptr);

    cnc_font_w32_td_reset();
    cnc_font_w32_td_set_width_block(widths);
    int rs_a = cnc_font_w32_td_char_pixel_width('A');
    int rs_ff = cnc_font_w32_td_char_pixel_width((char)-1);
    cnc_font_w32_td_set_spacing(3);
    int rs_a3 = cnc_font_w32_td_char_pixel_width('A');
    unsigned int rs_s1 = cnc_font_w32_td_string_pixel_width("AB\rCDEF");
    unsigned int rs_snull = cnc_font_w32_td_string_pixel_width(nullptr);
    std::snprintf(buf, sizeof buf, "charw cpp(A=%d FF=%d A+3=%d) rs(A=%d FF=%d A+3=%d) str cpp=%u rs=%u null cpp=%u rs=%u", cpp_a, cpp_ff, cpp_a3, rs_a, rs_ff, rs_a3, cpp_s1, rs_s1, cpp_snull, rs_snull);
    CHECK(cpp_a == 1 && rs_a == 1 && cpp_ff == 9 && rs_ff == 9 && cpp_a3 == 4 && rs_a3 == 4, buf);
    CHECK(cpp_s1 == 30 && rs_s1 == 30 && cpp_snull == 0 && rs_snull == 0, buf); // spacing still 3: line2 = 6+7+8+9

    // WORD wrap both sides.
    static char longstr[401];
    std::memset(longstr, 'A', 400);
    longstr[400] = 0;
    CNC_FONT_W32_TD_SetFontXSpacing(200);
    unsigned int cpp_wrap = String_Pixel_Width(longstr);
    cnc_font_w32_td_set_spacing(200);
    unsigned int rs_wrap = cnc_font_w32_td_string_pixel_width(longstr);
    std::snprintf(buf, sizeof buf, "wrap cpp=%u rs=%u want=14864", cpp_wrap, rs_wrap);
    CHECK(cpp_wrap == 14864 && rs_wrap == 14864, buf);
    CNC_FONT_W32_TD_SetFontXSpacing(-5);
    unsigned int cpp_neg = String_Pixel_Width("A");
    cnc_font_w32_td_set_spacing(-5);
    unsigned int rs_neg = cnc_font_w32_td_string_pixel_width("A");
    std::snprintf(buf, sizeof buf, "neg cpp=%u rs=%u want=65532", cpp_neg, rs_neg);
    CHECK(cpp_neg == 65532 && rs_neg == 65532, buf);

    // Get_Next_Text_Print_XY both sides.
    GraphicViewPortClass cpp_vp;
    cpp_vp.Width = 320;
    cpp_vp.XAdd = 16;
    cpp_vp.Offset = 1000;
    void *rs_vp = cnc_font_w32_td_new_viewport();
    cnc_font_w32_td_viewport_set_width(rs_vp, 320);
    cnc_font_w32_td_viewport_set_xadd(rs_vp, 16);
    cnc_font_w32_td_viewport_set_offset(rs_vp, 1000);
    static const unsigned long offs[] = {0, 1000, 1341, 1000 + 336 * 2};
    static const int want[][2] = {{0, 0}, {0, 0}, {5, 1}, {0, 2}};
    for (int i = 0; i < 4; i++) {
        INT cx = -7, cy = -7, rx = -7, ry = -7;
        Get_Next_Text_Print_XY(cpp_vp, offs[i], &cx, &cy);
        cnc_font_w32_td_get_next_text_print_xy((GraphicViewPortClass *)rs_vp, offs[i], &rx, &ry);
        std::snprintf(buf, sizeof buf, "XY off=%lu cpp=(%d,%d) rs=(%d,%d) want=(%d,%d)", offs[i], (int)cx, (int)cy, (int)rx, (int)ry, want[i][0], want[i][1]);
        CHECK(cx == want[i][0] && cy == want[i][1] && rx == cx && ry == cy, buf);
    }
    std::printf("font_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
