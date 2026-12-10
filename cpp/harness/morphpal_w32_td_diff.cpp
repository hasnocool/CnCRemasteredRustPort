// Differential test: TIBERIANDAWN/WIN32LIB/MORPHPAL.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/morphpal_w32_td -isystem cpp/win32shim \
//   cpp/harness/morphpal_w32_td_diff.cpp cpp/extracted/morphpal_w32_td/morphpal.cpp \
//   cpp/extracted/morphpal_w32_td/morphpalstub.cpp \
//   rust/target/release/libcnc_morphpal_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_morphpal_w32_td_diff
#include <cstdio>
#include <cstring>
#include "morphpal_w32_td.h"
extern "C" {
void cnc_morphpal_w32_td_morph_palette(void *, void *, unsigned int, void (*)(void));
void cnc_morphpal_w32_td_reset(void);
int cnc_morphpal_w32_td_set_palette_count(void);
void *cnc_morphpal_w32_td_last_palette_ptr(void);
unsigned char cnc_morphpal_w32_td_palette_byte(int);
void *cnc_morphpal_w32_td_cb_ptr(void);
}
static int checks = 0, failures = 0;
static int CbCount = 0;
static void Bump(void) { CbCount++; }
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static unsigned char Src[768];
static unsigned char Dst[768];
static void Fill(void) {
    for (int i = 0; i < 768; i++) {
        Src[i] = (unsigned char)((i * 7 + 100) % 256);
        Dst[i] = (unsigned char)((i * 13 + 200) % 256);
    }
}
static int FinalIsDstLow6(int rs) {
    for (int i = 0; i < 768; i++) {
        unsigned char b = rs ? cnc_morphpal_w32_td_palette_byte(i) : CNC_MORPHPAL_W32_TD_PaletteByte(i);
        if (b != (Dst[i] & 63)) return 0;
    }
    return 1;
}
int main() {
    char buf[512];
    Fill();

    CNC_MORPHPAL_W32_TD_Reset();
    CbCount = 0;
    Morph_Palette(Src, Dst, 10, Bump);
    std::snprintf(buf, sizeof buf, "cpp Morph_Palette calls=%d cb=%d cbptr=%p", CNC_MORPHPAL_W32_TD_SetPaletteCount(), CbCount, CNC_MORPHPAL_W32_TD_CbPtr());
    CHECK(CNC_MORPHPAL_W32_TD_SetPaletteCount() >= 2, buf);
    CHECK(CbCount == CNC_MORPHPAL_W32_TD_SetPaletteCount() - 1, "cpp callback fires each non-final step");
    CHECK(CNC_MORPHPAL_W32_TD_CbPtr() == (void *)Bump, "cpp cb_ptr holds callback");
    CHECK(FinalIsDstLow6(0), "cpp final palette is dst low6");
    int cpp_calls = CNC_MORPHPAL_W32_TD_SetPaletteCount();
    int cpp_cb = CbCount;

    CNC_MORPHPAL_W32_TD_Reset();
    CbCount = 0;
    Morph_Palette(Src, Dst, 0, Bump);
    CHECK(CNC_MORPHPAL_W32_TD_SetPaletteCount() == 1 && CbCount == 0, "cpp zero delay single step no callback");
    CHECK(FinalIsDstLow6(0), "cpp zero delay final palette");

    cnc_morphpal_w32_td_reset();
    CbCount = 0;
    cnc_morphpal_w32_td_morph_palette(Src, Dst, 10, Bump);
    std::snprintf(buf, sizeof buf, "rs Morph_Palette calls=%d cb=%d (cpp calls=%d cb=%d)", cnc_morphpal_w32_td_set_palette_count(), CbCount, cpp_calls, cpp_cb);
    CHECK(cnc_morphpal_w32_td_set_palette_count() == cpp_calls, buf);
    CHECK(CbCount == cpp_cb, "rs callback count matches cpp");
    CHECK(cnc_morphpal_w32_td_cb_ptr() == (void *)Bump, "rs cb_ptr holds callback");
    CHECK(FinalIsDstLow6(1), "rs final palette is dst low6");

    cnc_morphpal_w32_td_reset();
    CbCount = 0;
    cnc_morphpal_w32_td_morph_palette(Src, Dst, 0, Bump);
    CHECK(cnc_morphpal_w32_td_set_palette_count() == 1 && CbCount == 0, "rs zero delay single step no callback");
    CHECK(FinalIsDstLow6(1), "rs zero delay final palette");
    std::printf("morphpal_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
