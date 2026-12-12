// Differential test: TIBERIANDAWN/QUEUE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/queue_td -isystem cpp/win32shim \
//   cpp/harness/queue_td_diff.cpp cpp/extracted/queue_td/queue.cpp \
//   cpp/extracted/queue_td/queuestub.cpp \
//   rust/target/release/libcnc_queue_td.a -lpthread -ldl -lm -o /tmp/cnc_queue_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include "queue.h"
extern "C" {
void cnc_queue_td_reset_all(void);
void cnc_queue_td_lists_reset(void);
void cnc_queue_td_set_frame(int);
int cnc_queue_td_get_frame(void);
void cnc_queue_td_set_game_active(int);
int cnc_queue_td_get_game_active(void);
void cnc_queue_td_set_scenario_crc(unsigned long);
unsigned long cnc_queue_td_get_scenario_crc(void);
void cnc_queue_td_set_special_dialog(int);
void cnc_queue_td_set_player_house(int);
int cnc_queue_td_get_player_house_id(void);
void cnc_queue_td_house_set(int,int,int,int,const char*);
void cnc_queue_td_house_get(int,int*,int*,int*,char*,int);
void cnc_queue_td_globals_set(int,int,int,int,int,int,int,int,int,int,int,int,int);
void cnc_queue_td_globals_get(int*,int*,int*,int*,int*,int*,int*);
void cnc_queue_td_set_mplayer_id(int,int);
void cnc_queue_td_set_mplayer_house(int,int);
void cnc_queue_td_set_mplayer_name(int,const char*);
void cnc_queue_td_set_their_process_time(int,int);
void cnc_queue_td_set_meta(void*,int);
void cnc_queue_td_set_new_max_ahead(int,int);
void cnc_queue_td_set_options_game_speed(int);
void cnc_queue_td_conn_setup(int,const int*);
void cnc_queue_td_conn_push_incoming(const void*,int,int);
void cnc_queue_td_conn_clear_incoming(void);
int cnc_queue_td_conn_num_connections(void);
int cnc_queue_td_conn_service_count(void);
int cnc_queue_td_conn_send_count(void);
int cnc_queue_td_conn_last_send_len(void);
int cnc_queue_td_conn_last_ack(void);
int cnc_queue_td_conn_sent_bytes(void*,int);
void cnc_queue_td_set_response_time(unsigned long);
void cnc_queue_td_set_private_num_send(int);
void cnc_queue_td_conn_get_timing(unsigned long*,int*,unsigned long*);
void cnc_queue_td_keyboard_set(int,int,int,int);
void cnc_queue_td_mouse_set(int,int);
int cnc_queue_td_call_back_count(void);
int cnc_queue_td_reconnect_dialog_count(void);
int cnc_queue_td_reconnect_dialog_last(int*,int*,int*,int*);
int cnc_queue_td_destroy_conn_count(void);
int cnc_queue_td_mono_enable_count(void);
int cnc_queue_td_mono_disable_count(void);
int cnc_queue_td_mono_is_enabled(void);
int cnc_queue_td_mono_print_count(void);
int cnc_queue_td_mono_last_text(char*,int);
int cnc_queue_td_msgbox_count(void);
int cnc_queue_td_msgbox_last(void);
int cnc_queue_td_debugstring_count(void);
int cnc_queue_td_debugstring_last(char*,int);
int cnc_queue_td_keyboard_process_count(void);
int cnc_queue_td_keyboard_process_last(void);
int cnc_queue_td_erase_mouse_count(void);
int cnc_queue_td_stats_count(void);
void cnc_queue_td_set_surfaces_restored(int);
int cnc_queue_td_get_surfaces_restored(void);
void cnc_queue_td_rec_file_reset(void);
void cnc_queue_td_rec_file_rewind(void);
int cnc_queue_td_rec_file_len(void);
int cnc_queue_td_rec_file_bytes(void*,int);
void cnc_queue_td_exec_record_reset(void);
int cnc_queue_td_exec_count(void);
int cnc_queue_td_exec_type(int);
int cnc_queue_td_exec_frame(int);
int cnc_queue_td_exec_id(int);
int cnc_queue_td_exec_whom(int);
int cnc_queue_td_exec_mission(int);
int cnc_queue_td_exec_mplayer_id(int);
void cnc_queue_td_heap_clear(void);
void cnc_queue_td_heap_add_infantry(void*);
void cnc_queue_td_heap_add_unit(void*);
void cnc_queue_td_heap_add_building(void*);
int cnc_queue_td_map_input_count(void);
int cnc_queue_td_map_render_count(void);
int cnc_queue_td_map_redraw_count(void);
void cnc_queue_td_map_input_set(int,int,int);
int cnc_queue_td_out_count(void);
int cnc_queue_td_do_count(void);
int cnc_queue_td_out_type(int);
int cnc_queue_td_do_type(int);
unsigned int cnc_queue_td_out_frame(int);
unsigned int cnc_queue_td_do_frame(int);
unsigned int cnc_queue_td_out_id(int);
unsigned int cnc_queue_td_do_id(int);
int cnc_queue_td_out_executed(int);
int cnc_queue_td_do_executed(int);
int cnc_queue_td_out_whom(int);
int cnc_queue_td_do_whom(int);
int cnc_queue_td_out_mission(int);
int cnc_queue_td_do_mission(int);
int cnc_queue_td_out_target(int);
int cnc_queue_td_do_target(int);
int cnc_queue_td_out_dest(int);
int cnc_queue_td_do_dest(int);
int cnc_queue_td_out_mplayer_id(int);
int cnc_queue_td_do_mplayer_id(int);
unsigned long cnc_queue_td_do_crc(int);
int cnc_queue_td_do_cmd_count(int);
int cnc_queue_td_do_delay(int);
void cnc_queue_td_do_add_raw(int,unsigned int,unsigned int,int,int);
void cnc_queue_td_out_add_raw(int,unsigned int,unsigned int,int,int);
void cnc_queue_td_do_set_frame_info(int,unsigned long,int,int);
void cnc_queue_td_event_write_fields(void*,int,unsigned int,unsigned int,int,int,int,int,int,int);
void cnc_queue_td_event_read_fields(const void*,int*,unsigned int*,unsigned int*,int*,int*,int*,int*,int*,int*);
bool cnc_queue_td_mission(unsigned short,MissionType,unsigned short,unsigned short);
bool cnc_queue_td_options(void);
bool cnc_queue_td_exit(void);
void cnc_queue_td_ai(void);
int cnc_queue_td_add_uncompressed_events(void*,int,int,int,int);
int cnc_queue_td_add_compressed_events(void*,int,int,int,int);
int cnc_queue_td_extract_uncompressed_events(void*,int);
int cnc_queue_td_extract_compressed_events(void*,int);
void cnc_queue_td_add_crc(unsigned long*,unsigned long);
void cnc_queue_td_print_crcs(EventClass*);
void cnc_queue_td_dump_packet_too_late(EventClass*);
int cnc_queue_td_event_size(void);
int cnc_queue_td_event_length_of(int);
int cnc_queue_td_event_data_offset(void);
int cnc_queue_td_frameinfo_size(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static char msgbuf[256];
static void reset_both(void) {
    CNC_Queue_ResetAll();
    cnc_queue_td_reset_all();
}
static void setup_player(void) {
    // PlayerPtr = HouseObjs[MULTI1=4] -> Houses.ID(PlayerPtr) == 4.
    CNC_Queue_SetPlayerHouse(4); cnc_queue_td_set_player_house(4);
}
static void cmp_out_event(int i, const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] type", tag, i);
    CHECK(CNC_Queue_OutType(i) == cnc_queue_td_out_type(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] frame", tag, i);
    CHECK(CNC_Queue_OutFrame(i) == cnc_queue_td_out_frame(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] id", tag, i);
    CHECK(CNC_Queue_OutId(i) == cnc_queue_td_out_id(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] whom", tag, i);
    CHECK(CNC_Queue_OutWhom(i) == cnc_queue_td_out_whom(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] mission", tag, i);
    CHECK(CNC_Queue_OutMission(i) == cnc_queue_td_out_mission(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] target", tag, i);
    CHECK(CNC_Queue_OutTarget(i) == cnc_queue_td_out_target(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] dest", tag, i);
    CHECK(CNC_Queue_OutDest(i) == cnc_queue_td_out_dest(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] mplayer", tag, i);
    CHECK(CNC_Queue_OutMPlayerId(i) == cnc_queue_td_out_mplayer_id(i), msgbuf);
}
static void cmp_do_event(int i, const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] type", tag, i);
    CHECK(CNC_Queue_DoType(i) == cnc_queue_td_do_type(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] frame", tag, i);
    CHECK(CNC_Queue_DoFrame(i) == cnc_queue_td_do_frame(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] id", tag, i);
    CHECK(CNC_Queue_DoId(i) == cnc_queue_td_do_id(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] whom", tag, i);
    CHECK(CNC_Queue_DoWhom(i) == cnc_queue_td_do_whom(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] mission", tag, i);
    CHECK(CNC_Queue_DoMission(i) == cnc_queue_td_do_mission(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] target", tag, i);
    CHECK(CNC_Queue_DoTarget(i) == cnc_queue_td_do_target(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] dest", tag, i);
    CHECK(CNC_Queue_DoDest(i) == cnc_queue_td_do_dest(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] executed", tag, i);
    CHECK(CNC_Queue_DoExecuted(i) == cnc_queue_td_do_executed(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] mplayer", tag, i);
    CHECK(CNC_Queue_DoMPlayerId(i) == cnc_queue_td_do_mplayer_id(i), msgbuf);
}
static void cmp_exec(const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s exec count", tag);
    CHECK(CNC_Queue_ExecCount() == cnc_queue_td_exec_count(), msgbuf);
    int n = CNC_Queue_ExecCount();
    if (n > cnc_queue_td_exec_count()) n = cnc_queue_td_exec_count();
    for (int i = 0; i < n; i++) {
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] type", tag, i);
        CHECK(CNC_Queue_ExecType(i) == cnc_queue_td_exec_type(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] frame", tag, i);
        CHECK(CNC_Queue_ExecFrame(i) == cnc_queue_td_exec_frame(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] id", tag, i);
        CHECK(CNC_Queue_ExecId(i) == cnc_queue_td_exec_id(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] whom", tag, i);
        CHECK(CNC_Queue_ExecWhom(i) == cnc_queue_td_exec_whom(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] mission", tag, i);
        CHECK(CNC_Queue_ExecMission(i) == cnc_queue_td_exec_mission(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] mplayer", tag, i);
        CHECK(CNC_Queue_ExecMPlayerId(i) == cnc_queue_td_exec_mplayer_id(i), msgbuf);
    }
}
static char *read_file(const char *path, char *buf, int cap) {
    FILE *f = std::fopen(path, "rb");
    if (!f) return 0;
    int n = (int)std::fread(buf, 1, cap - 1, f);
    std::fclose(f);
    buf[n] = '\0';
    return buf;
}
static void cmp_files(const char *tag, const char *path) {
    static char fileC[65536], fileR[65536];
    char *gotC = read_file(path, fileC, sizeof fileC);
    std::snprintf(msgbuf, sizeof msgbuf, "%s cpp exists", tag);
    CHECK(gotC != 0, msgbuf);
    std::remove(path);
    // Rust side is produced by the caller before invoking cmp_files again;
    // this helper is only used via the two-phase pattern below.
    (void)fileR;
}
int main(void) {
    // --- Add_CRC pure math ---
    {
        cnc_ulong a = 0x80000000UL; unsigned long b = 0x80000000UL; // C++ side pinned u32; Rust ABI stays unsigned long
        const unsigned long vals[] = {0UL, 5UL, 0xFFFFFFFFUL, 12345UL, 0x7FFFFFFFUL};
        for (int i = 0; i < 5; i++) {
            Add_CRC(&a, vals[i]);
            cnc_queue_td_add_crc(&b, vals[i]);
            CHECK(a == b, "add_crc sequence");
        }
        cnc_ulong c = 0x80000000UL;
        Add_CRC(&c, 0UL);
        CHECK(c == 1UL, "add_crc hibit"); // pinned u32: (0x80000000<<1) wraps to 0, plus hibit 1
    }
    // --- EventLength table (skip SPECIAL=19: SpecialClass layout differs) ---
    for (int i = 0; i < EventClass::LAST_EVENT; i++) {
        if (i == EventClass::SPECIAL) continue;
        std::snprintf(msgbuf, sizeof msgbuf, "eventlength[%d] cpp=%d rs=%d", i, (int)EventClass::EventLength[i], cnc_queue_td_event_length_of(i));
        CHECK((int)EventClass::EventLength[i] == cnc_queue_td_event_length_of(i), msgbuf);
    }
    // --- Queue_Mission / Options / Exit into OutList ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_td_set_frame(10);
        bool rc1 = Queue_Mission((TARGET)0x1234, MISSION_MOVE, (TARGET)0x5678, (TARGET)0x9ABC);
        bool rr1 = cnc_queue_td_mission(0x1234, MISSION_MOVE, 0x5678, 0x9ABC);
        CHECK(rc1 == rr1 && rc1, "queue_mission ret");
        bool rc3 = Queue_Options();
        bool rr3 = cnc_queue_td_options();
        CHECK(rc3 == rr3 && rc3, "queue_options ret");
        bool rc4 = Queue_Exit();
        bool rr4 = cnc_queue_td_exit();
        CHECK(rc4 == rr4 && rc4, "queue_exit ret");
        CHECK(CNC_Queue_OutCount() == 3 && cnc_queue_td_out_count() == 3, "out count 3");
        for (int i = 0; i < 3; i++) cmp_out_event(i, "queue");
        CHECK(CNC_Queue_OutType(0) == EventClass::MEGAMISSION, "mission type");
        CHECK(CNC_Queue_OutType(1) == EventClass::OPTIONS, "options type");
        CHECK(CNC_Queue_OutType(2) == EventClass::EXIT, "exit type");
        CHECK(CNC_Queue_OutFrame(0) == 10 && CNC_Queue_OutId(0) == 4, "mission frame/id (Houses.ID)");
        CHECK(CNC_Queue_OutMPlayerId(0) == 0, "mission mplayerid zero from ctor");
    }
    // --- OutList full: 257th mission fails ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(1); cnc_queue_td_set_frame(1);
        int ctrue = 0, rtrue = 0;
        for (int i = 0; i < 257; i++) {
            if (Queue_Mission((TARGET)i, MISSION_MOVE, 0, 0)) ctrue++;
            if (cnc_queue_td_mission((TARGET)i, MISSION_MOVE, 0, 0)) rtrue++;
        }
        CHECK(ctrue == rtrue && ctrue == 256, "outlist full 256");
    }
    // --- Queue_AI normal (TD fast path executes all due events) ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_td_set_frame(10);
        Queue_Mission((TARGET)0x100, MISSION_MOVE, (TARGET)0x200, (TARGET)0x300);
        cnc_queue_td_mission(0x100, MISSION_MOVE, 0x200, 0x300);
        Queue_Options();
        cnc_queue_td_options();
        CNC_Queue_ExecRecordReset(); cnc_queue_td_exec_record_reset();
        Queue_AI();
        cnc_queue_td_ai();
        CHECK(CNC_Queue_OutCount() == 0 && cnc_queue_td_out_count() == 0, "normal out drained");
        CHECK(CNC_Queue_DoCount() == 0 && cnc_queue_td_do_count() == 0, "normal do cleaned");
        cmp_exec("normal");
        CHECK(CNC_Queue_ExecCount() == 2, "normal exec 2");
    }
    // --- Add_Uncompressed_Events (sets ID + MPlayerID) ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(20); cnc_queue_td_set_frame(20);
        CNC_Queue_GlobalsSet(GAME_NORMAL,0,0,0,0,1,0,0,0,7,0,0,0);
        cnc_queue_td_globals_set(GAME_NORMAL,0,0,0,0,1,0,0,0,7,0,0,0);
        Queue_Mission((TARGET)0xAAAA, MISSION_GUARD, (TARGET)0xBBBB, (TARGET)0xCCCC);
        cnc_queue_td_mission(0xAAAA, MISSION_GUARD, 0xBBBB, 0xCCCC);
        Queue_Options();
        cnc_queue_td_options();
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int sc = Add_Uncompressed_Events(bufC, (int)sizeof bufC, 5, 0, 10);
        int sr = cnc_queue_td_add_uncompressed_events(bufR, (int)sizeof bufR, 5, 0, 10);
        CHECK(sc == (int)(2 * sizeof(EventClass)), "uncompressed cpp size");
        CHECK(sr == 2 * cnc_queue_td_event_size(), "uncompressed rs size");
        CHECK(CNC_Queue_DoCount() == 2 && cnc_queue_td_do_count() == 2, "uncompressed do 2");
        for (int i = 0; i < 2; i++) cmp_do_event(i, "uncompressed");
        CHECK(CNC_Queue_DoFrame(0) == 25 && CNC_Queue_DoId(0) == 4 && CNC_Queue_DoMPlayerId(0) == 7, "uncompressed frame/id/mplayer");
        int tc, tr, mpc, mpr; unsigned int fc, fr, ic, ir; int ec, er, wc, wr, mc, mr, tac, tar, dc, dr;
        CNC_Queue_EventReadFields(bufC, &tc, &fc, &ic, &mpc, &ec, &wc, &mc, &tac, &dc);
        cnc_queue_td_event_read_fields(bufR, &tr, &fr, &ir, &mpr, &er, &wr, &mr, &tar, &dr);
        CHECK(tc == tr && fc == fr && ic == ir && mpc == mpr && wc == wr && mc == mr && tac == tar && dc == dr, "uncompressed buf event0");
        // too small
        reset_both(); setup_player();
        CNC_Queue_SetFrame(20); cnc_queue_td_set_frame(20);
        Queue_Mission((TARGET)1, MISSION_MOVE, 0, 0);
        cnc_queue_td_mission(1, MISSION_MOVE, 0, 0);
        int sc2 = Add_Uncompressed_Events(bufC, 4, 5, 0, 10);
        int sr2 = cnc_queue_td_add_uncompressed_events(bufR, 4, 5, 0, 10);
        CHECK(sc2 == 0 && sr2 == 0, "uncompressed small ret");
        CHECK(CNC_Queue_OutCount() == 1 && cnc_queue_td_out_count() == 1, "uncompressed small out kept");
    }
    // --- Extract_Uncompressed_Events (FRAMESYNC skipped) ---
    {
        reset_both(); setup_player();
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int esC = (int)sizeof(EventClass), esR = cnc_queue_td_event_size();
        CNC_Queue_EventWriteFields(bufC, EventClass::FRAMESYNC, 30, 4, 7, 0, 0x11, 0, 0, 0);
        CNC_Queue_EventWriteFields(bufC + esC, EventClass::MEGAMISSION, 31, 4, 7, 1, 0x1234, MISSION_MOVE, 0x5678, 0x9ABC);
        CNC_Queue_EventWriteFields(bufC + 2 * esC, EventClass::OPTIONS, 32, 4, 7, 0, 0, 0, 0, 0);
        cnc_queue_td_event_write_fields(bufR, EventClass::FRAMESYNC, 30, 4, 7, 0, 0x11, 0, 0, 0);
        cnc_queue_td_event_write_fields(bufR + esR, EventClass::MEGAMISSION, 31, 4, 7, 1, 0x1234, MISSION_MOVE, 0x5678, 0x9ABC);
        cnc_queue_td_event_write_fields(bufR + 2 * esR, EventClass::OPTIONS, 32, 4, 7, 0, 0, 0, 0, 0);
        int nc = Extract_Uncompressed_Events(bufC, 3 * esC);
        int nr = cnc_queue_td_extract_uncompressed_events(bufR, 3 * esR);
        CHECK(nc == 2 && nr == 2, "extract uncompressed count");
        for (int i = 0; i < 2; i++) cmp_do_event(i, "extractu");
        CHECK(CNC_Queue_DoExecuted(0) == 0, "extractu executed cleared");
    }
    // --- Add_Compressed_Events + Extract_Compressed_Events roundtrip ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(40); cnc_queue_td_set_frame(40);
        CNC_Queue_GlobalsSet(GAME_NORMAL,0,0,0,2,1,0,0,0,7,0,0,0);
        cnc_queue_td_globals_set(GAME_NORMAL,0,0,0,2,1,0,0,0,7,0,0,0);
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int hdrC = CNC_Queue_EventDataOffset() + CNC_Queue_FrameInfoSize();
        int hdrR = cnc_queue_td_event_data_offset() + cnc_queue_td_frameinfo_size();
        CNC_Queue_EventWriteFields(bufC, EventClass::FRAMEINFO, 45, 4, 7, 0, 0, 0, 0, 0);
        cnc_queue_td_event_write_fields(bufR, EventClass::FRAMEINFO, 45, 4, 7, 0, 0, 0, 0, 0);
        Queue_Mission((TARGET)0x1001, MISSION_MOVE, (TARGET)0x2002, (TARGET)0x3003);
        Queue_Mission((TARGET)0x1002, MISSION_MOVE, (TARGET)0x2002, (TARGET)0x3003);
        Queue_Options();
        cnc_queue_td_mission(0x1001, MISSION_MOVE, 0x2002, 0x3003);
        cnc_queue_td_mission(0x1002, MISSION_MOVE, 0x2002, 0x3003);
        cnc_queue_td_options();
        int sc = Add_Compressed_Events(bufC, (int)sizeof bufC, 5, hdrC, 10);
        int sr = cnc_queue_td_add_compressed_events(bufR, (int)sizeof bufR, 5, hdrR, 10);
        CHECK(sc > hdrC && sr > hdrR, "compressed size grows");
        CHECK(CNC_Queue_DoCount() == 3 && cnc_queue_td_do_count() == 3, "compressed do transfer");
        for (int i = 0; i < 3; i++) cmp_do_event(i, "compressed-add");
        CHECK(((unsigned char*)bufC)[hdrC] == (unsigned char)EventClass::MEGAMISSION, "compressed cpp first type byte");
        CHECK(((unsigned char*)bufR)[hdrR] == (unsigned char)EventClass::MEGAMISSION, "compressed rs first type byte");
        CNC_Queue_ListsReset(); cnc_queue_td_lists_reset();
        int nc = Extract_Compressed_Events(bufC, sc);
        int nr = cnc_queue_td_extract_compressed_events(bufR, sr);
        CHECK(nc == 4 && nr == 4, "extract compressed count");
        for (int i = 0; i < 4; i++) cmp_do_event(i, "extractc");
        CHECK(CNC_Queue_DoType(0) == EventClass::FRAMEINFO, "extractc first frameinfo");
        CHECK(CNC_Queue_DoWhom(1) == 0x1001 && CNC_Queue_DoWhom(2) == 0x1002, "extractc whoms expanded");
        CHECK(CNC_Queue_DoMPlayerId(1) == 7 && CNC_Queue_DoMPlayerId(2) == 7, "extractc mplayer from header");
        CHECK(CNC_Queue_DebugStringCount() == cnc_queue_td_debugstring_count(), "extractc debugstring count");
    }
    // --- Print_CRCs writes CRC05.TXT (Frame=37) with heap objects ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(37); cnc_queue_td_set_frame(37);
        static InfantryTypeClass infType; infType.Type = 5;
        static InfantryClass inf;
        inf.Coord = 0x1234; inf.PrimaryFacing = FACING_E; inf.Mission = MISSION_MOVE;
        inf.Class = &infType; inf.IOwner = HOUSE_MULTI1; inf.IRTTI = RTTI_INFANTRY; inf.IType = 5;
        static UnitTypeClass unitType; unitType.Type = 9;
        static UnitClass unit;
        unit.Coord = 0x5678; unit.PrimaryFacing = FACING_N; unit.SecondaryFacing = FACING_S;
        unit.Mission = MISSION_ATTACK; unit.Class = &unitType; unit.IOwner = HOUSE_MULTI1;
        unit.IRTTI = RTTI_UNIT; unit.IType = 9;
        static BuildingTypeClass bldType; bldType.Type = 3;
        static BuildingClass bld;
        bld.Coord = 0x9ABC; bld.PrimaryFacing = FACING_W; bld.Mission = MISSION_GUARD;
        bld.Class = &bldType; bld.IOwner = HOUSE_MULTI2; bld.IRTTI = RTTI_BUILDING; bld.IType = 3;
        CNC_Queue_HeapAddInfantry(&inf); CNC_Queue_HeapAddUnit(&unit); CNC_Queue_HeapAddBuilding(&bld);
        cnc_queue_td_heap_add_infantry(&inf); cnc_queue_td_heap_add_unit(&unit); cnc_queue_td_heap_add_building(&bld);
        CNC_Queue_HouseSet(HOUSE_MULTI1, 1, 0, 2, "Multi1");
        cnc_queue_td_house_set(HOUSE_MULTI1, 1, 0, 2, "Multi1");
        static char fileC[65536], fileR[65536];
        std::srand(1);
        Print_CRCs(0);
        char *gotC = read_file("CRC05.TXT", fileC, sizeof fileC);
        CHECK(gotC != 0, "print_crcs cpp file");
        std::remove("CRC05.TXT");
        char monoC[512]; CNC_Queue_MonoLastText(monoC, sizeof monoC);
        std::srand(1);
        cnc_queue_td_print_crcs(0);
        char *gotR = read_file("CRC05.TXT", fileR, sizeof fileR);
        CHECK(gotR != 0, "print_crcs rs file");
        std::remove("CRC05.TXT");
        char monoR[512]; cnc_queue_td_mono_last_text(monoR, sizeof monoR);
        if (gotC && gotR) {
            int lc = (int)std::strlen(fileC), lr = (int)std::strlen(fileR);
            int diff = -1;
            for (int i = 0; i < lc && i < lr; i++) if (fileC[i] != fileR[i]) { diff = i; break; }
            std::snprintf(msgbuf, sizeof msgbuf, "print_crcs equal lenC=%d lenR=%d diff=%d", lc, lr, diff);
            CHECK(std::strcmp(fileC, fileR) == 0, msgbuf);
            if (diff >= 0) std::printf("  ctx cpp=[%.40s] rs=[%.40s]\n", fileC + (diff>10?diff-10:0), fileR + (diff>10?diff-10:0));
        }
        CHECK(std::strcmp(monoC, monoR) == 0, "print_crcs mono last equal");
        CHECK(CNC_Queue_MonoPrintCount() == cnc_queue_td_mono_print_count(), "print_crcs mono count equal");
    }
    // --- Record then Playback via Queue_AI ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_td_set_frame(10);
        CNC_Queue_GlobalsSet(GAME_NORMAL,0,1,0,0,1,0,0,0,7,0,0,0);
        cnc_queue_td_globals_set(GAME_NORMAL,0,1,0,0,1,0,0,0,7,0,0,0);
        Queue_Mission((TARGET)0x777, MISSION_ATTACK, (TARGET)0x888, (TARGET)0x999);
        cnc_queue_td_mission(0x777, MISSION_ATTACK, 0x888, 0x999);
        CNC_Queue_ExecRecordReset(); cnc_queue_td_exec_record_reset();
        Queue_AI();
        cnc_queue_td_ai();
        cmp_exec("record");
        CHECK(CNC_Queue_ExecCount() == 1, "record exec 1");
        CHECK(CNC_Queue_RecFileLen() > 0 && cnc_queue_td_rec_file_len() > 0, "record file nonempty");
        CNC_Queue_ListsReset(); cnc_queue_td_lists_reset();
        CNC_Queue_ExecRecordReset(); cnc_queue_td_exec_record_reset();
        CNC_Queue_RecFileRewind(); cnc_queue_td_rec_file_rewind();
        CNC_Queue_GlobalsSet(GAME_NORMAL,1,0,0,0,1,0,0,0,7,0,0,0);
        cnc_queue_td_globals_set(GAME_NORMAL,1,0,0,0,1,0,0,0,7,0,0,0);
        Queue_AI();
        cnc_queue_td_ai();
        cmp_exec("playback");
        CHECK(CNC_Queue_ExecCount() == 1, "playback exec 1");
    }
    // --- Queue_AI multiplayer solo (MPlayerCount==1: Can_Advance immediate) ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_td_set_frame(10);
        // GameToPlay=IPX(3), protocol SINGLE_NO_COMP(0), sendrate1, maxahead5, mplayermax6, count1, local7
        CNC_Queue_GlobalsSet(GAME_IPX,0,0,0,0,1,5,6,1,7,0,0,0);
        cnc_queue_td_globals_set(GAME_IPX,0,0,0,0,1,5,6,1,7,0,0,0);
        CNC_Queue_SetMPlayerId(0, 7); cnc_queue_td_set_mplayer_id(0, 7);
        CNC_Queue_SetMPlayerHouse(0, HOUSE_MULTI1); cnc_queue_td_set_mplayer_house(0, HOUSE_MULTI1);
        CNC_Queue_HouseSet(HOUSE_MULTI1, 1, 0, 0, "Multi1");
        cnc_queue_td_house_set(HOUSE_MULTI1, 1, 0, 0, "Multi1");
        static char metaC[8192]; static char metaR[8192];
        CNC_Queue_SetMeta(metaC, (int)sizeof metaC);
        cnc_queue_td_set_meta(metaR, (int)sizeof metaR);
        int connids[1] = {7};
        CNC_Queue_ConnSetup(1, connids); cnc_queue_td_conn_setup(1, connids);
        Queue_Mission((TARGET)0x4321, MISSION_MOVE, (TARGET)0x1111, (TARGET)0x2222);
        cnc_queue_td_mission(0x4321, MISSION_MOVE, 0x1111, 0x2222);
        CNC_Queue_ExecRecordReset(); cnc_queue_td_exec_record_reset();
        Queue_AI();
        cnc_queue_td_ai();
        CHECK(CNC_Queue_OutCount() == 0 && cnc_queue_td_out_count() == 0, "mp out drained");
        CHECK(CNC_Queue_DoCount() == 1 && cnc_queue_td_do_count() == 1, "mp do 1 (future frame)");
        if (CNC_Queue_DoCount() == 1 && cnc_queue_td_do_count() == 1) {
            cmp_do_event(0, "mp");
            CHECK(CNC_Queue_DoFrame(0) == 15, "mp event frame = Frame+MaxAhead");
        }
        CHECK(CNC_Queue_ExecCount() == 0 && cnc_queue_td_exec_count() == 0, "mp exec none yet");
        CHECK(CNC_Queue_ConnSendCount() == 1 && cnc_queue_td_conn_send_count() == 1, "mp conn send 1");
        CHECK(CNC_Queue_ConnLastSendLen() == (int)(2 * sizeof(EventClass)), "mp cpp sent len");
        CHECK(cnc_queue_td_conn_last_send_len() == 2 * cnc_queue_td_event_size(), "mp rs sent len");
        CHECK(CNC_Queue_ConnLastAck() == 0 && cnc_queue_td_conn_last_ack() == 0, "mp ack 0 (solo)");
        CHECK(CNC_Queue_ConnServiceCount() == cnc_queue_td_conn_service_count(), "mp service count equal");
        CHECK(CNC_Queue_MonoPrintCount() == cnc_queue_td_mono_print_count(), "mp mono print count equal");
        CHECK(CNC_Queue_MsgBoxCount() == 0 && cnc_queue_td_msgbox_count() == 0, "mp no msgbox");
        // Parse sent FRAMEINFO header per side.
        static char sentC[8192]; static char sentR[8192];
        CNC_Queue_ConnSentBytes(sentC, (int)sizeof sentC);
        cnc_queue_td_conn_sent_bytes(sentR, (int)sizeof sentR);
        int tc, tr, mpc, mpr; unsigned int fc, fr, ic, ir; int ec, er, wc, wr, mc, mr, tac, tar, dc, dr;
        CNC_Queue_EventReadFields(sentC, &tc, &fc, &ic, &mpc, &ec, &wc, &mc, &tac, &dc);
        cnc_queue_td_event_read_fields(sentR, &tr, &fr, &ir, &mpr, &er, &wr, &mr, &tar, &dr);
        CHECK(tc == EventClass::FRAMEINFO && tr == EventClass::FRAMEINFO, "mp sent frameinfo type");
        CHECK(fc == 15 && fr == 15 && ic == 4 && ir == 4 && mpc == 7 && mpr == 7, "mp sent frameinfo fields");
    }
    // --- Dump_Packet_Too_Late_Stuff writes toolate.txt ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(50); cnc_queue_td_set_frame(50);
        CNC_Queue_GlobalsSet(GAME_NORMAL,0,0,0,0,1,9,0,2,7,0,0,0);
        cnc_queue_td_globals_set(GAME_NORMAL,0,0,0,0,1,9,0,2,7,0,0,0);
        CNC_Queue_SetMPlayerId(1, 7); cnc_queue_td_set_mplayer_id(1, 7);
        CNC_Queue_SetMPlayerName(1, "Alice"); cnc_queue_td_set_mplayer_name(1, "Alice");
        EventClass evC; CNC_Queue_EventWriteFields(&evC, EventClass::MEGAMISSION, 44, 4, 7, 0, 0x1234, MISSION_MOVE, 0, 0);
        Dump_Packet_Too_Late_Stuff(&evC);
        static char fileC[4096], fileR[4096];
        char *gotC = read_file("toolate.txt", fileC, sizeof fileC);
        CHECK(gotC != 0, "toolate cpp exists");
        std::remove("toolate.txt");
        static char evR[512];
        cnc_queue_td_event_write_fields(evR, EventClass::MEGAMISSION, 44, 4, 7, 0, 0x1234, MISSION_MOVE, 0, 0);
        cnc_queue_td_dump_packet_too_late((EventClass*)evR);
        char *gotR = read_file("toolate.txt", fileR, sizeof fileR);
        CHECK(gotR != 0, "toolate rs exists");
        if (gotC && gotR) {
            int lc = (int)std::strlen(fileC), lr = (int)std::strlen(fileR);
            int diff = -1;
            for (int i = 0; i < lc && i < lr; i++) if (fileC[i] != fileR[i]) { diff = i; break; }
            std::snprintf(msgbuf, sizeof msgbuf, "toolate equal lenC=%d lenR=%d diff=%d", lc, lr, diff);
            CHECK(std::strcmp(fileC, fileR) == 0, msgbuf);
        }
        std::remove("toolate.txt");
    }
    std::printf("queue_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
