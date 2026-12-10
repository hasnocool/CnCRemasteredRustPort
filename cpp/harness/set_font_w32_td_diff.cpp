// Differential test: TIBERIANDAWN/WIN32LIB/SET_FONT.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/set_font_w32_td -isystem cpp/win32shim \
//   cpp/harness/set_font_w32_td_diff.cpp cpp/extracted/set_font_w32_td/set_font.cpp \
//   cpp/extracted/set_font_w32_td/set_fontstub.cpp \
//   rust/target/release/libcnc_set_font_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_set_font_w32_td_diff
#include <cstdio>
#include <cstring>
#include "set_font.h"
extern "C" {
void *cnc_set_font_w32_td_set_font(void const *);
void cnc_set_font_w32_td_reset(void);
void *cnc_set_font_w32_td_font_ptr(void);
char *cnc_set_font_w32_td_width_block_ptr(void);
int cnc_set_font_w32_td_font_width(void);
int cnc_set_font_w32_td_font_height(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void make_font(unsigned char *buf, int widthblock_off, int infoblock_off, int height, int width) {
    std::memset(buf, 0, 64);
    *(unsigned short *)(buf + 8) = (unsigned short)widthblock_off;
    *(unsigned short *)(buf + 4) = (unsigned short)infoblock_off;
    buf[infoblock_off + 4] = (unsigned char)height;
    buf[infoblock_off + 5] = (unsigned char)width;
}
int main() {
    char buf[512];
    unsigned char font1[64], font2[64];
    make_font(font1, 16, 20, 12, 9);
    make_font(font2, 8, 32, 20, 5);

    // C++ side.
    CNC_SETFONT_W32_TD_Reset();
    CHECK(CNC_SETFONT_W32_TD_GetFontPtr() == nullptr && CNC_SETFONT_W32_TD_GetWidthBlockPtr() == nullptr, "cpp defaults ptr null");
    CHECK(CNC_SETFONT_W32_TD_GetFontWidth() == 8 && CNC_SETFONT_W32_TD_GetFontHeight() == 8, "cpp defaults 8x8");
    void *cpp_old = Set_Font(font1);
    std::snprintf(buf, sizeof buf, "cpp Set_Font(font1) old=%p ptr=%p wb=%p h=%d w=%d", cpp_old, CNC_SETFONT_W32_TD_GetFontPtr(), (void*)CNC_SETFONT_W32_TD_GetWidthBlockPtr(), CNC_SETFONT_W32_TD_GetFontHeight(), CNC_SETFONT_W32_TD_GetFontWidth());
    CHECK(cpp_old == nullptr && CNC_SETFONT_W32_TD_GetFontPtr() == font1 && CNC_SETFONT_W32_TD_GetWidthBlockPtr() == (char*)font1 + 16 && CNC_SETFONT_W32_TD_GetFontHeight() == 12 && CNC_SETFONT_W32_TD_GetFontWidth() == 9, buf);
    void *cpp_old2 = Set_Font(nullptr);
    CHECK(cpp_old2 == font1 && CNC_SETFONT_W32_TD_GetFontPtr() == font1, "cpp Set_Font(NULL) returns current, unchanged");
    void *cpp_old3 = Set_Font(font2);
    std::snprintf(buf, sizeof buf, "cpp Set_Font(font2) old=%p ptr=%p wb=%p h=%d w=%d", cpp_old3, CNC_SETFONT_W32_TD_GetFontPtr(), (void*)CNC_SETFONT_W32_TD_GetWidthBlockPtr(), CNC_SETFONT_W32_TD_GetFontHeight(), CNC_SETFONT_W32_TD_GetFontWidth());
    CHECK(cpp_old3 == font1 && CNC_SETFONT_W32_TD_GetFontPtr() == font2 && CNC_SETFONT_W32_TD_GetWidthBlockPtr() == (char*)font2 + 8 && CNC_SETFONT_W32_TD_GetFontHeight() == 20 && CNC_SETFONT_W32_TD_GetFontWidth() == 5, buf);

    // Rust side, same sequence.
    cnc_set_font_w32_td_reset();
    CHECK(cnc_set_font_w32_td_font_ptr() == nullptr && cnc_set_font_w32_td_width_block_ptr() == nullptr, "rs defaults ptr null");
    CHECK(cnc_set_font_w32_td_font_width() == 8 && cnc_set_font_w32_td_font_height() == 8, "rs defaults 8x8");
    void *rs_old = cnc_set_font_w32_td_set_font(font1);
    std::snprintf(buf, sizeof buf, "rs Set_Font(font1) old=%p ptr=%p wb=%p h=%d w=%d", rs_old, cnc_set_font_w32_td_font_ptr(), (void*)cnc_set_font_w32_td_width_block_ptr(), cnc_set_font_w32_td_font_height(), cnc_set_font_w32_td_font_width());
    CHECK(rs_old == nullptr && cnc_set_font_w32_td_font_ptr() == font1 && cnc_set_font_w32_td_width_block_ptr() == (char*)font1 + 16 && cnc_set_font_w32_td_font_height() == 12 && cnc_set_font_w32_td_font_width() == 9, buf);
    void *rs_old2 = cnc_set_font_w32_td_set_font(nullptr);
    CHECK(rs_old2 == font1 && cnc_set_font_w32_td_font_ptr() == font1, "rs Set_Font(NULL) returns current, unchanged");
    void *rs_old3 = cnc_set_font_w32_td_set_font(font2);
    std::snprintf(buf, sizeof buf, "rs Set_Font(font2) old=%p ptr=%p wb=%p h=%d w=%d", rs_old3, cnc_set_font_w32_td_font_ptr(), (void*)cnc_set_font_w32_td_width_block_ptr(), cnc_set_font_w32_td_font_height(), cnc_set_font_w32_td_font_width());
    CHECK(rs_old3 == font1 && cnc_set_font_w32_td_font_ptr() == font2 && cnc_set_font_w32_td_width_block_ptr() == (char*)font2 + 8 && cnc_set_font_w32_td_font_height() == 20 && cnc_set_font_w32_td_font_width() == 5, buf);
    std::printf("set_font_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
