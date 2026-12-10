// Differential test: REDALERT/MPGSET.CPP vs Rust (cnc_mpgset), over the
// shared closure in cpp/extracted/mpgset (mpgsetstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mpgset -isystem cpp/win32shim cpp/harness/mpgset_diff.cpp cpp/extracted/mpgset/mpgset.cpp cpp/extracted/mpgset/mpgsetstub.cpp rust/target/release/libcnc_mpgset.a -lpthread -ldl -lm -o /tmp/cnc_mpgset_diff
#define private public
#define protected public
#include "mpgset.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mpgset_new(char const *);
void *cnc_mpgset_new_from_file(void *);
void cnc_mpgset_destroy(void *);
void cnc_mpgset_set_device_name(void *, char const *);
char const *cnc_mpgset_get_device_name(void *);
int cnc_mpgset_save(void *, void *);
void cnc_mpgset_dialog(void *);
void *cnc_mpgset_new_file(char const *);
void cnc_mpgset_destroy_file(void *);
void cnc_mpgset_snapshot(void *, long long *, int);
void cnc_mpgset_record_reset(void);
void cnc_mpgset_ini_load_set(int);
void cnc_mpgset_ini_device_set(char const *);
void cnc_mpgset_input_set(int, int);
void cnc_mpgset_input_clear(void);
void cnc_mpgset_surfaces_set(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static void snap_cpp(MPGSettings *s, long long *out) {
    MpgsetStubRecord *r = CNC_MPGSET_Record_Get();
    memset(out, 0, 48 * sizeof(long long));
    if (s) {
        out[0] = s->mDeviceName == NULL ? 1 : 0;
        out[1] = hash_cstr(s->mDeviceName);
    }
    out[2] = r->IniLoadResult;
    out[3] = r->IniGetStringCalls;
    out[4] = hash_cstr(r->LastGetSection);
    out[5] = hash_cstr(r->LastGetKey);
    out[6] = r->IniPutStringCalls;
    out[7] = hash_cstr(r->LastPutSection);
    out[8] = hash_cstr(r->LastPutKey);
    out[9] = hash_cstr(r->LastPutValue);
    out[10] = r->IniSaveCalls;
    out[11] = r->LoadTitleCalls;
    out[12] = r->DialogBoxCalls;
    out[13] = r->LastBoxX; out[14] = r->LastBoxY; out[15] = r->LastBoxW; out[16] = r->LastBoxH;
    out[17] = r->DrawCaptionCalls;
    out[18] = hash_cstr(r->LastCaption);
    out[19] = r->FancyCalls;
    out[20] = r->LastFancyText; out[21] = r->LastFancyX; out[22] = r->LastFancyY;
    out[23] = r->LastFancyFore; out[24] = r->LastFancyBack; out[25] = r->LastFancyFlags;
    out[26] = r->HideMouseCalls; out[27] = r->ShowMouseCalls;
    out[28] = r->KeyboardClearCalls; out[29] = r->SetLogicPageCalls;
    out[30] = r->MFCDCalls; out[31] = hash_cstr(r->LastMFCDName);
    out[32] = r->CallBackCalls;
    out[33] = r->ThemeFadeCalls; out[34] = r->QueueSongCalls; out[35] = r->LastSong;
    out[36] = r->VisibleClearCalls; out[37] = r->PaletteSetCalls;
    out[38] = r->InputCalls; out[39] = r->InputPos;
    out[40] = r->RawFileCtorCalls; out[41] = hash_cstr(r->LastRawFileName);
    out[42] = r->TextButtonCtorCalls; out[43] = r->ListCtorCalls;
    out[44] = r->AddTailCalls; out[45] = r->AddItemCalls;
    out[46] = hash_cstr(r->LastItem);
    out[47] = AllSurfaces.SurfacesRestored ? 1 : 0;
}
static MPGSettings *make_cpp_name(const char *name) {
    static unsigned char buf[sizeof(MPGSettings)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MPGSettings(name);
}
static MPGSettings *make_cpp_file(FileClass *file) {
    static unsigned char buf[sizeof(MPGSettings)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MPGSettings(*file);
}
static void compare(const char *tag, MPGSettings *cs, void *rs) {
    long long a[48], b[48];
    snap_cpp(cs, a);
    memset(b, 0, sizeof(b));
    cnc_mpgset_snapshot(rs, b, 48);
    char msg[160];
    for (int i = 0; i < 48; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MPGSET_Record_Reset();
    cnc_mpgset_record_reset();
}
static void ini_load_both(int v) {
    CNC_MPGSET_IniLoad_Set(v);
    cnc_mpgset_ini_load_set(v);
}
static void ini_device_both(const char *v) {
    CNC_MPGSET_IniDevice_Set(v);
    cnc_mpgset_ini_device_set(v);
}
static void input_both(int idx, int key) {
    CNC_MPGSET_Input_Set(idx, key);
    cnc_mpgset_input_set(idx, key);
}
#define KEY_OKAY (100 | 0x8000)
#define KEY_TEST (101 | 0x8000)
#define KEY_CANCEL (102 | 0x8000)
int main(void) {
    // ctor from name, SetDeviceName/GetDeviceName.
    {
        reset_both();
        MPGSettings *cs = make_cpp_name("mpegvideo");
        void *rs = cnc_mpgset_new("mpegvideo");
        compare("ctor-name", cs, rs);
        CHECK(cs->GetDeviceName() && strcmp(cs->GetDeviceName(), "mpegvideo") == 0, "name-cpp");
        const char *rn = cnc_mpgset_get_device_name(rs);
        CHECK(rn && strcmp(rn, "mpegvideo") == 0, "name-rust");
        cs->SetDeviceName(NULL); cnc_mpgset_set_device_name(rs, NULL);
        compare("set-null", cs, rs);
        CHECK(cs->GetDeviceName() == NULL && cnc_mpgset_get_device_name(rs) == NULL, "null-both");
        cs->SetDeviceName("avivideo"); cnc_mpgset_set_device_name(rs, "avivideo");
        compare("set-avi", cs, rs);
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
        compare("destroyed", NULL, NULL);
    }
    // ctor from file: MCIMPEG off -> device always NULL.
    {
        reset_both();
        ini_load_both(1);
        ini_device_both("mpegvideo");
        FileClass cf("config.ini");
        void *rf = cnc_mpgset_new_file("config.ini");
        MPGSettings *cs = make_cpp_file(&cf);
        void *rs = cnc_mpgset_new_from_file(rf);
        compare("ctor-file-device", cs, rs);
        CHECK(cs->GetDeviceName() == NULL && cnc_mpgset_get_device_name(rs) == NULL, "file-null-both");
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
        cnc_mpgset_destroy_file(rf);

        reset_both();
        ini_load_both(0);
        ini_device_both("mpegvideo");
        FileClass cf2("config.ini");
        void *rf2 = cnc_mpgset_new_file("config.ini");
        MPGSettings *cs2 = make_cpp_file(&cf2);
        void *rs2 = cnc_mpgset_new_from_file(rf2);
        compare("ctor-file-loadfail", cs2, rs2);
        cs2->~MPGSettings(); cnc_mpgset_destroy(rs2);
        cnc_mpgset_destroy_file(rf2);
    }
    // Save: device present, absent, load failure.
    {
        reset_both();
        ini_load_both(1);
        MPGSettings *cs = make_cpp_name("mpegvideo");
        void *rs = cnc_mpgset_new("mpegvideo");
        FileClass cf("out.ini");
        void *rf = cnc_mpgset_new_file("out.ini");
        CHECK(cs->Save(cf) == true, "save-cpp");
        CHECK(cnc_mpgset_save(rs, rf) == 1, "save-rust");
        compare("save-device", cs, rs);

        cs->SetDeviceName(NULL); cnc_mpgset_set_device_name(rs, NULL);
        CHECK(cs->Save(cf) == true, "save-null-cpp");
        CHECK(cnc_mpgset_save(rs, rf) == 1, "save-null-rust");
        compare("save-null", cs, rs);

        ini_load_both(0);
        CHECK(cs->Save(cf) == false, "save-fail-cpp");
        CHECK(cnc_mpgset_save(rs, rf) == 0, "save-fail-rust");
        compare("save-fail", cs, rs);
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
        cnc_mpgset_destroy_file(rf);
    }
    // Dialog OKAY: clears device, saves Default to REDALERT.INI.
    {
        reset_both();
        ini_load_both(1);
        MPGSettings *cs = make_cpp_name("origdev");
        void *rs = cnc_mpgset_new("origdev");
        input_both(0, KEY_OKAY);
        cs->Dialog(); cnc_mpgset_dialog(rs);
        compare("dialog-okay", cs, rs);
        CHECK(cs->GetDeviceName() == NULL && cnc_mpgset_get_device_name(rs) == NULL, "dialog-okay-null");
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
    }
    // Dialog ESC: restores original device, no save.
    {
        reset_both();
        ini_load_both(1);
        MPGSettings *cs = make_cpp_name("origdev");
        void *rs = cnc_mpgset_new("origdev");
        input_both(0, KN_ESC);
        cs->Dialog(); cnc_mpgset_dialog(rs);
        compare("dialog-esc", cs, rs);
        CHECK(cs->GetDeviceName() && strcmp(cs->GetDeviceName(), "origdev") == 0, "esc-restored-cpp");
        const char *rn = cnc_mpgset_get_device_name(rs);
        CHECK(rn && strcmp(rn, "origdev") == 0, "esc-restored-rust");
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
    }
    // Dialog TEST then OKAY.
    {
        reset_both();
        ini_load_both(1);
        MPGSettings *cs = make_cpp_name("origdev");
        void *rs = cnc_mpgset_new("origdev");
        input_both(0, KEY_TEST);
        input_both(1, KEY_OKAY);
        cs->Dialog(); cnc_mpgset_dialog(rs);
        compare("dialog-test-okay", cs, rs);
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
    }
    // Dialog DOWN, RETURN (=TEST), ESC (cancel restores original).
    {
        reset_both();
        ini_load_both(1);
        MPGSettings *cs = make_cpp_name("origdev");
        void *rs = cnc_mpgset_new("origdev");
        input_both(0, KN_DOWN);
        input_both(1, KN_RETURN);
        input_both(2, KN_ESC);
        cs->Dialog(); cnc_mpgset_dialog(rs);
        compare("dialog-down-return-esc", cs, rs);
        const char *rn = cnc_mpgset_get_device_name(rs);
        CHECK(rn && strcmp(rn, "origdev") == 0, "down-return-restored");
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
    }
    // SurfacesRestored preset: cleared on first loop pass.
    {
        reset_both();
        ini_load_both(1);
        CNC_MPGSET_Surfaces_Set(1); cnc_mpgset_surfaces_set(1);
        MPGSettings *cs = make_cpp_name(NULL);
        void *rs = cnc_mpgset_new(NULL);
        input_both(0, KEY_CANCEL);
        cs->Dialog(); cnc_mpgset_dialog(rs);
        compare("dialog-surfaces", cs, rs);
        cs->~MPGSettings(); cnc_mpgset_destroy(rs);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
