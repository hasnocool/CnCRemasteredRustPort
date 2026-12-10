// Differential test: TIBERIANDAWN/WIN32LIB/PALETTE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/palette_w32_td -isystem cpp/win32shim \
//   cpp/harness/palette_w32_td_diff.cpp cpp/extracted/palette_w32_td/palette.cpp \
//   cpp/extracted/palette_w32_td/palettestub.cpp \
//   rust/target/release/libcnc_palette_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_palette_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "palette_w32_td.h"
extern "C" {
void cnc_palette_w32_td_set_palette(void *);
void cnc_palette_w32_td_set_palette_color(void *, int, void *);
void cnc_palette_w32_td_fade_palette_to(void *, unsigned int, void *);
void *cnc_palette_w32_td_cb_ptr(void);
unsigned char *cnc_palette_w32_td_current_ptr(void);
void cnc_palette_w32_td_reset(void);
unsigned char cnc_palette_w32_td_current_byte(int);
void cnc_palette_w32_td_set_current_byte(int, unsigned char);
unsigned char cnc_palette_w32_td_rec_byte(int);
int cnc_palette_w32_td_rec_count(void);
void cnc_palette_w32_td_set_tick(long);
long cnc_palette_w32_td_tick(void);
long cnc_palette_w32_td_time_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static long cb_calls = 0;
static void count_cb(void) { cb_calls++; }
int main() {
    char buf[256];
    static unsigned char pal[768];
    for (int i = 0; i < 768; i++) pal[i] = (unsigned char)(i % 251);

    // Set_Palette both sides.
    CNC_PALETTE_W32_TD_Reset();
    Set_Palette(pal);
    CHECK(CNC_PALETTE_W32_TD_RecCount() == 1 && std::memcmp(cnc_palette_w32_td_current_ptr(), pal, 0) == 0, "placeholder");
    bool ok = CNC_PALETTE_W32_TD_RecCount() == 1;
    for (int i = 0; i < 768 && ok; i += 37) ok = CNC_PALETTE_W32_TD_CurrentByte(i) == pal[i] && CNC_PALETTE_W32_TD_RecByte(i) == pal[i];
    CHECK(ok, "cpp Set_Palette copies current+recorder");
    cnc_palette_w32_td_reset();
    cnc_palette_w32_td_set_palette(pal);
    ok = cnc_palette_w32_td_rec_count() == 1;
    for (int i = 0; i < 768 && ok; i += 37) ok = cnc_palette_w32_td_current_byte(i) == pal[i] && cnc_palette_w32_td_rec_byte(i) == pal[i];
    CHECK(ok, "rs Set_Palette copies current+recorder");

    // Set_Palette_Color both sides.
    static unsigned char pal2[768];
    std::memset(pal2, 9, sizeof pal2);
    unsigned char rgb[3] = {10, 20, 30};
    CNC_PALETTE_W32_TD_Reset();
    Set_Palette_Color(pal2, 5, rgb);
    CHECK(pal2[15] == 10 && pal2[16] == 20 && pal2[17] == 30 && CNC_PALETTE_W32_TD_RecCount() == 1 && CNC_PALETTE_W32_TD_CurrentByte(15) == 10, "cpp Set_Palette_Color");
    Set_Palette_Color(nullptr, 5, rgb);
    CHECK(CNC_PALETTE_W32_TD_RecCount() == 1, "cpp Set_Palette_Color null noop");
    std::memset(pal2, 9, sizeof pal2);
    cnc_palette_w32_td_reset();
    cnc_palette_w32_td_set_palette_color(pal2, 5, rgb);
    CHECK(pal2[15] == 10 && pal2[16] == 20 && pal2[17] == 30 && cnc_palette_w32_td_rec_count() == 1 && cnc_palette_w32_td_current_byte(15) == 10, "rs Set_Palette_Color");
    cnc_palette_w32_td_set_palette_color(nullptr, 5, rgb);
    CHECK(cnc_palette_w32_td_rec_count() == 1, "rs Set_Palette_Color null noop");

    // Fade to NULL: cb_ptr set, nothing else.
    CNC_PALETTE_W32_TD_Reset();
    cb_calls = 0;
    Fade_Palette_To(nullptr, 60, count_cb);
    std::snprintf(buf, sizeof buf, "cpp fade null cb=%p calls=%ld rec=%d", (void*)cb_ptr, cb_calls, CNC_PALETTE_W32_TD_RecCount());
    CHECK(cb_ptr == count_cb && cb_calls == 0 && CNC_PALETTE_W32_TD_RecCount() == 0, buf);
    cnc_palette_w32_td_reset();
    cb_calls = 0;
    cnc_palette_w32_td_fade_palette_to(nullptr, 60, (void *)(uintptr_t)&count_cb);
    std::snprintf(buf, sizeof buf, "rs fade null cb=%p calls=%ld rec=%d", cnc_palette_w32_td_cb_ptr(), cb_calls, cnc_palette_w32_td_rec_count());
    CHECK(cnc_palette_w32_td_cb_ptr() == (void *)(uintptr_t)&count_cb && cb_calls == 0 && cnc_palette_w32_td_rec_count() == 0, buf);

    // Fade to current palette: one no-op iteration, one callback.
    CNC_PALETTE_W32_TD_Reset();
    for (int i = 0; i < 768; i++) CNC_PALETTE_W32_TD_SetCurrentByte(i, 7);
    static unsigned char target7[768];
    std::memset(target7, 7, sizeof target7);
    cb_calls = 0;
    Fade_Palette_To(target7, 60, count_cb);
    long cpp_cb1 = cb_calls;
    int cpp_rec1 = CNC_PALETTE_W32_TD_RecCount();
    long cpp_calls1 = CNC_PALETTE_W32_TD_TimeCalls();
    cnc_palette_w32_td_reset();
    for (int i = 0; i < 768; i++) cnc_palette_w32_td_set_current_byte(i, 7);
    cb_calls = 0;
    cnc_palette_w32_td_fade_palette_to(target7, 60, (void *)(uintptr_t)&count_cb);
    std::snprintf(buf, sizeof buf, "fade-to-current cpp(cb=%ld rec=%d calls=%ld) rs(cb=%ld rec=%d calls=%ld)", cpp_cb1, cpp_rec1, cpp_calls1, cb_calls, cnc_palette_w32_td_rec_count(), cnc_palette_w32_td_time_calls());
    CHECK(cpp_cb1 == 1 && cpp_rec1 == 0, buf);
    CHECK(cb_calls == cpp_cb1 && cnc_palette_w32_td_rec_count() == cpp_rec1 && cnc_palette_w32_td_time_calls() == cpp_calls1, buf);

    // Fade zero -> 63 with delay 60: 32 changing steps.
    CNC_PALETTE_W32_TD_Reset();
    static unsigned char target63[768];
    std::memset(target63, 63, sizeof target63);
    cb_calls = 0;
    Fade_Palette_To(target63, 60, count_cb);
    long cpp_cb = cb_calls;
    int cpp_rec = CNC_PALETTE_W32_TD_RecCount();
    long cpp_calls = CNC_PALETTE_W32_TD_TimeCalls();
    long cpp_tick = CNC_PALETTE_W32_TD_Tick();
    bool cpp_pal = true;
    for (int i = 0; i < 768; i += 37) cpp_pal = cpp_pal && CNC_PALETTE_W32_TD_CurrentByte(i) == 63 && CNC_PALETTE_W32_TD_RecByte(i) == 63;
    cnc_palette_w32_td_reset();
    cb_calls = 0;
    cnc_palette_w32_td_fade_palette_to(target63, 60, (void *)(uintptr_t)&count_cb);
    std::snprintf(buf, sizeof buf, "fade63 cpp(cb=%ld rec=%d calls=%ld tick=%ld) rs(cb=%ld rec=%d calls=%ld tick=%ld)", cpp_cb, cpp_rec, cpp_calls, cpp_tick, cb_calls, cnc_palette_w32_td_rec_count(), cnc_palette_w32_td_time_calls(), cnc_palette_w32_td_tick());
    CHECK(cpp_pal && cpp_rec == 32, buf);
    CHECK(cb_calls == cpp_cb && cnc_palette_w32_td_rec_count() == cpp_rec && cnc_palette_w32_td_time_calls() == cpp_calls && cnc_palette_w32_td_tick() == cpp_tick, buf);
    bool rs_pal = true;
    for (int i = 0; i < 768; i += 37) rs_pal = rs_pal && cnc_palette_w32_td_current_byte(i) == 63 && cnc_palette_w32_td_rec_byte(i) == 63;
    CHECK(rs_pal, "rs fade63 final palette");
    std::printf("palette_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
