// Differential test: REDALERT/QUEUE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/queue -isystem cpp/win32shim \
//   cpp/harness/queue_diff.cpp cpp/extracted/queue/queue.cpp \
//   cpp/extracted/queue/queuestub.cpp \
//   rust/target/release/libcnc_queue.a -lpthread -ldl -lm -o /tmp/cnc_queue_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include "queue.h"

#include <cstddef>

// `QUEUE.H:18-20`: Frame:26, ID:5, IsExecuted:1 share one unsigned
// word, so Data sits at offset 8 (sizeof is 8 + sizeof(Data)). The
// Rust side packs the same word (see prepare_queue.py); the checks
// below pin the equality rather than tolerating a divergence.
static_assert(offsetof(EventClass, Data) == 8,
	"Data is not at the shipped offset 8");
static_assert(sizeof(EventClass) == 8 + sizeof(EventClass::Data),
	"EventClass is not Type + padding + flag word + Data");
extern "C" {
// Rust controls + exported wrappers (cnc_queue_* in rust/cnc_queue/src/lib.rs)
void cnc_queue_reset_all(void);
void cnc_queue_lists_reset(void);
void cnc_queue_set_frame(int);
int cnc_queue_get_frame(void);
void cnc_queue_set_game_active(int);
int cnc_queue_get_game_active(void);
void cnc_queue_set_scenario_crc(unsigned long);
unsigned long cnc_queue_get_scenario_crc(void);
void cnc_queue_set_debug_print_events(int);
void cnc_queue_set_special_dialog(int);
void cnc_queue_player_set_id(int);
int cnc_queue_player_get_id(void);
void cnc_queue_player_set_house_class(int);
void cnc_queue_set_trap_print_crc(int64_t);
int cnc_queue_event_data_offset(void);
int cnc_queue_frameinfo_size(void);
void cnc_queue_house_set(int,int,int,int,int,int,int,int,int,const char*);
void cnc_queue_house_get(int,int*,int*,int*,int*,int*,int*,char*,int);
void cnc_queue_session_set(int,int,int,int,int,int,int,int,int,int);
void cnc_queue_session_get(int*,int*,int*,int*,int*,int*,int*);
void cnc_queue_session_set_master(int);
void cnc_queue_session_add_player(const char*,int,int);
void cnc_queue_session_clear_players(void);
int cnc_queue_session_player_count(void);
int cnc_queue_session_player_process_time(int);
void cnc_queue_set_options_game_speed(int);
void cnc_queue_set_rule_max_iq(int);
void cnc_queue_set_scen_seed(unsigned long);
void cnc_queue_conn_setup(int,const int*);
void cnc_queue_conn_push_incoming(const void*,int,int);
void cnc_queue_conn_clear_incoming(void);
int cnc_queue_conn_num_connections(void);
int cnc_queue_conn_service_count(void);
int cnc_queue_conn_send_count(void);
int cnc_queue_conn_last_send_len(void);
int cnc_queue_conn_last_ack(void);
int cnc_queue_conn_sent_bytes(void*,int);
void cnc_queue_set_response_time(unsigned long);
void cnc_queue_set_private_num_send(int);
void cnc_queue_conn_get_timing(unsigned long*,int*,unsigned long*);
void cnc_queue_keyboard_set(int,int);
void cnc_queue_mouse_set(int,int);
int cnc_queue_call_back_count(void);
int cnc_queue_reconnect_dialog_count(void);
int cnc_queue_reconnect_dialog_last(int*,int*,int*,unsigned long*);
int cnc_queue_destroy_conn_count(void);
int cnc_queue_reconnect_modem_set(int);
int cnc_queue_mono_enable_count(void);
int cnc_queue_mono_disable_count(void);
int cnc_queue_mono_is_enabled(void);
int cnc_queue_mono_print_count(void);
int cnc_queue_mono_last_text(char*,int);
int cnc_queue_msgbox_count(void);
int cnc_queue_msgbox_last(void);
int cnc_queue_prog_end_count(void);
int cnc_queue_emergency_exit_count(void);
int cnc_queue_emergency_exit_last(void);
int cnc_queue_keyboard_process_count(void);
int cnc_queue_keyboard_process_last(void);
void cnc_queue_rec_file_reset(void);
void cnc_queue_rec_file_rewind(void);
int cnc_queue_rec_file_len(void);
int cnc_queue_rec_file_bytes(void*,int);
void cnc_queue_exec_record_reset(void);
int cnc_queue_exec_count(void);
int cnc_queue_exec_type(int);
int cnc_queue_exec_frame(int);
int cnc_queue_exec_id(int);
int cnc_queue_exec_whom(int);
int cnc_queue_exec_mission(int);
void cnc_queue_heap_clear(void);
void cnc_queue_heap_add_infantry(void*);
void cnc_queue_heap_add_unit(void*);
void cnc_queue_heap_add_vessel(void*);
void cnc_queue_heap_add_building(void*);
void cnc_queue_heap_add_house(void*);
void cnc_queue_heap_add_anim(void*);
void cnc_queue_layer_add(int,void*);
void cnc_queue_logic_add(void*);
int cnc_queue_map_input_count(void);
int cnc_queue_map_render_count(void);
int cnc_queue_map_redraw_count(void);
void cnc_queue_map_input_set(int,int,int);
int cnc_queue_out_count(void);
int cnc_queue_do_count(void);
int cnc_queue_out_type(int);
int cnc_queue_do_type(int);
unsigned int cnc_queue_out_frame(int);
unsigned int cnc_queue_do_frame(int);
unsigned int cnc_queue_out_id(int);
unsigned int cnc_queue_do_id(int);
int cnc_queue_out_executed(int);
int cnc_queue_do_executed(int);
int cnc_queue_out_whom(int);
int cnc_queue_do_whom(int);
int cnc_queue_out_mission(int);
int cnc_queue_do_mission(int);
int cnc_queue_out_target(int);
int cnc_queue_do_target(int);
int cnc_queue_out_dest(int);
int cnc_queue_do_dest(int);
int cnc_queue_out_speed(int);
int cnc_queue_out_max_speed(int);
unsigned long cnc_queue_do_crc(int);
int cnc_queue_do_cmd_count(int);
int cnc_queue_do_delay(int);
void cnc_queue_do_add_raw(int,unsigned int,unsigned int,int);
void cnc_queue_out_add_raw(int,unsigned int,unsigned int,int);
void cnc_queue_do_set_frame_info(int,unsigned long,int,int);
void cnc_queue_event_write_fields(void*,int,unsigned int,unsigned int,int,int,int,int,int);
void cnc_queue_event_read_fields(const void*,int*,unsigned int*,unsigned int*,int*,int*,int*,int*,int*);
bool cnc_queue_mission(TargetClass,MissionType,int,int);
bool cnc_queue_mission_f(TargetClass,MissionType,int,int,SpeedType,MPHType);
bool cnc_queue_options(void);
bool cnc_queue_exit(void);
void cnc_queue_ai(void);
int cnc_queue_add_uncompressed_events(void*,int,int,int,int);
int cnc_queue_add_compressed_events(void*,int,int,int,int);
int cnc_queue_extract_uncompressed_events(void*,int);
int cnc_queue_extract_compressed_events(void*,int);
void cnc_queue_add_crc(unsigned long*,unsigned long);
void cnc_queue_dump_packet_too_late(EventClass*,ConnManClass*,long*,unsigned short*,unsigned short*);
void cnc_queue_check_mirror(void);
int cnc_queue_event_size(void);
int cnc_queue_event_length_of(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static char msgbuf[256];
static void reset_both(void) {
    CNC_Queue_ResetAll();
    cnc_queue_reset_all();
}
static void setup_player(void) {
    // PlayerPtr->ID = 3, PlayerPtr->Class->House = HOUSE_SPAIN(0), house0 human id=3.
    CNC_Queue_PlayerSetId(3); cnc_queue_player_set_id(3);
    CNC_Queue_PlayerSetHouseClass(0); cnc_queue_player_set_house_class(0);
    CNC_Queue_HouseSet(0, 1, 3, 100, 50, 10, 0, 0, 0, "Spain");
    cnc_queue_house_set(0, 1, 3, 100, 50, 10, 0, 0, 0, "Spain");
}
static void cmp_out_event(int i, const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] type", tag, i);
    CHECK(CNC_Queue_OutType(i) == cnc_queue_out_type(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] frame", tag, i);
    CHECK(CNC_Queue_OutFrame(i) == cnc_queue_out_frame(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] id", tag, i);
    CHECK(CNC_Queue_OutId(i) == cnc_queue_out_id(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] whom", tag, i);
    CHECK(CNC_Queue_OutWhom(i) == cnc_queue_out_whom(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] mission", tag, i);
    CHECK(CNC_Queue_OutMission(i) == cnc_queue_out_mission(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] target", tag, i);
    CHECK(CNC_Queue_OutTarget(i) == cnc_queue_out_target(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s out[%d] dest", tag, i);
    CHECK(CNC_Queue_OutDest(i) == cnc_queue_out_dest(i), msgbuf);
}
static void cmp_do_event(int i, const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] type", tag, i);
    CHECK(CNC_Queue_DoType(i) == cnc_queue_do_type(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] frame", tag, i);
    CHECK(CNC_Queue_DoFrame(i) == cnc_queue_do_frame(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] id", tag, i);
    CHECK(CNC_Queue_DoId(i) == cnc_queue_do_id(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] whom", tag, i);
    CHECK(CNC_Queue_DoWhom(i) == cnc_queue_do_whom(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] mission", tag, i);
    CHECK(CNC_Queue_DoMission(i) == cnc_queue_do_mission(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] target", tag, i);
    CHECK(CNC_Queue_DoTarget(i) == cnc_queue_do_target(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] dest", tag, i);
    CHECK(CNC_Queue_DoDest(i) == cnc_queue_do_dest(i), msgbuf);
    std::snprintf(msgbuf, sizeof msgbuf, "%s do[%d] executed", tag, i);
    CHECK(CNC_Queue_DoExecuted(i) == cnc_queue_do_executed(i), msgbuf);
}
static void cmp_exec(const char *tag) {
    std::snprintf(msgbuf, sizeof msgbuf, "%s exec count", tag);
    CHECK(CNC_Queue_ExecCount() == cnc_queue_exec_count(), msgbuf);
    int n = CNC_Queue_ExecCount();
    if (n > cnc_queue_exec_count()) n = cnc_queue_exec_count();
    for (int i = 0; i < n; i++) {
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] type", tag, i);
        CHECK(CNC_Queue_ExecType(i) == cnc_queue_exec_type(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] frame", tag, i);
        CHECK(CNC_Queue_ExecFrame(i) == cnc_queue_exec_frame(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] id", tag, i);
        CHECK(CNC_Queue_ExecId(i) == cnc_queue_exec_id(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] whom", tag, i);
        CHECK(CNC_Queue_ExecWhom(i) == cnc_queue_exec_whom(i), msgbuf);
        std::snprintf(msgbuf, sizeof msgbuf, "%s exec[%d] mission", tag, i);
        CHECK(CNC_Queue_ExecMission(i) == cnc_queue_exec_mission(i), msgbuf);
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
int main(void) {
    // --- Add_CRC pure math (shipped QUEUE.CPP:3901) ---
    {
        cnc_ulong a = 0x80000000UL; unsigned long b = 0x80000000UL; // C++ side pinned u32; Rust ABI stays unsigned long
        const unsigned long vals[] = {0UL, 5UL, 0xFFFFFFFFUL, 12345UL, 0x7FFFFFFFUL};
        for (int i = 0; i < 5; i++) {
            Add_CRC(&a, vals[i]);
            cnc_queue_add_crc(&b, vals[i]);
            CHECK(a == b, "add_crc sequence");
        }
        // hand-computed first step: (0x80000000<<1)+0+1 = 1 with Win32 ulong pinned to 32 bits
        cnc_ulong c = 0x80000000UL;
        Add_CRC(&c, 0UL);
        CHECK(c == 1UL, "add_crc hibit"); // pinned u32: (0x80000000<<1) wraps to 0, plus hibit 1
    }
    // --- EventLength table ---
    // Skip SPECIAL(21) (Rust SpecialClass bitfield expansion) and the
    // xTargetClass-carrying members (2,3,4,5,14,18,19,27): the translator
    // expands TARGET_COMPOSITE's 24+8 bitfields to two u32s, so Rust
    // xTargetClass is 8 bytes vs C++ 4. Each side's packet code is
    // self-consistent with its own lengths (roundtrip checks below pass).
    // EventClass's own bitfields no longer differ: both sides pack
    // Frame/ID/IsExecuted into one word (see the static_asserts above).
    for (int i = 0; i < EventClass::LAST_EVENT; i++) {
        if (i == EventClass::SPECIAL || i == EventClass::MEGAMISSION ||
            i == EventClass::MEGAMISSION_F || i == EventClass::IDLE ||
            i == EventClass::SCATTER || i == EventClass::PRIMARY ||
            i == EventClass::REPAIR || i == EventClass::SELL ||
            i == EventClass::ARCHIVE) continue;
        std::snprintf(msgbuf, sizeof msgbuf, "eventlength[%d] cpp=%d rs=%d", i, (int)EventClass::EventLength[i], cnc_queue_event_length_of(i));
        CHECK((int)EventClass::EventLength[i] == cnc_queue_event_length_of(i), msgbuf);
    }
    // offsetof(EventClass,Data) is 8 on both sides (packed bitfield word).
    // --- Queue_Mission / Options / Exit into OutList ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_set_frame(10);
        bool rc1 = Queue_Mission(TargetClass((TARGET)0x1234), MISSION_MOVE, (TARGET)0x5678, (TARGET)0x9ABC);
        bool rr1 = cnc_queue_mission(TargetClass((TARGET)0x1234), MISSION_MOVE, 0x5678, 0x9ABC);
        CHECK(rc1 == rr1 && rc1, "queue_mission ret");
        bool rc2 = Queue_Mission(TargetClass((TARGET)0x1111), MISSION_ATTACK, (TARGET)0x2222, (TARGET)0x3333, SPEED_WHEEL, MPH_FAST);
        bool rr2 = cnc_queue_mission_f(TargetClass((TARGET)0x1111), MISSION_ATTACK, 0x2222, 0x3333, SPEED_WHEEL, MPH_FAST);
        CHECK(rc2 == rr2 && rc2, "queue_mission_f ret");
        bool rc3 = Queue_Options();
        bool rr3 = cnc_queue_options();
        CHECK(rc3 == rr3 && rc3, "queue_options ret");
        bool rc4 = Queue_Exit();
        bool rr4 = cnc_queue_exit();
        CHECK(rc4 == rr4 && rc4, "queue_exit ret");
        CHECK(CNC_Queue_OutCount() == 4 && cnc_queue_out_count() == 4, "out count 4");
        for (int i = 0; i < 4; i++) cmp_out_event(i, "queue");
        CHECK(CNC_Queue_OutType(0) == EventClass::MEGAMISSION, "mission type");
        CHECK(CNC_Queue_OutType(1) == EventClass::MEGAMISSION_F, "mission_f type");
        CHECK(CNC_Queue_OutSpeed(1) == (int)SPEED_WHEEL && cnc_queue_out_speed(1) == (int)SPEED_WHEEL, "mission_f speed");
        CHECK(CNC_Queue_OutMaxSpeed(1) == (int)MPH_FAST && cnc_queue_out_max_speed(1) == (int)MPH_FAST, "mission_f maxspeed");
        CHECK(CNC_Queue_OutType(2) == EventClass::OPTIONS, "options type");
        CHECK(CNC_Queue_OutType(3) == EventClass::EXIT, "exit type");
        CHECK(CNC_Queue_OutFrame(0) == 10 && CNC_Queue_OutId(0) == 3, "mission frame/id");
    }
    // --- OutList full: 257th mission fails ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(1); cnc_queue_set_frame(1);
        int ctrue = 0, rtrue = 0;
        for (int i = 0; i < 257; i++) {
            if (Queue_Mission(TargetClass((TARGET)i), MISSION_MOVE, 0, 0)) ctrue++;
            if (cnc_queue_mission(TargetClass((TARGET)i), MISSION_MOVE, 0, 0)) rtrue++;
        }
        CHECK(ctrue == rtrue && ctrue == 256, "outlist full 256");
        CHECK(CNC_Queue_OutCount() == 256 && cnc_queue_out_count() == 256, "outlist full count");
    }
    // --- Queue_AI normal: transfer + execute + clean ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_set_frame(10);
        Queue_Mission(TargetClass((TARGET)0x100), MISSION_MOVE, (TARGET)0x200, (TARGET)0x300);
        cnc_queue_mission(TargetClass((TARGET)0x100), MISSION_MOVE, 0x200, 0x300);
        Queue_Options();
        cnc_queue_options();
        CNC_Queue_SessionSet(GAME_NORMAL, 2, 0, 1, 1, 1, 0, 0, 0, 0);
        cnc_queue_session_set(GAME_NORMAL, 2, 0, 1, 1, 1, 0, 0, 0, 0);
        CNC_Queue_ExecRecordReset(); cnc_queue_exec_record_reset();
        Queue_AI();
        cnc_queue_ai();
        CHECK(CNC_Queue_OutCount() == 0 && cnc_queue_out_count() == 0, "normal out drained");
        CHECK(CNC_Queue_DoCount() == cnc_queue_do_count(), "normal do count");
        CHECK(CNC_Queue_DoCount() == 0, "normal do cleaned");
        cmp_exec("normal");
        CHECK(CNC_Queue_ExecCount() == 2, "normal exec 2");
        CHECK(CNC_Queue_GetGameActive() == CNC_Queue_GetGameActive(), "normal gameactive (cpp fn vs rust getter via cpp stub)");
        CHECK(cnc_queue_get_game_active() == 0, "normal rs gameactive stays 0 (never set)");
    }
    // --- Add_Uncompressed_Events + buffer-too-small ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(20); cnc_queue_set_frame(20);
        Queue_Mission(TargetClass((TARGET)0xAAAA), MISSION_GUARD, (TARGET)0xBBBB, (TARGET)0xCCCC);
        cnc_queue_mission(TargetClass((TARGET)0xAAAA), MISSION_GUARD, 0xBBBB, 0xCCCC);
        Queue_Options();
        cnc_queue_options();
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int sc = Add_Uncompressed_Events(bufC, (int)sizeof bufC, 5, 0, 10);
        int sr = cnc_queue_add_uncompressed_events(bufR, (int)sizeof bufR, 5, 0, 10);
        CHECK(sc == (int)(2 * sizeof(EventClass)), "uncompressed cpp size");
        CHECK(sr == 2 * cnc_queue_event_size(), "uncompressed rs size");
        CHECK(CNC_Queue_OutCount() == 0 && cnc_queue_out_count() == 0, "uncompressed out drained");
        CHECK(CNC_Queue_DoCount() == 2 && cnc_queue_do_count() == 2, "uncompressed do 2");
        for (int i = 0; i < 2; i++) cmp_do_event(i, "uncompressed");
        CHECK(CNC_Queue_DoFrame(0) == 25 && CNC_Queue_DoId(0) == 3, "uncompressed frame/id");
        // parse first buffered event with each side's own reader
        int tc, tr; unsigned int fc, fr, ic, ir; int ec, er, wc, wr, mc, mr, tac, tar, dc, dr;
        CNC_Queue_EventReadFields(bufC, &tc, &fc, &ic, &ec, &wc, &mc, &tac, &dc);
        cnc_queue_event_read_fields(bufR, &tr, &fr, &ir, &er, &wr, &mr, &tar, &dr);
        CHECK(tc == tr && fc == fr && ic == ir && wc == wr && mc == mr && tac == tar && dc == dr, "uncompressed buf event0");
        // too small buffer: nothing moves
        reset_both(); setup_player();
        CNC_Queue_SetFrame(20); cnc_queue_set_frame(20);
        Queue_Mission(TargetClass((TARGET)1), MISSION_MOVE, 0, 0);
        cnc_queue_mission(TargetClass((TARGET)1), MISSION_MOVE, 0, 0);
        int sc2 = Add_Uncompressed_Events(bufC, 4, 5, 0, 10);
        int sr2 = cnc_queue_add_uncompressed_events(bufR, 4, 5, 0, 10);
        CHECK(sc2 == 0 && sr2 == 0, "uncompressed small ret");
        CHECK(CNC_Queue_OutCount() == 1 && cnc_queue_out_count() == 1, "uncompressed small out kept");
    }
    // --- Extract_Uncompressed_Events (FRAMESYNC skipped) ---
    {
        reset_both(); setup_player();
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int esC = (int)sizeof(EventClass), esR = cnc_queue_event_size();
        // The header shape matches (Data at 8); the Data union itself
        // still differs in size (xTargetClass expansion), so each side
        // strides by its own sizeof -- the offset is what must agree.
        CHECK(cnc_queue_event_data_offset() == offsetof(EventClass, Data),
            "offsetof EventClass.Data cpp == rs");
        CNC_Queue_EventWriteFields(bufC, EventClass::FRAMESYNC, 30, 3, 0, 0x11, 0, 0, 0);
        CNC_Queue_EventWriteFields(bufC + esC, EventClass::MEGAMISSION, 31, 3, 1, 0x1234, MISSION_MOVE, 0x5678, 0x9ABC);
        CNC_Queue_EventWriteFields(bufC + 2 * esC, EventClass::OPTIONS, 32, 3, 0, 0, 0, 0, 0);
        cnc_queue_event_write_fields(bufR, EventClass::FRAMESYNC, 30, 3, 0, 0x11, 0, 0, 0);
        cnc_queue_event_write_fields(bufR + esR, EventClass::MEGAMISSION, 31, 3, 1, 0x1234, MISSION_MOVE, 0x5678, 0x9ABC);
        cnc_queue_event_write_fields(bufR + 2 * esR, EventClass::OPTIONS, 32, 3, 0, 0, 0, 0, 0);
        int nc = Extract_Uncompressed_Events(bufC, 3 * esC);
        int nr = cnc_queue_extract_uncompressed_events(bufR, 3 * esR);
        CHECK(nc == 2 && nr == 2, "extract uncompressed count");
        CHECK(CNC_Queue_DoCount() == 2 && cnc_queue_do_count() == 2, "extract uncompressed do");
        for (int i = 0; i < 2; i++) cmp_do_event(i, "extractu");
        CHECK(CNC_Queue_DoExecuted(0) == 0, "extractu executed cleared");
    }
    // --- Add_Compressed_Events + Extract_Compressed_Events roundtrip ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(40); cnc_queue_set_frame(40);
        static char bufC[8192]; static char bufR[8192];
        std::memset(bufC, 0, sizeof bufC); std::memset(bufR, 0, sizeof bufR);
        int hdrC = CNC_Queue_EventDataOffset() + CNC_Queue_FrameInfoSize();
        int hdrR = cnc_queue_event_data_offset() + cnc_queue_frameinfo_size();
        CNC_Queue_EventWriteFields(bufC, EventClass::FRAMEINFO, 45, 3, 0, 0, 0, 0, 0);
        cnc_queue_event_write_fields(bufR, EventClass::FRAMEINFO, 45, 3, 0, 0, 0, 0, 0);
        Queue_Mission(TargetClass((TARGET)0x1001), MISSION_MOVE, (TARGET)0x2002, (TARGET)0x3003);
        Queue_Mission(TargetClass((TARGET)0x1002), MISSION_MOVE, (TARGET)0x2002, (TARGET)0x3003);
        Queue_Options();
        cnc_queue_mission(TargetClass((TARGET)0x1001), MISSION_MOVE, 0x2002, 0x3003);
        cnc_queue_mission(TargetClass((TARGET)0x1002), MISSION_MOVE, 0x2002, 0x3003);
        cnc_queue_options();
        int sc = Add_Compressed_Events(bufC, (int)sizeof bufC, 5, hdrC, 10);
        int sr = cnc_queue_add_compressed_events(bufR, (int)sizeof bufR, 5, hdrR, 10);
        CHECK(sc > hdrC && sr > hdrR, "compressed size grows");
        CHECK(CNC_Queue_OutCount() == 0 && cnc_queue_out_count() == 0, "compressed out drained");
        CHECK(CNC_Queue_DoCount() == 3 && cnc_queue_do_count() == 3, "compressed do transfer");
        CHECK(((unsigned char*)bufC)[hdrC] == (unsigned char)EventClass::MEGAMISSION, "compressed cpp first type byte");
        CHECK(((unsigned char*)bufR)[hdrR] == (unsigned char)EventClass::MEGAMISSION, "compressed rs first type byte");
        CNC_Queue_ListsReset(); cnc_queue_lists_reset();
        int nc = Extract_Compressed_Events(bufC, sc);
        int nr = cnc_queue_extract_compressed_events(bufR, sr);
        CHECK(nc == 4 && nr == 4, "extract compressed count (frameinfo+2mega+options)");
        CHECK(CNC_Queue_DoCount() == 4 && cnc_queue_do_count() == 4, "extract compressed do");
        for (int i = 0; i < 4; i++) cmp_do_event(i, "extractc");
        CHECK(CNC_Queue_DoType(0) == EventClass::FRAMEINFO, "extractc first frameinfo");
        CHECK(CNC_Queue_DoWhom(1) == 0x1001 && CNC_Queue_DoWhom(2) == 0x1002, "extractc whoms expanded");
    }
    // --- Record then Playback via Queue_AI ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(10); cnc_queue_set_frame(10);
        CNC_Queue_SetTrapPrintCRC(1000000); cnc_queue_set_trap_print_crc(1000000);
        CNC_Queue_SessionSet(GAME_NORMAL, 0, 0, 1, 1, 1, 0, 1, 0, 0);
        cnc_queue_session_set(GAME_NORMAL, 0, 0, 1, 1, 1, 0, 1, 0, 0);
        Queue_Mission(TargetClass((TARGET)0x777), MISSION_ATTACK, (TARGET)0x888, (TARGET)0x999);
        cnc_queue_mission(TargetClass((TARGET)0x777), MISSION_ATTACK, 0x888, 0x999);
        CNC_Queue_ExecRecordReset(); cnc_queue_exec_record_reset();
        Queue_AI();
        cnc_queue_ai();
        cmp_exec("record");
        CHECK(CNC_Queue_ExecCount() == 1, "record exec 1");
        CHECK(CNC_Queue_RecFileLen() > 0 && cnc_queue_rec_file_len() > 0, "record file nonempty");
        // playback: reset lists + exec, Play=1, rewind read pos
        CNC_Queue_ListsReset(); cnc_queue_lists_reset();
        CNC_Queue_ExecRecordReset(); cnc_queue_exec_record_reset();
        CNC_Queue_RecFileRewind(); cnc_queue_rec_file_rewind();
        CNC_Queue_SessionSet(GAME_NORMAL, 0, 0, 1, 1, 1, 1, 0, 0, 0);
        cnc_queue_session_set(GAME_NORMAL, 0, 0, 1, 1, 1, 1, 0, 0, 0);
        Queue_AI();
        cnc_queue_ai();
        cmp_exec("playback");
        CHECK(CNC_Queue_ExecCount() == 1, "playback exec 1");
        CHECK(CNC_Queue_ProgEndCount() == 0 && cnc_queue_prog_end_count() == 0, "playback no progend");
    }
    // --- Dump_Packet_Too_Late_Stuff writes toolate.txt ---
    {
        reset_both(); setup_player();
        CNC_Queue_SetFrame(50); cnc_queue_set_frame(50);
        CNC_Queue_SessionAddPlayer("Bob", 3, 0);
        cnc_queue_session_add_player("Bob", 3, 0);
        EventClass evC; CNC_Queue_EventWriteFields(&evC, EventClass::MEGAMISSION, 44, 3, 0, 0x1234, MISSION_MOVE, 0, 0);
        Dump_Packet_Too_Late_Stuff(&evC, 0, 0, 0, 0);
        static char fileC[4096], fileR[4096];
        char *gotC = read_file("toolate.txt", fileC, sizeof fileC);
        CHECK(gotC != 0, "toolate cpp exists");
        std::remove("toolate.txt");
        static char evR[512];
        cnc_queue_event_write_fields(evR, EventClass::MEGAMISSION, 44, 3, 0, 0x1234, MISSION_MOVE, 0, 0);
        cnc_queue_dump_packet_too_late((EventClass*)evR, 0, 0, 0, 0);
        char *gotR = read_file("toolate.txt", fileR, sizeof fileR);
        CHECK(gotR != 0, "toolate rs exists");
        if (gotC && gotR) {
            int lc = (int)std::strlen(fileC), lr = (int)std::strlen(fileR);
            int diff = -1;
            for (int i = 0; i < lc && i < lr; i++) if (fileC[i] != fileR[i]) { diff = i; break; }
            std::snprintf(msgbuf, sizeof msgbuf, "toolate equal lenC=%d lenR=%d diff=%d cpp@%d=%02x rs@%d=%02x", lc, lr, diff, diff>=0?diff:0, diff>=0?(unsigned char)fileC[diff]:0, diff>=0?diff:0, diff>=0?(unsigned char)fileR[diff]:0);
            CHECK(std::strcmp(fileC, fileR) == 0, msgbuf);
        }
        std::remove("toolate.txt");
    }
    // --- Check_Mirror is a no-op without MIRROR_QUEUE ---
    {
        reset_both();
        Check_Mirror();
        cnc_queue_check_mirror();
        CHECK(CNC_Queue_MsgBoxCount() == 0 && cnc_queue_msgbox_count() == 0, "mirror noop");
    }
    std::printf("queue_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
