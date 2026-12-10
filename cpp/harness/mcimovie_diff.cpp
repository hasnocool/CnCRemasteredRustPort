// Differential test: REDALERT/MCIMOVIE.CPP vs Rust (cnc_mcimovie), over the
// shared closure in cpp/extracted/mcimovie (mcimoviestub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mcimovie -isystem cpp/win32shim cpp/harness/mcimovie_diff.cpp cpp/extracted/mcimovie/mcimovie.cpp cpp/extracted/mcimovie/mcimoviestub.cpp rust/target/release/libcnc_mcimovie.a -lpthread -ldl -lm -o /tmp/cnc_mcimovie_diff
#define private public
#define protected public
#include "mcimovie.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mcimovie_new(void *);
void cnc_mcimovie_destroy(void *);
int cnc_mcimovie_open(void *, char const *, char const *);
int cnc_mcimovie_play(void *, void *);
int cnc_mcimovie_pause(void *);
int cnc_mcimovie_close(void *);
int cnc_mcimovie_get_width(void *);
int cnc_mcimovie_get_height(void *);
void cnc_mcimovie_snapshot(void *, long long *, int);
void cnc_mcimovie_record_reset(void);
void cnc_mcimovie_open_set(int, unsigned int);
void cnc_mcimovie_where_set(int, int, int, int, int);
void cnc_mcimovie_break_set(int);
void cnc_mcimovie_play_set(int);
void cnc_mcimovie_pause_set(int);
void cnc_mcimovie_close_set(int);
void cnc_mcimovie_put_set(int);
void cnc_mcimovie_window_set(int);
void cnc_mcimovie_client_rect_set(int, int, int, int);
void cnc_mcimovie_screen_offset_set(int, int);
void cnc_mcimovie_set_field(void *, int, long long);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static void snap_cpp(MCIMovie *m, long long *out) {
    McimovieStubRecord *r = CNC_MCIMOVIE_Record_Get();
    memset(out, 0, 25 * sizeof(long long));
    if (m) {
        out[0] = (long long)(uintptr_t)m->mMainWindow;
        out[1] = (long long)(uintptr_t)m->mMCIWindow;
        out[2] = m->mName == NULL ? 1 : 0;
        out[3] = hash_cstr(m->mName);
        out[4] = m->mDeviceID;
        out[5] = m->mWidth;
        out[6] = m->mHeight;
        out[7] = m->mOpenParm.wDeviceID;
        out[8] = hash_cstr(m->mOpenParm.lpstrDeviceType);
        out[9] = hash_cstr(m->mOpenParm.lpstrElementName);
        out[10] = (long long)m->mOpenParm.dwCallback;
        out[11] = (long long)m->mPlayParm.dwCallback;
        out[12] = (long long)m->mPlayParm.dwFrom;
        out[13] = (long long)m->mPlayParm.dwTo;
    }
    out[14] = r->SendCalls; out[15] = r->LastDevice; out[16] = r->LastCommand;
    out[17] = (long long)r->LastFlags; out[18] = r->LastParam != 0 ? 1 : 0;
    out[19] = r->GetErrorStringCalls; out[20] = r->LastErrorCode;
    out[21] = hash_cstr(r->LastErrorText);
    out[22] = r->GetClientRectCalls; out[23] = r->ClientToScreenCalls;
    out[24] = r->OpenResult;
}
static MCIMovie *make_cpp(void) {
    static unsigned char buf[sizeof(MCIMovie)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MCIMovie((HWND)(uintptr_t)0x1234);
}
static void compare(const char *tag, MCIMovie *cppm, void *rsm) {
    long long a[25], b[25];
    snap_cpp(cppm, a);
    memset(b, 0, sizeof(b));
    cnc_mcimovie_snapshot(rsm, b, 25);
    char msg[160];
    for (int i = 0; i < 25; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MCIMOVIE_Record_Reset();
    cnc_mcimovie_record_reset();
}
int main(void) {
    CHECK(sizeof(POINT) == 8 && sizeof(RECT) == 16, "win32-point-rect-size");
    void *mainwin = (void *)(uintptr_t)0x1234;
    void *playwin = (void *)(uintptr_t)0x5678;
    // fresh ctor + inactive pause/close/play/getwidth
    {
        reset_both();
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        compare("fresh", cm, rm);
        CHECK(cm->Pause() == false && cnc_mcimovie_pause(rm) == 0, "pause-inactive");
        CHECK(cm->Close() == false && cnc_mcimovie_close(rm) == 0, "close-inactive");
        CHECK(cm->Play((HWND)playwin) == false && cnc_mcimovie_play(rm, playwin) == 0, "play-inactive");
        CHECK(cm->GetWidth() == 0 && cnc_mcimovie_get_width(rm) == 0, "width-inactive");
        CHECK(cm->GetHeight() == 0 && cnc_mcimovie_get_height(rm) == 0, "height-inactive");
        compare("inactive-ops", cm, rm);
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
        compare("after-destroy", NULL, NULL);
    }
    // open success (default device) + pause/close paths
    {
        reset_both();
        CNC_MCIMOVIE_Open_Set(0, 77); cnc_mcimovie_open_set(0, 77);
        CNC_MCIMOVIE_Where_Set(0, 10, 20, 110, 70); cnc_mcimovie_where_set(0, 10, 20, 110, 70);
        CNC_MCIMOVIE_Break_Set(0); cnc_mcimovie_break_set(0);
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        CHECK(cm->Open("movie.mpg", NULL) == true, "open-cpp");
        CHECK(cnc_mcimovie_open(rm, "movie.mpg", NULL) == 1, "open-rust");
        compare("open-ok", cm, rm);
        CHECK(cm->GetWidth() == 100 && cnc_mcimovie_get_width(rm) == 100, "width-open");
        CHECK(cm->GetHeight() == 50 && cnc_mcimovie_get_height(rm) == 50, "height-open");

        CNC_MCIMOVIE_Pause_Set(0); cnc_mcimovie_pause_set(0);
        CHECK(cm->Pause() == true && cnc_mcimovie_pause(rm) == 1, "pause-ok");
        compare("pause-ok", cm, rm);
        CNC_MCIMOVIE_Pause_Set(3); cnc_mcimovie_pause_set(3);
        CHECK(cm->Pause() == false && cnc_mcimovie_pause(rm) == 0, "pause-fail");
        compare("pause-fail", cm, rm);

        CNC_MCIMOVIE_Close_Set(4); cnc_mcimovie_close_set(4);
        CHECK(cm->Close() == false && cnc_mcimovie_close(rm) == 0, "close-fail");
        compare("close-fail", cm, rm); // device cleared despite rc
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
        compare("destroy-closed", NULL, NULL);
    }
    // open failure at MCI_OPEN, then at MCI_WHERE; break failure still true
    {
        reset_both();
        CNC_MCIMOVIE_Open_Set(5, 77); cnc_mcimovie_open_set(5, 77);
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        CHECK(cm->Open("bad.mpg", "mpegvideo") == false, "openfail-cpp");
        CHECK(cnc_mcimovie_open(rm, "bad.mpg", "mpegvideo") == 0, "openfail-rust");
        compare("open-fail", cm, rm);

        CNC_MCIMOVIE_Open_Set(0, 77); cnc_mcimovie_open_set(0, 77);
        CNC_MCIMOVIE_Where_Set(9, 0, 0, 10, 10); cnc_mcimovie_where_set(9, 0, 0, 10, 10);
        CHECK(cm->Open("bad2.mpg", NULL) == false, "wherefail-cpp");
        CHECK(cnc_mcimovie_open(rm, "bad2.mpg", NULL) == 0, "wherefail-rust");
        compare("where-fail", cm, rm); // device id was latched (77)

        CNC_MCIMOVIE_Where_Set(0, 0, 0, 64, 48); cnc_mcimovie_where_set(0, 0, 0, 64, 48);
        CNC_MCIMOVIE_Break_Set(8); cnc_mcimovie_break_set(8);
        CNC_MCIMOVIE_Close_Set(0); cnc_mcimovie_close_set(0);
        CHECK(cm->Open("ok.mpg", NULL) == true, "breakfail-cpp");
        CHECK(cnc_mcimovie_open(rm, "ok.mpg", NULL) == 1, "breakfail-rust");
        compare("break-fail", cm, rm);
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
    }
    // play: success path closes the device at the end
    {
        reset_both();
        CNC_MCIMOVIE_Open_Set(0, 55); cnc_mcimovie_open_set(0, 55);
        CNC_MCIMOVIE_Where_Set(0, 0, 0, 320, 240); cnc_mcimovie_where_set(0, 0, 0, 320, 240);
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        cm->Open("film.mpg", NULL); cnc_mcimovie_open(rm, "film.mpg", NULL);
        CNC_MCIMOVIE_Window_Set(0); cnc_mcimovie_window_set(0);
        CNC_MCIMOVIE_ClientRect_Set(0, 0, 320, 240); cnc_mcimovie_client_rect_set(0, 0, 320, 240);
        CNC_MCIMOVIE_ScreenOffset_Set(5, 7); cnc_mcimovie_screen_offset_set(5, 7);
        CNC_MCIMOVIE_Put_Set(0); cnc_mcimovie_put_set(0);
        CNC_MCIMOVIE_Play_Set(0); cnc_mcimovie_play_set(0);
        CNC_MCIMOVIE_Close_Set(0); cnc_mcimovie_close_set(0);
        CHECK(cm->Play((HWND)playwin) == true, "play-cpp");
        CHECK(cnc_mcimovie_play(rm, playwin) == 1, "play-rust");
        compare("play-ok", cm, rm);
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
        compare("play-destroy", NULL, NULL);
    }
    // play: attach failure and put failure both return true without playing;
    // play-send failure returns false and leaves the device open
    {
        reset_both();
        CNC_MCIMOVIE_Open_Set(0, 55); cnc_mcimovie_open_set(0, 55);
        CNC_MCIMOVIE_Where_Set(0, 0, 0, 320, 240); cnc_mcimovie_where_set(0, 0, 0, 320, 240);
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        cm->Open("film.mpg", NULL); cnc_mcimovie_open(rm, "film.mpg", NULL);
        CNC_MCIMOVIE_Window_Set(2); cnc_mcimovie_window_set(2);
        CHECK(cm->Play((HWND)playwin) == true, "attachfail-cpp");
        CHECK(cnc_mcimovie_play(rm, playwin) == 1, "attachfail-rust");
        compare("attach-fail", cm, rm);

        CNC_MCIMOVIE_Window_Set(0); cnc_mcimovie_window_set(0);
        CNC_MCIMOVIE_Put_Set(1); cnc_mcimovie_put_set(1);
        CHECK(cm->Play((HWND)playwin) == true, "putfail-cpp");
        CHECK(cnc_mcimovie_play(rm, playwin) == 1, "putfail-rust");
        compare("put-fail", cm, rm);

        CNC_MCIMOVIE_Put_Set(0); cnc_mcimovie_put_set(0);
        CNC_MCIMOVIE_Play_Set(6); cnc_mcimovie_play_set(6);
        CHECK(cm->Play((HWND)playwin) == false, "playfail-cpp");
        CHECK(cnc_mcimovie_play(rm, playwin) == 0, "playfail-rust");
        compare("play-fail", cm, rm);
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
    }
    // destructor closes an open device
    {
        reset_both();
        CNC_MCIMOVIE_Open_Set(0, 55); cnc_mcimovie_open_set(0, 55);
        CNC_MCIMOVIE_Where_Set(0, 0, 0, 320, 240); cnc_mcimovie_where_set(0, 0, 0, 320, 240);
        CNC_MCIMOVIE_Close_Set(0); cnc_mcimovie_close_set(0);
        MCIMovie *cm = make_cpp(); void *rm = cnc_mcimovie_new(mainwin);
        cm->Open("film.mpg", NULL); cnc_mcimovie_open(rm, "film.mpg", NULL);
        compare("pre-dtor", cm, rm);
        cm->~MCIMovie(); cnc_mcimovie_destroy(rm);
        compare("dtor-closes", NULL, NULL);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
