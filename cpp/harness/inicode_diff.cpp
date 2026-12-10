// Differential test: REDALERT/INICODE.CPP vs Rust (cnc_inicode), over the
// shared closure in cpp/extracted/inicode (inicodestub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/inicode -isystem cpp/win32shim cpp/harness/inicode_diff.cpp cpp/extracted/inicode/inicode.cpp cpp/extracted/inicode/inicodestub.cpp rust/target/release/libcnc_inicode.a -lpthread -ldl -lm -o /tmp/cnc_inicode_diff
#include "inicodestub.h"
#include <cstdio>
#include <cstdint>
#include <cstring>
extern "C" {
void cnc_inicode_get_scenario_digest(char *, char *);
int cnc_inicode_read_scenario_ini_write_inb(char *, int);
void cnc_inicode_snapshot(long long *, int);
void cnc_inicode_record_reset(void);
void cnc_inicode_file_set(char const *);
void cnc_inicode_ini_version_set(unsigned long);
void cnc_inicode_theme_set(int);
void cnc_inicode_house_set(int);
void cnc_inicode_map_binary_set(int);
void cnc_inicode_bin_length_fail_set(int);
void cnc_inicode_house_credits_set(int, long, long);
void cnc_inicode_scen_set(int, long long);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long hash_bytes(const unsigned char *b, int n) {
    unsigned long long h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + b[i];
    return (long long)h;
}
static void snap_cpp(long long *out) {
    InicodeStubRecord *r = CNC_INICODE_Record_Get();
    memset(out, 0, 66 * sizeof(long long));
    out[0] = r->GetStringCalls; out[1] = r->GetIntCalls;
    out[2] = r->MessageBoxCalls; out[3] = r->LastMsg1; out[4] = r->LastMsg2;
    for (int i = 0; i < 13; i++) out[5 + i] = r->ReadINICalls[i];
    out[18] = r->CallBackCalls; out[19] = r->AssignHousesCalls;
    out[20] = r->CRCCalls; out[21] = (long long)ScenarioCRC;
    out[22] = r->FileReadCalls; out[23] = r->FileWriteCalls;
    out[24] = r->FileOpenCalls; out[25] = r->FileCloseCalls;
    out[26] = r->FileCacheCalls; out[27] = r->SetNameCalls;
    out[28] = hash_cstr(r->LastFileName);
    out[29] = r->FileContentLen; out[30] = r->WrittenLen;
    out[31] = hash_bytes(r->Written, r->WrittenLen);
    out[32] = r->BinLengthFail; out[33] = r->MapBinaryCalls;
    out[34] = r->MapBinaryResult; out[35] = r->AllocCalls;
    out[36] = r->ThemeValue; out[37] = r->ThemeCalls;
    out[38] = r->LastThemeNameHash;
    out[39] = r->HouseValue; out[40] = r->HouseFromNameCalls;
    out[41] = r->LastHouseNameHash;
    out[42] = (long long)r->IniVersion; out[43] = r->PlayerHouseIdx;
    out[44] = r->ErrorExitCalls; out[45] = r->LastErrorHash;
    out[46] = hash_cstr(Scen.IntroMovie);
    out[47] = hash_cstr(Scen.BriefMovie);
    out[48] = hash_cstr(Scen.WinMovie);
    out[49] = hash_cstr(Scen.LoseMovie);
    out[50] = hash_cstr(Scen.ActionMovie);
    out[51] = hash_cstr(Scen.BriefingText);
    out[52] = Scen.TransitTheme; out[53] = Scen.PlayerHouse;
    out[54] = Scen.CarryOverPercent; out[55] = Scen.CarryOverMoney;
    out[56] = Scen.CarryOverCap; out[57] = Scen.Percent;
    out[58] = Scen.IsToCarryOver; out[59] = Scen.IsToInherit;
    out[60] = Session.Type;
    out[61] = PlayerPtr == NULL ? 1 : 0;
    if (PlayerPtr) {
        out[62] = PlayerPtr->IsHuman ? 1 : 0;
        out[63] = (long long)PlayerPtr->Credits;
        out[64] = (long long)PlayerPtr->Control.InitialCredits;
    }
    out[65] = hash_cstr(_staging_buffer);
}
static void compare(const char *tag) {
    long long a[66], b[66];
    snap_cpp(a);
    memset(b, 0, sizeof(b));
    cnc_inicode_snapshot(b, 66);
    char msg[160];
    for (int i = 0; i < 66; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_INICODE_Record_Reset();
    cnc_inicode_record_reset();
}
static const char *kIniText =
    "[Basic]\n"
    "Name=TestScen\n"
    "Intro=intro.vqa\n"
    "Brief=brief.vqa\n"
    "Win=win.vqa\n"
    "Lose=lose.vqa\n"
    "Action=act.vqa\n"
    "Theme=MyTheme\n"
    "Player=Greece\n"
    "ToCarryOver=1\n"
    "ToInherit=0\n"
    "CarryOverCap=500\n"
    "Percent=42\n"
    "[Briefing]\n"
    "1=First objective.\n"
    "2=Second objective.\n"
    "[DIGEST]\n"
    "A=0102\n";
static void script_common(void) {
    CNC_INICODE_File_Set(kIniText); cnc_inicode_file_set(kIniText);
    CNC_INICODE_IniVersion_Set(0x11223344); cnc_inicode_ini_version_set(0x11223344);
    CNC_INICODE_Theme_Set(7); cnc_inicode_theme_set(7);
    CNC_INICODE_House_Set(1); cnc_inicode_house_set(1);
    CNC_INICODE_HouseCredits_Set(1, 1000, 2000); cnc_inicode_house_credits_set(1, 1000, 2000);
    Scen.CarryOverMoney = 10000; cnc_inicode_scen_set(0, 10000);
    Scen.CarryOverPercent = 50; cnc_inicode_scen_set(1, 50);
}
int main(void) {
    // Get_Scenario_Digest direct: hex walk, DER stub, truncation.
    {
        reset_both();
        char b1[4096], b2[4096], d1[20], d2[20];
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        strcpy(b1, "[Basic]\nName=Test\n[DIGEST]\nA=0102\nB=03040506\n");
        strcpy(b2, b1);
        memset(d1, 0, sizeof(d1)); memset(d2, 0, sizeof(d2));
        Get_Scenario_Digest(d1, b1);
        cnc_inicode_get_scenario_digest(d2, b2);
        CHECK(memcmp(d1, d2, 20) == 0, "digest-bytes");
        CHECK(strcmp(b1, b2) == 0, "digest-trunc");
        CHECK(strcmp(b1, "[Basic]\nName=Test\n") == 0, "digest-trunc-expected");
        compare("digest");
    }
    // Get_Scenario_Digest with no DIGEST section: zero digest, intact buffer.
    {
        reset_both();
        char b1[4096], b2[4096], d1[20], d2[20];
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        strcpy(b1, "[Basic]\nName=Test\n");
        strcpy(b2, b1);
        memset(d1, 0x55, sizeof(d1)); memset(d2, 0x55, sizeof(d2));
        Get_Scenario_Digest(d1, b1);
        cnc_inicode_get_scenario_digest(d2, b2);
        CHECK(memcmp(d1, d2, 20) == 0, "digest0-bytes");
        CHECK(strcmp(b1, b2) == 0 && strcmp(b1, "[Basic]\nName=Test\n") == 0, "digest0-buf");
        compare("digest-none");
    }
    // Full conversion, GAME_NORMAL, fresh=false.
    {
        reset_both();
        script_common();
        bool a = Read_Scenario_INI_Write_INB((char *)"testscen", false);
        bool b = cnc_inicode_read_scenario_ini_write_inb((char *)"testscen", 0) != 0;
        CHECK(a == true && b == true, "full-normal-ret");
        compare("full-normal");
        CHECK(strcmp(Scen.BriefingText, "First objective. Second objective. ") == 0, "briefing-text");
    }
    // Full conversion, non-normal session: Assign_Houses path.
    {
        reset_both();
        script_common();
        Scen.CarryOverPercent = 50;
        Session.Type = 1; cnc_inicode_scen_set(4, 1);
        bool a = Read_Scenario_INI_Write_INB((char *)"testscen", false);
        bool b = cnc_inicode_read_scenario_ini_write_inb((char *)"testscen", 0) != 0;
        CHECK(a == true && b == true, "full-nonnormal-ret");
        compare("full-nonnormal");
    }
    // fresh=true with binary map failure: early false return.
    {
        reset_both();
        script_common();
        CNC_INICODE_MapBinary_Set(0); cnc_inicode_map_binary_set(0);
        bool a = Read_Scenario_INI_Write_INB((char *)"testscen", true);
        bool b = cnc_inicode_read_scenario_ini_write_inb((char *)"testscen", 1) != 0;
        CHECK(a == false && b == false, "fresh-fail-ret");
        compare("fresh-fail");
    }
    // fresh=true with binary map success: full run.
    {
        reset_both();
        script_common();
        CNC_INICODE_MapBinary_Set(1); cnc_inicode_map_binary_set(1);
        bool a = Read_Scenario_INI_Write_INB((char *)"testscen", true);
        bool b = cnc_inicode_read_scenario_ini_write_inb((char *)"testscen", 1) != 0;
        CHECK(a == true && b == true, "fresh-ok-ret");
        compare("fresh-ok");
    }
    // Write_Bin_Length failure: header-only output, still true.
    {
        reset_both();
        script_common();
        CNC_INICODE_BinLengthFail_Set(1); cnc_inicode_bin_length_fail_set(1);
        bool a = Read_Scenario_INI_Write_INB((char *)"testscen", false);
        bool b = cnc_inicode_read_scenario_ini_write_inb((char *)"testscen", 0) != 0;
        CHECK(a == true && b == true, "binlenfail-ret");
        compare("binlen-fail");
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
