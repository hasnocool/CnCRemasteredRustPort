// Differential test: TIBERIANDAWN/INTERNET.CPP (Check_From_WChat,
// Read_Game_Options, Just_Path, the return-false stubs and the LIVE
// Do_The_Internet_Menu_Thang) vs the cpp2rust translation.
//
// The C++ side is the extraction (`cpp/extracted/internet_td`: the shipped
// internet.cpp over internetstub.h -- Session/Special/Options, the file
// and DDE recorders, the INI readers), the same code cpp2rust consumed.
// Both sides reset the recorder and the module globals per case, stage
// the same INI text, and compare the numeric snapshot, the recorder,
// and the string fields.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS \
//     -Icpp/extracted/internet_td cpp/harness/internet_td_diff.cpp \
//     cpp/extracted/internet_td/internet.cpp \
//     cpp/extracted/internet_td/internetstub.cpp \
//     rust/target/release/libcnc_internet_td_td.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "internet.h"

// The module globals INTERNET.CPP defines (INTERNET.CPP:72-85); only
// the PlanetWestwood trio is declared in a header.
extern char PlanetWestwoodHandle[];
extern char PlanetWestwoodPassword[];
extern unsigned long PlanetWestwoodGameID;
extern unsigned long PlanetWestwoodStartTime;
extern HWND WChatHWND;
extern bool GameStatisticsPacketSent;
extern int WChatMaxAhead;
extern int WChatSendRate;
extern bool UseVirtualSubnetServer;
extern int InternetMaxPlayers;
extern bool SpawnedFromWChat;
extern char MPlayerName[];
extern char MPlayerGameName[];
void Just_Path(char *path, char *destpath);
void Check_From_WChat(char *wchat_name);
int Read_Game_Options(char *name);
bool Do_The_Internet_Menu_Thang(void);
bool Is_User_WChat_Registered(char *buffer, int buffer_len);
bool Spawn_WChat(bool can_launch);
bool Spawn_Registration_App(void);

extern "C" {
void cnc_internet_td_check_from_wchat(char *name);
int cnc_internet_td_read_game_options(char *name);
void cnc_internet_td_just_path(char *path, char *destpath);
int cnc_internet_td_is_user_wchat_registered(char *buffer, int len);
int cnc_internet_td_spawn_wchat(int can_launch);
int cnc_internet_td_spawn_registration_app(void);
int cnc_internet_td_do_the_internet_menu_thang(void);
CNC_INTERNET_Record *cnc_internet_td_record_get(void);
void cnc_internet_td_record_reset(void);
void cnc_internet_td_raw_set(int available, int size_val, unsigned char const *fill, int fill_len);
void cnc_internet_td_ccfile_set(int available, unsigned char const *fill, int fill_len);
void cnc_internet_td_dde_info_set(char const *text);
void cnc_internet_td_find_window_set(void *result);
void cnc_internet_td_expansion_cs_set(int present);
void cnc_internet_td_cd_drive_set(int drive);
void cnc_internet_td_get_cd_index_set(int result);
void cnc_internet_td_force_cd_set(int result);
void cnc_internet_td_scenario_set(int index, char const *desc);
void cnc_internet_td_scenario_count_set(int count);
char const *cnc_internet_td_planet_handle_get(void);
void cnc_internet_td_planet_handle_set(char const *value);
char const *cnc_internet_td_planet_password_get(void);
void cnc_internet_td_planet_password_set(char const *value);
char const *cnc_internet_td_planet_ip_get(void);
void cnc_internet_td_planet_ip_set(char const *value);
long long cnc_internet_td_planet_port_get(void);
void cnc_internet_td_planet_port_set(long long value);
int cnc_internet_td_planet_is_host_get(void);
void cnc_internet_td_planet_is_host_set(int value);
unsigned long long cnc_internet_td_planet_game_id_get(void);
void cnc_internet_td_planet_game_id_set(unsigned long long value);
unsigned long long cnc_internet_td_planet_start_time_get(void);
void cnc_internet_td_planet_start_time_set(unsigned long long value);
void *cnc_internet_td_wchat_hwnd_get(void);
void cnc_internet_td_wchat_hwnd_set(void *value);
int cnc_internet_td_stats_sent_get(void);
void cnc_internet_td_stats_sent_set(int value);
int cnc_internet_td_wchat_max_ahead_get(void);
void cnc_internet_td_wchat_max_ahead_set(int value);
int cnc_internet_td_wchat_send_rate_get(void);
void cnc_internet_td_wchat_send_rate_set(int value);
int cnc_internet_td_spawned_from_wchat_get(void);
void cnc_internet_td_spawned_from_wchat_set(int value);
int cnc_internet_td_running_as_dll_get(void);
void cnc_internet_td_running_as_dll_set(int value);
unsigned int cnc_internet_td_game_speed_get(void);
void cnc_internet_td_game_speed_set(unsigned int value);
int cnc_internet_td_snapshot(long long *out, int len);
char const *cnc_internet_td_mplayer_name_get(void);
char const *cnc_internet_td_mplayer_game_name_get(void);
void cnc_internet_td_use_virtual_subnet_set(int value);
void cnc_internet_td_internet_max_players_set(int value);
void cnc_internet_td_seen_set(int width, int height);
void cnc_internet_td_button_input_set(int value);
void cnc_internet_td_message_box_set(int result1, int result2);
void cnc_internet_td_keyboard_check_set(int value);
void cnc_internet_td_format_set(int width, int height);
}

namespace {

int checks;
int failures;
char const *current_case;

void expect_eq(const char *label, long long got, long long want) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAIL [%s] %s: got %lld want %lld\n", current_case, label, got, want);
    }
}

void expect_str(const char *label, char const *got, char const *want) {
    checks++;
    if (std::strcmp(got, want) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: got \"%s\" want \"%s\"\n", current_case, label, got, want);
    }
}

void expect_bytes(const char *label, void const *got, void const *want, int len) {
    checks++;
    if (len > 0 && std::memcmp(got, want, len) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: bytes differ\n", current_case, label);
    }
}

void reset_module_globals() {
    std::strcpy(PlanetWestwoodHandle, "Handle");
    cnc_internet_td_planet_handle_set("Handle");
    std::strcpy(PlanetWestwoodPassword, "Password");
    cnc_internet_td_planet_password_set("Password");
    std::strcpy(PlanetWestwoodIPAddress, "206.154.108.87");
    cnc_internet_td_planet_ip_set("206.154.108.87");
    PlanetWestwoodPortNumber = 1234;
    cnc_internet_td_planet_port_set(1234);
    PlanetWestwoodIsHost = false;
    cnc_internet_td_planet_is_host_set(0);
    PlanetWestwoodGameID = 0;
    cnc_internet_td_planet_game_id_set(0);
    PlanetWestwoodStartTime = 0;
    cnc_internet_td_planet_start_time_set(0);
    WChatHWND = 0;
    cnc_internet_td_wchat_hwnd_set(0);
    GameStatisticsPacketSent = false;
    cnc_internet_td_stats_sent_set(0);
    WChatMaxAhead = 0;
    cnc_internet_td_wchat_max_ahead_set(0);
    WChatSendRate = 0;
    cnc_internet_td_wchat_send_rate_set(0);
    SpawnedFromWChat = false;
    cnc_internet_td_spawned_from_wchat_set(0);
    UseVirtualSubnetServer = false;
    cnc_internet_td_use_virtual_subnet_set(0);
    InternetMaxPlayers = 0;
    cnc_internet_td_internet_max_players_set(0);
}

void fresh() {
    CNC_INTERNET_Record_Reset();
    cnc_internet_td_record_reset();
    reset_module_globals();
}

static long long hash_str(char const *s)
{
    uint64_t h = 5381;
    for (unsigned char const *q = (unsigned char const *)s; *q; q++) h = h * 33 + *q;
    return (long long)h;
}

void snapshot_cpp(long long out[67]) {
    for (int i = 0; i < 67; i++) out[i] = 0;
    out[0] = ScenarioIdx;
    out[1] = Scenario;
    out[2] = MPlayerColorIdx;
    out[3] = MPlayerPrefColor;
    out[4] = MPlayerHouse;
    out[5] = MPlayerBases;
    out[6] = MPlayerCredits;
    out[7] = MPlayerTiberium;
    out[8] = MPlayerGoodies;
    out[9] = MPlayerGhosts;
    out[10] = MPlayerUnitCount;
    out[11] = (long long)MPlayerMaxAhead;
    out[12] = (long long)FrameSendRate;
    out[13] = MPlayerLocalID;
    out[14] = BuildLevel;
    out[15] = Seed;
    out[16] = UnitBuildPenalty;
    out[17] = RequiredCD;
    out[18] = RunningAsDLL ? 1 : 0;
    out[19] = (long long)Options.GameSpeed;
    out[20] = Special.IsShadowGrow;
    out[21] = Special.IsSpeedBuild;
    out[22] = Special.IsFromInstall;
    out[23] = Special.IsCaptureTheFlag;
    out[24] = Special.IsInert;
    out[25] = Special.IsThreePoint;
    out[26] = Special.IsTGrowth;
    out[27] = Special.IsTSpread;
    out[28] = Special.IsFromWChat;
    out[29] = Special.UseMCVDeploy;
    out[30] = Special.IsMCVDeploy;
    out[31] = Special.IsEarlyWin;
    out[32] = Special.ModernBalance;
    out[33] = (long long)PlanetWestwoodPortNumber;
    out[34] = (long long)PlanetWestwoodGameID;
    out[35] = (long long)PlanetWestwoodStartTime;
    out[36] = (long long)(intptr_t)WChatHWND;
    out[37] = GameStatisticsPacketSent ? 1 : 0;
    out[38] = WChatMaxAhead;
    out[39] = WChatSendRate;
    out[40] = SpawnedFromWChat ? 1 : 0;
    out[41] = PlanetWestwoodIsHost ? 1 : 0;
    out[42] = UseVirtualSubnetServer ? 1 : 0;
    out[43] = InternetMaxPlayers;
    out[44] = hash_str(MPlayerName);
    out[45] = hash_str(MPlayerGameName);
    CNC_INTERNET_Record &r = *CNC_INTERNET_Record_Get();
    out[46] = r.FancyCalls;
    out[47] = r.FormatCalls;
    out[48] = r.DialogCalls;
    out[49] = r.CaptionCalls;
    out[50] = r.LoadTitleCalls;
    out[51] = r.BlitCalls;
    out[52] = r.SetPaletteCalls;
    out[53] = r.SetLogicPageCalls;
    out[54] = r.HideMouseCalls;
    out[55] = r.ShowMouseCalls;
    out[56] = r.SendDDECalls;
    out[57] = r.SendDDELastLen;
    out[58] = r.SendDDELastType;
    out[59] = r.TextButtonCtorCalls;
    out[60] = r.TextButtonDrawCalls;
    out[61] = r.TextButtonInputCalls;
    out[62] = r.MessageBoxCalls;
    out[63] = r.MessageBoxLastText;
    out[64] = r.KeyboardCheckCalls;
    out[65] = r.ClearCalls;
    out[66] = LogicPage ? 0 : 1;
}

void compare_snapshot() {
    long long a[67];
    long long b[67];
    snapshot_cpp(a);
    int n = cnc_internet_td_snapshot(b, 67);
    expect_eq("snapshot_len", n, 67);
    for (int i = 0; i < 67; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
}

void compare_record() {
    CNC_INTERNET_Record &a = *CNC_INTERNET_Record_Get();
    CNC_INTERNET_Record &b = *cnc_internet_td_record_get();
#define CMP(field) expect_eq("record." #field, (long long)a.field, (long long)b.field)
    CMP(RawCtorCalls);
    expect_str("record.RawName", a.RawName, b.RawName);
    CMP(RawSetNameCalls); CMP(RawIsAvailableCalls); CMP(RawReadCalls); CMP(RawSizeCalls);
    CMP(RawAvailable); CMP(RawSizeVal); CMP(RawFillLen);
    expect_bytes("record.RawFill", a.RawFill, b.RawFill, 256);
    CMP(CCFileCtorCalls);
    expect_str("record.CCFileName", a.CCFileName, b.CCFileName);
    CMP(CCFileIsAvailableCalls); CMP(CCFileReadCalls); CMP(CCFileCloseCalls);
    CMP(CCFileAvailable); CMP(CCFileFillLen);
    expect_bytes("record.CCFileFill", a.CCFileFill, b.CCFileFill, 512);
    CMP(CDDrive); CMP(GetCDDriveCalls);
    CMP(DDEGetInfoCalls); CMP(DDEInfoLen); CMP(DDEInfoSet);
    expect_str("record.DDEInfo", a.DDEInfo, b.DDEInfo);
    CMP(ProfileStringCalls); CMP(ProfileIntCalls);
    expect_str("record.LastSection", a.LastSection, b.LastSection);
    expect_str("record.LastEntry", a.LastEntry, b.LastEntry);
    expect_eq("record.FindWindowResult", (long long)(intptr_t)a.FindWindowResult, (long long)(intptr_t)b.FindWindowResult);
    CMP(FindWindowCalls);
    CMP(ExpansionCS); CMP(ExpansionCSCalls);
    CMP(GetCDIndexResult); CMP(GetCDIndexCalls); CMP(GetCDIndexLastDrive); CMP(GetCDIndexLastTimeout);
    CMP(ForceCDResult); CMP(ForceCDCalls); CMP(ForceCDLastArg);
    CMP(EmergencyExitCalls); CMP(EmergencyExitLastCode);
    CMP(ReadScenarioDescriptionsCalls);
    CMP(ScenarioCount);
    expect_bytes("record.ScenarioDescs", a.ScenarioDescs, b.ScenarioDescs, 8 * 64);
    CMP(SeenWidth); CMP(SeenHeight); CMP(ClearCalls);
    CMP(FancyCalls); CMP(FormatCalls); CMP(FormatWidth); CMP(FormatHeight);
    CMP(DialogCalls); CMP(CaptionCalls); CMP(LoadTitleCalls); CMP(BlitCalls);
    CMP(SetPaletteCalls); CMP(SetLogicPageCalls); CMP(HideMouseCalls); CMP(ShowMouseCalls);
    CMP(SendDDECalls); CMP(SendDDELastLen); CMP(SendDDELastType);
    CMP(TextButtonCtorCalls); CMP(TextButtonDrawCalls); CMP(TextButtonInputCalls); CMP(ButtonInput);
    CMP(MessageBoxCalls); CMP(MessageBoxLastText); CMP(MessageBoxResult1); CMP(MessageBoxResult2);
    CMP(KeyboardCheckCalls); CMP(KeyboardCheckResult);
#undef CMP
}

void compare_strings() {
    expect_str("MPlayerName", MPlayerName, cnc_internet_td_mplayer_name_get());
    expect_str("MPlayerGameName", MPlayerGameName, cnc_internet_td_mplayer_game_name_get());
    expect_str("PlanetWestwoodIPAddress", PlanetWestwoodIPAddress, cnc_internet_td_planet_ip_get());
    expect_str("PlanetWestwoodHandle", PlanetWestwoodHandle, cnc_internet_td_planet_handle_get());
    expect_str("PlanetWestwoodPassword", PlanetWestwoodPassword, cnc_internet_td_planet_password_get());
}

void compare_all() {
    compare_snapshot();
    compare_record();
    compare_strings();
}

void begin(const char *name) {
    current_case = name;
    fresh();
    std::printf("case %s\n", name);
}

void stage_raw(char const *text, int available = 1) {
    int len = (int)std::strlen(text) + 1;
    CNC_INTERNET_Raw_Set(available, len - 1, (unsigned char const*)text, len);
    cnc_internet_td_raw_set(available, len - 1, (unsigned char const*)text, len);
}

void stage_ccfile(char const *text, int available = 1) {
    int len = (int)std::strlen(text) + 1;
    CNC_INTERNET_CCFile_Set(available, (unsigned char const*)text, len);
    cnc_internet_td_ccfile_set(available, (unsigned char const*)text, len);
}

void stage_scenarios(char const *a, char const *b = nullptr, char const *c = nullptr) {
    int n = 0;
    if (a) { CNC_INTERNET_Scenario_Set(n, a); cnc_internet_td_scenario_set(n, a); n++; }
    if (b) { CNC_INTERNET_Scenario_Set(n, b); cnc_internet_td_scenario_set(n, b); n++; }
    if (c) { CNC_INTERNET_Scenario_Set(n, c); cnc_internet_td_scenario_set(n, c); n++; }
    CNC_INTERNET_Scenario_Count_Set(n);
    cnc_internet_td_scenario_count_set(n);
}

void case_pristine_globals() {
    current_case = "pristine_globals";
    std::printf("case %s\n", current_case);
    // No reset: the shipped initialisers on both sides.
    compare_snapshot();
    compare_strings();
    CNC_INTERNET_Record_Reset();
    cnc_internet_td_record_reset();
    reset_module_globals();
}

void case_just_path() {
    begin("just_path");
    char cases[][48] = {
        "C:\\FOO\\BAR.INI",
        "NOEXT",
        "C:\\",
        "",
        "A\\B\\C",
    };
    for (int i = 0; i < 5; i++) {
        char dest_a[48];
        char dest_b[48];
        std::memset(dest_a, 'x', sizeof(dest_a));
        std::memset(dest_b, 'x', sizeof(dest_b));
        Just_Path(cases[i], dest_a);
        cnc_internet_td_just_path(cases[i], dest_b);
        expect_bytes("just_path_dest", dest_a, dest_b, 48);
    }
    compare_all();
}

void case_stubs_false() {
    begin("stubs_return_false");
    char buf_a[32];
    char buf_b[32];
    std::memset(buf_a, 0, sizeof(buf_a));
    std::memset(buf_b, 0, sizeof(buf_b));
    std::strcpy(buf_a, "KEEP");
    std::strcpy(buf_b, "KEEP");
    expect_eq("is_user", Is_User_WChat_Registered(buf_a, 32) ? 1 : 0,
              cnc_internet_td_is_user_wchat_registered(buf_b, 32));
    expect_bytes("is_user_buf", buf_a, buf_b, 32);
    expect_eq("spawn_wchat_true", Spawn_WChat(true) ? 1 : 0, cnc_internet_td_spawn_wchat(1));
    expect_eq("spawn_wchat_false", Spawn_WChat(false) ? 1 : 0, cnc_internet_td_spawn_wchat(0));
    expect_eq("spawn_registration", Spawn_Registration_App() ? 1 : 0,
              cnc_internet_td_spawn_registration_app());
    compare_all();
}

char const *kWChatOk =
    "[Internet]\n"
    "Address=192.168.0.1\n"
    "Port=4321\n"
    "Host=1\n";

void case_check_from_wchat() {
    begin("check_file_ok");
    stage_raw(kWChatOk);
    Check_From_WChat((char*)"WCHAT.INI");
    cnc_internet_td_check_from_wchat((char*)"WCHAT.INI");
    compare_all();
    expect_eq("port", (long long)PlanetWestwoodPortNumber, 4321);
    expect_eq("is_host", PlanetWestwoodIsHost ? 1 : 0, 1);
    expect_eq("from_wchat", (long long)Special.IsFromWChat, 1);

    begin("check_file_unavailable");
    stage_raw(kWChatOk, 0);
    Check_From_WChat((char*)"WCHAT.INI");
    cnc_internet_td_check_from_wchat((char*)"WCHAT.INI");
    compare_all();

    begin("check_missing_address");
    stage_raw("[Internet]\nPort=4321\nHost=1\n");
    Check_From_WChat((char*)"WCHAT.INI");
    cnc_internet_td_check_from_wchat((char*)"WCHAT.INI");
    compare_all();

    begin("check_missing_port");
    stage_raw("[Internet]\nAddress=10.1.1.1\nHost=1\n");
    Check_From_WChat((char*)"WCHAT.INI");
    cnc_internet_td_check_from_wchat((char*)"WCHAT.INI");
    compare_all();
    expect_eq("ip_updated", std::strcmp(PlanetWestwoodIPAddress, "10.1.1.1") == 0 ? 1 : 0, 1);
    expect_eq("port_kept", (long long)PlanetWestwoodPortNumber, 1234);

    begin("check_host_zero");
    stage_raw("[Internet]\nAddress=10.2.2.2\nPort=55\nHost=00\n");
    Check_From_WChat((char*)"WCHAT.INI");
    cnc_internet_td_check_from_wchat((char*)"WCHAT.INI");
    compare_all();
    expect_eq("is_host_zero", PlanetWestwoodIsHost ? 1 : 0, 0);

    begin("check_dde_ok");
    CNC_INTERNET_DDE_Info_Set("[Internet]\nAddress=10.9.8.7\nPort=777\nHost=10\n");
    cnc_internet_td_dde_info_set("[Internet]\nAddress=10.9.8.7\nPort=777\nHost=10\n");
    Check_From_WChat(nullptr);
    cnc_internet_td_check_from_wchat(nullptr);
    compare_all();
    expect_eq("dde_host_contains_1", PlanetWestwoodIsHost ? 1 : 0, 1);

    begin("check_dde_null");
    CNC_INTERNET_DDE_Info_Set(nullptr);
    cnc_internet_td_dde_info_set(nullptr);
    Check_From_WChat(nullptr);
    cnc_internet_td_check_from_wchat(nullptr);
    compare_all();
}

char const *kOptionsOk =
    "[Options]\n"
    "Handle=Ace\n"
    "Color=3\n"
    "Side=1\n"
    "Credits=5000\n"
    "Bases=1\n"
    "Tiberium=1\n"
    "Crates=1\n"
    "BuildLevel=4\n"
    "UnitCount=7\n"
    "Seed=99\n"
    "CaptureTheFlag=3\n"
    "Scenario=2\n"
    "AI=2\n"
    "[Internet]\n"
    "GameID=4242\n"
    "StartTime=777\n"
    "HWND=305419896\n"
    "MaxPlayers=6\n"
    "[Timing]\n"
    "MaxAhead=12\n"
    "SendRate=5\n";

void case_read_options_ok() {
    begin("read_options_file_ok");
    stage_ccfile(kOptionsOk);
    stage_scenarios("First Mission", "Second Mission", "Third Mission");
    CNC_INTERNET_FindWindow_Set((void*)0xBEEF);
    cnc_internet_td_find_window_set((void*)0xBEEF);
    Options.GameSpeed = 9;
    cnc_internet_td_game_speed_set(9);
    MPlayerGhosts = 9;
    int a = Read_Game_Options((char*)"GAME.INI");
    int b = cnc_internet_td_read_game_options((char*)"GAME.INI");
    expect_eq("ret", a, b);
    expect_eq("ret_value", a, 1);
    compare_all();
    expect_eq("scenario_idx", ScenarioIdx, 2);
    expect_eq("capflag_truncated", (long long)Special.IsCaptureTheFlag, 1);
    expect_eq("ghosts_from_ai", MPlayerGhosts, 2);
    expect_eq("credits", MPlayerCredits, 5000);
    expect_eq("max_players", InternetMaxPlayers, 6);
    expect_eq("game_speed_reset", (long long)Options.GameSpeed, 0);
}

void case_read_options_unavailable() {
    begin("read_options_file_unavailable");
    stage_ccfile(kOptionsOk, 0);
    expect_eq("ret", Read_Game_Options((char*)"GAME.INI"),
              cnc_internet_td_read_game_options((char*)"GAME.INI"));
    compare_all();
}

void case_read_options_defaults() {
    begin("read_options_defaults");
    stage_ccfile("");
    CNC_INTERNET_FindWindow_Set((void*)0xBEEF);
    cnc_internet_td_find_window_set((void*)0xBEEF);
    expect_eq("ret", Read_Game_Options((char*)"GAME.INI"),
              cnc_internet_td_read_game_options((char*)"GAME.INI"));
    compare_all();
    expect_eq("default_handle", std::strcmp(MPlayerName, "Noname") == 0 ? 1 : 0, 1);
    expect_eq("default_max_players", InternetMaxPlayers, 2);
    expect_eq("default_max_ahead", WChatMaxAhead, 9);
    expect_eq("hwnd_from_findwindow", (long long)(intptr_t)WChatHWND, 0xBEEF);
}

void case_read_options_dde() {
    begin("read_options_dde");
    CNC_INTERNET_DDE_Info_Set("[Options]\nHandle=DDEPlayer\nCredits=123\n");
    cnc_internet_td_dde_info_set("[Options]\nHandle=DDEPlayer\nCredits=123\n");
    CNC_INTERNET_FindWindow_Set((void*)0x1234);
    cnc_internet_td_find_window_set((void*)0x1234);
    expect_eq("ret", Read_Game_Options(nullptr), cnc_internet_td_read_game_options(nullptr));
    compare_all();
}

void stage_ui_common() {
    CNC_INTERNET_Seen_Set(640, 400);
    cnc_internet_td_seen_set(640, 400);
    CNC_INTERNET_Format_Set(120, 80);
    cnc_internet_td_format_set(120, 80);
}

void case_thang_dde() {
    begin("thang_dde_ready");
    stage_ui_common();
    SpawnedFromWChat = true;
    cnc_internet_td_spawned_from_wchat_set(1);
    CNC_INTERNET_DDE_Info_Set("[Internet]\nAddress=1.2.3.4\n");
    cnc_internet_td_dde_info_set("[Internet]\nAddress=1.2.3.4\n");
    int ca = Do_The_Internet_Menu_Thang() ? 1 : 0;
    int cb = cnc_internet_td_do_the_internet_menu_thang();
    expect_eq("ret", ca, cb);
    expect_eq("ret_true", ca, 1);
    compare_all();
}

void case_thang_cancel_esc() {
    begin("thang_cancel_esc");
    stage_ui_common();
    SpawnedFromWChat = true;
    cnc_internet_td_spawned_from_wchat_set(1);
    CNC_INTERNET_ButtonInput_Set(27); // KN_ESC
    cnc_internet_td_button_input_set(27);
    int ca = Do_The_Internet_Menu_Thang() ? 1 : 0;
    int cb = cnc_internet_td_do_the_internet_menu_thang();
    expect_eq("ret", ca, cb);
    expect_eq("ret_false", ca, 0);
    compare_all();
}

void case_thang_register_decline() {
    begin("thang_register_decline");
    stage_ui_common();
    CNC_INTERNET_MessageBox_Set(0, 1);
    cnc_internet_td_message_box_set(0, 1);
    int ca = Do_The_Internet_Menu_Thang() ? 1 : 0;
    int cb = cnc_internet_td_do_the_internet_menu_thang();
    expect_eq("ret", ca, cb);
    expect_eq("ret_false", ca, 0);
    compare_all();
}

void case_thang_register_accept() {
    begin("thang_register_accept");
    stage_ui_common();
    CNC_INTERNET_MessageBox_Set(0, 0);
    cnc_internet_td_message_box_set(0, 0);
    int ca = Do_The_Internet_Menu_Thang() ? 1 : 0;
    int cb = cnc_internet_td_do_the_internet_menu_thang();
    expect_eq("ret", ca, cb);
    expect_eq("ret_false", ca, 0);
    compare_all();
}

} // namespace

int main() {
    case_pristine_globals();
    case_just_path();
    case_stubs_false();
    case_check_from_wchat();
    case_read_options_ok();
    case_read_options_unavailable();
    case_read_options_defaults();
    case_read_options_dde();
    case_thang_dde();
    case_thang_cancel_esc();
    case_thang_register_decline();
    case_thang_register_accept();
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
