// Differential test: REDALERT/SESSION.CPP vs Rust (cnc_session), over the
// shared closure in cpp/extracted/session (sessionstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/session -isystem cpp/win32shim cpp/harness/session_diff.cpp cpp/extracted/session/session.cpp cpp/extracted/session/sessionstub.cpp rust/target/release/libcnc_session.a -lpthread -ldl -lm -o /tmp/cnc_session_diff
#define private public
#define protected public
#include "sessionstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_session_new(void);
void cnc_session_destroy(void *);
void cnc_session_one_time(void *);
void cnc_session_init(void *);
int cnc_session_create_connections(void *);
int cnc_session_am_i_master(void *);
void cnc_session_read_multiplayer_settings(void *);
void cnc_session_write_multiplayer_settings(void *);
void cnc_session_read_scenario_descriptions(void *);
void cnc_session_free_scenario_descriptions(void *);
void cnc_session_trap_object(void *);
unsigned long long cnc_session_compute_unique_id(void *);
int cnc_session_save_pipe(void *);
int cnc_session_load_straw(void *);
int cnc_session_save_ccfile(void *);
int cnc_session_load_ccfile(void *);
void cnc_session_snapshot(void *, long long *, int);
void cnc_session_record_reset(void);
void cnc_session_ini_set(const char *, const char *, const char *, const char *);
void cnc_session_file_set(const char *, int);
void cnc_session_find_add(const char *, const char *, const char *);
void cnc_session_straw_set(const char *, int);
void cnc_session_file_read_set(const char *, int);
void cnc_session_counterstrike_set(int);
void cnc_session_aftermath_set(int);
void cnc_session_house_set(int, int);
void cnc_session_player_set(int);
void cnc_session_session_maxplayers_set(int);
void cnc_session_trap_object_set(int, int, long long, long long);
void cnc_session_trap_count_set(int, int);
void cnc_session_set_field(void *, int, long long);
void cnc_session_players_add_node(void *, const char *, int, int, int, int, int);
void *cnc_session_new_multimission(const char *, const char *, const char *, int, int);
void cnc_session_destroy_multimission(void *);
void cnc_session_multimission_draw(void *, int, int, int, int, int, int);
int cnc_session_is_mission_counterstrike(const char *);
int cnc_session_is_mission_aftermath(const char *);
int cnc_session_is_mission_126x126(const char *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long hash_bytes(const unsigned char *p, int n) {
    unsigned long long h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + p[i];
    return (long long)h;
}
static long long trap_ptr_index(void *ptr) {
    if (!ptr) return -1;
    void *tables[6] = {Aircraft.Items, Anims.Items, Buildings.Items,
        Bullets.Items, Infantry.Items, Units.Items};
    for (int t = 0; t < 6; t++) {
        for (int i = 0; i < 8; i++) {
            void **tab = (void **)tables[t];
            if (tab[i] == ptr) return t * 16 + i;
        }
    }
    return -2;
}
static void snap_cpp(SessionClass *m, long long *out) {
    SessionStubRecord *r = CNC_SESSION_Record_Get();
    memset(out, 0, 130 * sizeof(long long));
    if (m) {
        out[0] = m->Type; out[1] = m->CommProtocol;
        out[2] = m->Options.ScenarioIndex; out[3] = m->Options.Bases;
        out[4] = m->Options.Credits; out[5] = m->Options.Tiberium;
        out[6] = m->Options.Goodies; out[7] = m->Options.Ghosts;
        out[8] = m->Options.UnitCount; out[9] = m->Options.AIPlayers;
        out[10] = (long long)m->UniqueID;
        out[11] = m->PrefColor; out[12] = m->ColorIdx; out[13] = m->House;
        out[14] = m->ObiWan; out[15] = m->Solo;
        out[16] = m->MaxPlayers; out[17] = m->NumPlayers;
        out[18] = (long long)m->MaxAhead; out[19] = (long long)m->FrameSendRate;
        out[20] = m->DesiredFrameRate; out[21] = m->LoadGame;
        out[22] = m->EmergencySave;
        out[23] = m->TrapFrame; out[24] = m->TrapObjType;
        out[25] = (long long)m->TrapCoord; out[26] = (long long)m->TrapTarget;
        out[27] = m->TrapCheckHeap; out[28] = m->TrapPrintCRC;
        out[29] = m->ScenarioFileLength; out[30] = m->RequestCount;
        out[31] = m->WWChat; out[32] = m->GamesPlayed; out[33] = m->NumScores;
        out[34] = m->Winner; out[35] = m->CurGame; out[36] = m->IsBridge;
        out[37] = m->NetProtect ? 1 : 0; out[38] = m->NetOpen ? 1 : 0;
        out[39] = m->MetaSize; out[40] = m->ModemService;
        out[41] = m->CurPhoneIdx;
        out[42] = m->SerialDefaults.Port; out[43] = m->SerialDefaults.IRQ;
        out[44] = m->SerialDefaults.Baud; out[45] = m->SerialDefaults.DialMethod;
        out[46] = m->SerialDefaults.InitStringIndex;
        out[47] = m->SerialDefaults.CallWaitStringIndex;
        out[48] = m->ModemType; out[49] = m->GPacketlen; out[50] = m->GProductID;
        out[51] = m->ProcessTimer; out[52] = m->ProcessTicks;
        out[53] = m->ProcessFrames;
        out[60] = m->TrapCell ? 0 : 1;
        out[63] = m->TrapObject.Ptr.All ? 0 : 1;
        out[64] = trap_ptr_index(m->TrapObject.Ptr.All);
        out[65] = hash_cstr(m->Handle); out[66] = hash_cstr(m->GameName);
        out[67] = hash_cstr(m->LastMessage);
        out[68] = hash_cstr(m->ScenarioFileName);
        out[69] = hash_cstr(m->RecordFile.Name);
        out[70] = hash_cstr(m->SerialDefaults.CallWaitString);
        out[71] = hash_cstr(m->SerialDefaults.ModemName);
        out[72] = hash_cstr(m->Options.ScenarioDescription);
        out[73] = hash_cstr(m->ScenarioDigest);
        out[74] = m->Scenarios.Count(); out[75] = m->Games.Count();
        out[76] = m->Players.Count(); out[77] = m->Chat.Count();
        out[78] = m->PhoneBook.Count(); out[79] = m->InitStrings.Count();
        for (int i = 0; i < 2; i++) {
            MultiMission *mm = m->Scenarios[i];
            if (mm && i < m->Scenarios.Count()) {
                out[120 + i * 5] = hash_cstr(mm->Description());
                out[121 + i * 5] = hash_cstr(mm->Get_Filename());
                out[122 + i * 5] = hash_cstr(mm->Get_Digest());
                out[123 + i * 5] = mm->Get_Official() ? 1 : 0;
                out[124 + i * 5] = mm->Get_Expansion() ? 1 : 0;
            }
        }
    }
    out[80] = SessionClass::CountMin[0]; out[81] = SessionClass::CountMin[1];
    out[82] = SessionClass::CountMax[0]; out[83] = SessionClass::CountMax[1];
    out[84] = r->PipePutCalls; out[85] = r->PipeLen;
    out[86] = hash_bytes(r->PipeData, r->PipeLen);
    out[87] = r->StrawGetCalls; out[88] = r->StrawPos;
    out[89] = r->FileWriteCalls; out[90] = r->FileWriteLen;
    out[91] = hash_bytes(r->FileWriteData, r->FileWriteLen);
    out[92] = r->FileReadCalls; out[93] = r->FileReadPos;
    out[94] = r->CCFileIsAvailableCalls; out[95] = r->IniLoadCalls;
    out[96] = r->FindFirstCalls; out[97] = r->FindNextCalls;
    out[98] = r->CSInstalledCalls; out[99] = r->AMInstalledCalls;
    out[100] = r->HouseAsPointerCalls; out[101] = r->LastHouseArg;
    out[102] = r->FillRectCalls; out[103] = r->LastFillColor;
    out[104] = r->ClipTextCalls; out[105] = r->LastClipFlags;
    out[106] = r->LastClipWidth; out[107] = r->LastClipSchemeShadow;
    out[108] = r->GetColorSchemeCalls;
    out[109] = hash_cstr(r->LastCCFileName);
    out[110] = hash_cstr(r->LastIniFile);
    out[111] = hash_cstr(r->LastFindPattern);
    out[112] = hash_cstr(r->LastClipText);
    out[113] = r->LastClipX; out[114] = r->LastClipY; out[115] = r->LastClipBack;
    out[116] = hash_cstr(SessionClass::GlobalPacketNames[0]);
    out[117] = hash_cstr(SessionClass::SerialPacketNames[0]);
    out[118] = hash_cstr(SessionClass::DialMethodCheck[0]);
    out[119] = hash_cstr(SessionClass::CallWaitStrings[0]);
}
static SessionClass *make_cpp(void) {
    static unsigned char buf[sizeof(SessionClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) SessionClass;
}
static void compare(const char *tag, SessionClass *cm, void *rm) {
    long long a[130], b[130];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_session_snapshot(rm, b, 130);
    char msg[160];
    for (int i = 0; i < 130; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_SESSION_Record_Reset();
    cnc_session_record_reset();
}
static void set_both(SessionClass *cm, void *rm, int field, long long value) {
    (void)cm; (void)rm; (void)field; (void)value;
    cnc_session_set_field(rm, field, value);
}
int main(void) {
    // Constructor defaults + empty/one-shot methods.
    {
        reset_both();
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        compare("ctor", cm, rm);
        CHECK(cm->MaxPlayers == 8 && cm->House == HOUSE_GOOD, "ctor-cpp");
        CHECK(cm->MetaSize == MAX_IPX_PACKET_SIZE, "ctor-meta-cpp");
        CHECK(cm->TrapFrame == 0x7fffffff, "ctor-trapframe-cpp");
        CHECK(cm->SerialDefaults.Port == 0x2f8, "ctor-port-cpp");
        CHECK(cm->NetProtect == true, "ctor-netprotect-cpp");
        cm->Init(); cnc_session_init(rm);
        cm->Read_MultiPlayer_Settings(); cnc_session_read_multiplayer_settings(rm);
        cm->Write_MultiPlayer_Settings(); cnc_session_write_multiplayer_settings(rm);
        CHECK(cm->Create_Connections() == 1, "create-conn-cpp");
        CHECK(cnc_session_create_connections(rm) == 1, "create-conn-rust");
        CHECK(cm->Compute_Unique_ID() == 1, "unique-id-cpp");
        CHECK(cnc_session_compute_unique_id(rm) == 1, "unique-id-rust");
        compare("empty-methods", cm, rm);
        cnc_session_destroy(rm);
    }
    // Am_I_Master over the global Session.MaxPlayers + PlayerPtr.
    {
        reset_both();
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        Session.MaxPlayers = 4; cnc_session_session_maxplayers_set(4);
        CHECK(cm->Am_I_Master() == false, "master-none-cpp");
        CHECK(cnc_session_am_i_master(rm) == 0, "master-none-rust");
        compare("master-none", cm, rm);
        CNC_SESSION_House_Set(HOUSE_MULTI2, 1); cnc_session_house_set(HOUSE_MULTI2, 1);
        CNC_SESSION_Player_Set(HOUSE_MULTI2); cnc_session_player_set(HOUSE_MULTI2);
        CHECK(cm->Am_I_Master() == true, "master-first-cpp");
        CHECK(cnc_session_am_i_master(rm) == 1, "master-first-rust");
        compare("master-first", cm, rm);
        CNC_SESSION_Player_Set(HOUSE_MULTI1); cnc_session_player_set(HOUSE_MULTI1);
        CHECK(cm->Am_I_Master() == false, "master-notfirst-cpp");
        CHECK(cnc_session_am_i_master(rm) == 0, "master-notfirst-rust");
        compare("master-notfirst", cm, rm);
        cnc_session_destroy(rm);
    }
    // Save/Load Pipe/Straw (FIXIT_MULTI_SAVE field set).
    {
        reset_both();
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        cm->PrefColor = (PlayerColorType)3; cnc_session_set_field(rm, 11, 3);
        cm->ColorIdx = (PlayerColorType)5; cnc_session_set_field(rm, 12, 5);
        cm->House = HOUSE_USSR; cnc_session_set_field(rm, 13, HOUSE_USSR);
        cm->NumPlayers = 4; cnc_session_set_field(rm, 17, 4);
        cm->Options.Bases = 1; cnc_session_set_field(rm, 3, 1);
        cm->Options.Credits = 5000; cnc_session_set_field(rm, 4, 5000);
        cm->Options.Tiberium = 1; cnc_session_set_field(rm, 5, 1);
        cm->Options.Goodies = 0; cnc_session_set_field(rm, 6, 0);
        cm->Options.Ghosts = 1; cnc_session_set_field(rm, 7, 1);
        cm->Options.UnitCount = 7; cnc_session_set_field(rm, 8, 7);
        cm->Options.AIPlayers = 2; cnc_session_set_field(rm, 9, 2);
        cm->ObiWan = 1; cnc_session_set_field(rm, 14, 1);
        cm->EmergencySave = 1; cnc_session_set_field(rm, 22, 1);
        cm->CommProtocol = COMM_PROTOCOL_SINGLE_E_COMP; cnc_session_set_field(rm, 1, 0);
        cm->MaxAhead = 9; cnc_session_set_field(rm, 18, 9);
        cm->FrameSendRate = 4; cnc_session_set_field(rm, 19, 4);
        cm->DesiredFrameRate = 30; cnc_session_set_field(rm, 20, 30);
        Pipe pipe; Straw straw;
        CHECK(cm->Save(pipe) == 1, "save-pipe-cpp");
        CHECK(cnc_session_save_pipe(rm) == 1, "save-pipe-rust");
        compare("save-pipe", cm, rm);
        unsigned char saved[2048];
        int saved_len = CNC_SESSION_Record_Get()->PipeLen;
        memcpy(saved, CNC_SESSION_Record_Get()->PipeData, saved_len);
        reset_both();
        CNC_SESSION_Straw_Set((const char *)saved, saved_len);
        cnc_session_straw_set((const char *)saved, saved_len);
        SessionClass *cm2 = make_cpp(); void *rm2 = cnc_session_new();
        CHECK(cm2->Load(straw) == 1, "load-straw-cpp");
        CHECK(cnc_session_load_straw(rm2) == 1, "load-straw-rust");
        compare("load-straw", cm2, rm2);
        cnc_session_destroy(rm); cnc_session_destroy(rm2);
    }
    // Save/Load CCFileClass (with Players nodes).
    {
        reset_both();
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        cm->Type = GAME_IPX; cnc_session_set_field(rm, 0, GAME_IPX);
        cm->CommProtocol = COMM_PROTOCOL_SINGLE_E_COMP; cnc_session_set_field(rm, 1, 0);
        cm->FrameSendRate = 7; cnc_session_set_field(rm, 19, 7);
        cm->PrefColor = (PlayerColorType)2; cnc_session_set_field(rm, 11, 2);
        cm->ColorIdx = (PlayerColorType)6; cnc_session_set_field(rm, 12, 6);
        cm->House = HOUSE_GREECE; cnc_session_set_field(rm, 13, HOUSE_GREECE);
        cm->NumPlayers = 3; cnc_session_set_field(rm, 17, 3);
        cm->Options.Bases = 1; cnc_session_set_field(rm, 3, 1);
        cm->Options.Credits = 12345; cnc_session_set_field(rm, 4, 12345);
        cm->Options.UnitCount = 9; cnc_session_set_field(rm, 8, 9);
        cm->Options.AIPlayers = 3; cnc_session_set_field(rm, 9, 3);
        cm->ObiWan = 0; cnc_session_set_field(rm, 14, 0);
        cm->EmergencySave = 1; cnc_session_set_field(rm, 22, 1);
        for (int i = 0; i < 2; i++) {
            NodeNameType *n = new NodeNameType;
            memset(n, 0, sizeof(*n));
            snprintf(n->Name, sizeof(n->Name), "P%d", i);
            n->Address = 100 + i; n->House = HOUSE_GREECE + i;
            n->Color = i; n->ID = HOUSE_MULTI1 + i; n->ProcessTime = -1;
            cm->Players.Add(n);
            char nm[16]; snprintf(nm, sizeof(nm), "P%d", i);
            cnc_session_players_add_node(rm, nm, 100 + i, HOUSE_GREECE + i, i,
                HOUSE_MULTI1 + i, -1);
        }
        CCFileClass savefile;
        CHECK(cm->Save(savefile) == 1, "save-ccfile-cpp");
        CHECK(cnc_session_save_ccfile(rm) == 1, "save-ccfile-rust");
        compare("save-ccfile", cm, rm);
        unsigned char saved[2048];
        int saved_len = CNC_SESSION_Record_Get()->FileWriteLen;
        memcpy(saved, CNC_SESSION_Record_Get()->FileWriteData, saved_len);
        reset_both();
        CNC_SESSION_FileRead_Set((const char *)saved, saved_len);
        cnc_session_file_read_set((const char *)saved, saved_len);
        SessionClass *cm2 = make_cpp(); void *rm2 = cnc_session_new();
        CCFileClass loadfile;
        CHECK(cm2->Load(loadfile) == 1, "load-ccfile-cpp");
        CHECK(cnc_session_load_ccfile(rm2) == 1, "load-ccfile-rust");
        compare("load-ccfile", cm2, rm2);
        cnc_session_destroy(rm); cnc_session_destroy(rm2);
    }
    // Read/Free_Scenario_Descriptions over scripted PKT/MPR scan.
    {
        reset_both();
        CNC_SESSION_File_Set("MISSIONS.PKT", 1); cnc_session_file_set("MISSIONS.PKT", 1);
        CNC_SESSION_Ini_Set("MISSIONS.PKT", "Missions", "SCM01.MPR", "Alpha Map");
        cnc_session_ini_set("MISSIONS.PKT", "Missions", "SCM01.MPR", "Alpha Map");
        CNC_SESSION_Ini_Set("MISSIONS.PKT", "Missions", "SCM25.MPR", "Bravo Map");
        cnc_session_ini_set("MISSIONS.PKT", "Missions", "SCM25.MPR", "Bravo Map");
        CNC_SESSION_Ini_Set("MISSIONS.PKT", "Missions", "SCMJGEA.MPR", "Charlie");
        cnc_session_ini_set("MISSIONS.PKT", "Missions", "SCMJGEA.MPR", "Charlie");
        CNC_SESSION_Find_Add("*.PKT", "EXTRA.PKT", "EXTRA.PKT");
        cnc_session_find_add("*.PKT", "EXTRA.PKT", "EXTRA.PKT");
        CNC_SESSION_Ini_Set("EXTRA.PKT", "Missions", "SCM99.MPR", "Extra Map");
        cnc_session_ini_set("EXTRA.PKT", "Missions", "SCM99.MPR", "Extra Map");
        CNC_SESSION_Counterstrike_Set(1); cnc_session_counterstrike_set(1);
        CNC_SESSION_File_Set("CSTRIKE.PKT", 1); cnc_session_file_set("CSTRIKE.PKT", 1);
        CNC_SESSION_Ini_Set("CSTRIKE.PKT", "Missions", "SCM26.MPR", "CS Map");
        cnc_session_ini_set("CSTRIKE.PKT", "Missions", "SCM26.MPR", "CS Map");
        CNC_SESSION_Aftermath_Set(1); cnc_session_aftermath_set(1);
        CNC_SESSION_File_Set("AFTMATH.PKT", 1); cnc_session_file_set("AFTMATH.PKT", 1);
        CNC_SESSION_Ini_Set("AFTMATH.PKT", "Missions", "SCMAAA.MPR", "AM Map");
        cnc_session_ini_set("AFTMATH.PKT", "Missions", "SCMAAA.MPR", "AM Map");
        CNC_SESSION_Find_Add("*.MPR", "LOOSE1.MPR", "LOOSE1.MPR");
        cnc_session_find_add("*.MPR", "LOOSE1.MPR", "LOOSE1.MPR");
        CNC_SESSION_Ini_Set("LOOSE1.MPR", "Basic", "Name", "Loose One");
        cnc_session_ini_set("LOOSE1.MPR", "Basic", "Name", "Loose One");
        CNC_SESSION_Ini_Set("LOOSE1.MPR", "Digest", "1", "digest123");
        cnc_session_ini_set("LOOSE1.MPR", "Digest", "1", "digest123");
        CNC_SESSION_Ini_Set("LOOSE1.MPR", "Basic", "Official", "1");
        cnc_session_ini_set("LOOSE1.MPR", "Basic", "Official", "1");
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        cm->Read_Scenario_Descriptions(); cnc_session_read_scenario_descriptions(rm);
        compare("read-scenarios", cm, rm);
        CHECK(cm->Scenarios.Count() == 7, "scenario-count-cpp");
        cm->Free_Scenario_Descriptions(); cnc_session_free_scenario_descriptions(rm);
        compare("free-scenarios", cm, rm);
        cnc_session_destroy(rm);
    }
    // Trap_Object: by type+coord, by target, RTTI_NONE search, miss.
    {
        reset_both();
        for (int t = 0; t < 6; t++) {
            CNC_SESSION_TrapCount_Set(t, 3); cnc_session_trap_count_set(t, 3);
        }
        CNC_SESSION_TrapObject_Set(5, 1, 0x2222, 5); cnc_session_trap_object_set(5, 1, 0x2222, 5);
        CNC_SESSION_TrapObject_Set(5, 2, 0x1111, 7); cnc_session_trap_object_set(5, 2, 0x1111, 7);
        CNC_SESSION_TrapObject_Set(0, 1, 0x3333, 9); cnc_session_trap_object_set(0, 1, 0x3333, 9);
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        cm->TrapObjType = RTTI_UNIT; cnc_session_set_field(rm, 24, RTTI_UNIT);
        cm->TrapCoord = 0x1111; cnc_session_set_field(rm, 25, 0x1111);
        cm->TrapTarget = 999; cnc_session_set_field(rm, 26, 999);
        cm->Trap_Object(); cnc_session_trap_object(rm);
        compare("trap-unit-coord", cm, rm);
        cm->TrapCoord = 0x9999; cnc_session_set_field(rm, 25, 0x9999);
        cm->TrapTarget = 5; cnc_session_set_field(rm, 26, 5);
        cm->Trap_Object(); cnc_session_trap_object(rm);
        compare("trap-unit-target", cm, rm);
        cm->TrapObjType = RTTI_NONE; cnc_session_set_field(rm, 24, RTTI_NONE);
        cm->TrapCoord = 0x3333; cnc_session_set_field(rm, 25, 0x3333);
        cm->TrapTarget = 999; cnc_session_set_field(rm, 26, 999);
        cm->Trap_Object(); cnc_session_trap_object(rm);
        compare("trap-none-search", cm, rm);
        cm->TrapCoord = 0x7777; cnc_session_set_field(rm, 25, 0x7777);
        cm->Trap_Object(); cnc_session_trap_object(rm);
        compare("trap-miss", cm, rm);
        cnc_session_destroy(rm);
    }
    // MultiMission ctor/setters via Draw_It branches.
    {
        reset_both();
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        MultiMission *mm = new MultiMission("SCM01.MPR", "Draw Desc", NULL, true, false);
        void *mmr = cnc_session_new_multimission("SCM01.MPR", "Draw Desc", NULL, 1, 0);
        mm->Draw_It(0, 10, 20, 100, 16, true, TPF_6PT_GRAD);
        cnc_session_multimission_draw(mmr, 10, 20, 100, 16, 1, TPF_6PT_GRAD);
        compare("draw-selected-grad", cm, rm);
        mm->Draw_It(0, 10, 20, 100, 16, false, TPF_6PT_GRAD);
        cnc_session_multimission_draw(mmr, 10, 20, 100, 16, 0, TPF_6PT_GRAD);
        compare("draw-unselected-grad", cm, rm);
        mm->Draw_It(0, 10, 20, 100, 16, false, (TextPrintType)(TPF_6PT_GRAD | TPF_USE_GRAD_PAL));
        cnc_session_multimission_draw(mmr, 10, 20, 100, 16, 0, TPF_6PT_GRAD | TPF_USE_GRAD_PAL);
        compare("draw-gradpal", cm, rm);
        mm->Draw_It(0, 10, 20, 100, 16, true, (TextPrintType)TPF_8POINT_T);
        cnc_session_multimission_draw(mmr, 10, 20, 100, 16, 1, TPF_8POINT_T);
        compare("draw-plain-selected", cm, rm);
        mm->Draw_It(0, 10, 20, 100, 16, false, (TextPrintType)TPF_8POINT_T);
        cnc_session_multimission_draw(mmr, 10, 20, 100, 16, 0, TPF_8POINT_T);
        compare("draw-plain-unselected", cm, rm);
        delete mm;
        cnc_session_destroy_multimission(mmr);
        cnc_session_destroy(rm);
    }
    // Is_Mission_* free functions.
    {
        struct Case { const char *name; int cs, am, big; };
        Case cases[] = {
            {"SCM001.MPR", 0, 0, 0}, {"SCM025.MPR", 1, 0, 0},
            {"SCM25.MPR", 1, 0, 0}, {"SCM01.MPR", 0, 0, 0},
            {"SCMJGEA.MPR", 0, 1, 0}, {"SCMKAA.MPR", 0, 1, 1},
            {"SCMM99.MPR", 0, 0, 0},
        };
        for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
            char msg[128];
            snprintf(msg, sizeof(msg), "cs-%s", cases[i].name);
            CHECK((Is_Mission_Counterstrike((char *)cases[i].name) ? 1 : 0) == cases[i].cs, msg);
            CHECK(cnc_session_is_mission_counterstrike(cases[i].name) == cases[i].cs, msg);
            snprintf(msg, sizeof(msg), "am-%s", cases[i].name);
            CHECK((Is_Mission_Aftermath((char *)cases[i].name) ? 1 : 0) == cases[i].am, msg);
            CHECK(cnc_session_is_mission_aftermath(cases[i].name) == cases[i].am, msg);
            snprintf(msg, sizeof(msg), "126-%s", cases[i].name);
            CHECK((Is_Mission_126x126((char *)cases[i].name) ? 1 : 0) == cases[i].big, msg);
            CHECK(cnc_session_is_mission_126x126(cases[i].name) == cases[i].big, msg);
        }
    }
    // One_Time with no scenario files available.
    {
        reset_both();
        CNC_SESSION_File_Set("MISSIONS.PKT", 0); cnc_session_file_set("MISSIONS.PKT", 0);
        SessionClass *cm = make_cpp(); void *rm = cnc_session_new();
        cm->One_Time(); cnc_session_one_time(rm);
        compare("one-time", cm, rm);
        CHECK(cm->UniqueID == 1, "one-time-id-cpp");
        cnc_session_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
