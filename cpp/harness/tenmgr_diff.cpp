// Differential test: REDALERT/TENMGR.CPP vs Rust (cnc_tenmgr), over the
// shared closure in cpp/extracted/tenmgr (tenmgrstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/tenmgr -isystem cpp/win32shim cpp/harness/tenmgr_diff.cpp cpp/extracted/tenmgr/tenmgr.cpp cpp/extracted/tenmgr/tenmgrstub.cpp rust/target/release/libcnc_tenmgr.a -lpthread -ldl -lm -o /tmp/cnc_tenmgr_diff
#include <unistd.h>
#define private public
#define protected public
#include "tenmgr.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
void doIncomingPacket(int addr, void *buf, size_t size);
void doPlayerEntered(int pid, int isYou, char *, char *, char *, long, char *);
extern "C" {
void *cnc_tenmgr_new(void);
void cnc_tenmgr_destroy(void *);
int cnc_tenmgr_init(void *);
int cnc_tenmgr_service(void *);
int cnc_tenmgr_send_private_message(void *, void *, int, int, int);
int cnc_tenmgr_get_private_message(void *, void *, int *, int *);
int cnc_tenmgr_send_global_message(void *, void *, int, int, int);
int cnc_tenmgr_get_global_message(void *, void *, int *, int *);
int cnc_tenmgr_num_connections(void *);
int cnc_tenmgr_connection_id(void *, int);
int cnc_tenmgr_connection_index(void *, int);
int cnc_tenmgr_create_connection(void *, int, char *, int);
int cnc_tenmgr_delete_connection(void *, int);
char *cnc_tenmgr_connection_name(void *, int);
int cnc_tenmgr_connection_address(void *, int);
int cnc_tenmgr_global_num_send(void *);
int cnc_tenmgr_global_num_receive(void *);
int cnc_tenmgr_private_num_send(void *, int);
int cnc_tenmgr_private_num_receive(void *, int);
void cnc_tenmgr_flush_all(void *);
void cnc_tenmgr_reset_response_time(void *);
unsigned long cnc_tenmgr_response_time(void *);
void cnc_tenmgr_set_timing(void *, unsigned long, unsigned long, unsigned long);
void cnc_tenmgr_configure_debug(void *, int, int, int, char **, int, int);
void cnc_tenmgr_mono_debug_print(void *, int, int);
void cnc_tenmgr_set_ten(void *);
void cnc_tenmgr_do_incoming_packet(int, void *, size_t);
void cnc_tenmgr_do_player_entered(int, int, char *, char *, char *, long, char *);
void cnc_tenmgr_invoke_pregame(char *);
void cnc_tenmgr_invoke_debug(int, char *);
void cnc_tenmgr_invoke_alert(int, int, char *);
void cnc_tenmgr_snapshot(void *, long long *, int);
void cnc_tenmgr_record_reset(void);
void cnc_tenmgr_init_result_set(int);
void cnc_tenmgr_num_receive_set(int, int);
void cnc_tenmgr_drain_set(int, int);
void cnc_tenmgr_queue_content_set(int, unsigned char const *, int, int);
void cnc_tenmgr_addr_len_set(int);
void cnc_tenmgr_mono_set(int);
void cnc_tenmgr_game_active_set(int);
void cnc_tenmgr_ten_size_set(int);
void cnc_tenmgr_net_response_set(int);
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
static void snap_cpp(TenConnManClass *m, long long *out) {
    TenmgrStubRecord *r = CNC_TENMGR_Record_Get();
    memset(out, 0, 92 * sizeof(long long));
    if (m) {
        out[90] = m->NumConnections;
        out[91] = m->IsHost;
        for (int i = 0; i < 8; i++) {
            out[2 + i] = m->ID[i];
            out[10 + i] = m->Connections[i];
            out[18 + i] = hash_cstr(m->Names[i]);
        }
    }
    out[26] = r->TenInitResult; out[27] = r->InitArenaCalls;
    out[28] = hash_cstr(r->LastArenaName);
    out[29] = r->IdleCalls;
    out[30] = r->GlobalNumReceive; out[31] = r->PrivateNumReceive;
    out[32] = r->GlobalDrainPerIdle; out[33] = r->PrivateDrainPerIdle;
    out[34] = hash_bytes(r->GlobalContent, r->GlobalContentLen);
    out[35] = r->GlobalContentLen; out[36] = r->GlobalAddr;
    out[37] = hash_bytes(r->PrivateContent, r->PrivateContentLen);
    out[38] = r->PrivateContentLen; out[39] = r->PrivateAddr;
    out[40] = r->AddrLen;
    out[41] = r->QueueReceiveCalls; out[42] = r->LastQueueId;
    out[43] = r->LastQueueAddr; out[44] = r->LastQueueSize;
    out[45] = r->UnQueueCalls; out[46] = r->LastUnQueueId;
    out[47] = r->InitQueueCalls[0]; out[48] = r->InitQueueCalls[1];
    out[49] = r->CommBufferCtorCalls; out[50] = r->LastCtorQueueId;
    out[51] = r->LastCtorA; out[52] = r->LastCtorB; out[53] = r->LastCtorC; out[54] = r->LastCtorD;
    out[55] = r->CommBufferDeleteCalls;
    out[56] = r->SendToOthersCalls; out[57] = r->UnreliableSendToOthersCalls;
    out[58] = r->SendToPlayerCalls; out[59] = r->LastSendPid;
    out[60] = r->UnreliableSendToPlayerCalls; out[61] = r->LastUnreliablePid;
    out[62] = r->SetOptionCalls; out[63] = r->LastOption; out[64] = r->LastOptionValue;
    out[65] = r->ReturnGameOptionsCalls; out[66] = r->ReturnPlayerOptionsCalls;
    out[67] = r->ExitArenaCalls;
    out[68] = r->VerifyCalls; out[69] = r->LastVerifyResult;
    out[70] = r->VerifyNoErrCalls; out[71] = r->LastVerifyNoErrRc;
    out[72] = r->RoutineExitSet; out[73] = r->RoutineDebugSet;
    out[74] = r->RoutineAlertSet; out[75] = r->RoutinePregameSet;
    out[76] = r->RoutineIncomingSet; out[77] = r->RoutinePlayerEnteredSet;
    out[78] = r->MonoEnabled; out[79] = r->MonoPrintCalls;
    out[80] = hash_cstr(r->LastMonoText);
    out[81] = r->MessageBoxCalls; out[82] = hash_cstr(r->LastMessage);
    out[83] = r->ProgEndCalls; out[84] = r->DprintfCalls;
    out[85] = hash_cstr(r->LastDprintf);
    out[86] = Session.TenSize; out[87] = Session.NetResponseTime;
    out[88] = Session.TenPlayerID; out[89] = GameActive;
}
static TenConnManClass *make_cpp(void) {
    static unsigned char buf[sizeof(TenConnManClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) TenConnManClass;
}
static void compare(const char *tag, TenConnManClass *cm, void *rm) {
    long long a[92], b[92];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_tenmgr_snapshot(rm, b, 92);
    char msg[160];
    for (int i = 0; i < 92; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_TENMGR_Record_Reset();
    cnc_tenmgr_record_reset();
}
static void ten_size_both(int v) {
    CNC_TENMGR_TenSize_Set(v);
    cnc_tenmgr_ten_size_set(v);
}
int main(void) {
    chdir("/tmp"); // debugMessage fopen path writes logs to cwd
    // ctor + Init + Service.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        compare("ctor", cm, rm);
        CHECK(cm->Init() == 1, "init-cpp");
        CHECK(cnc_tenmgr_init(rm) == 1, "init-rust");
        compare("init", cm, rm);
        CHECK(cm->Service() == 1, "service-cpp");
        CHECK(cnc_tenmgr_service(rm) == 1, "service-rust");
        compare("service", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
        compare("destroyed", NULL, NULL);
    }
    // Connection table lifecycle.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        CHECK(cm->Create_Connection(10, (char *)"Alice", 2) == 1, "create1-cpp");
        CHECK(cnc_tenmgr_create_connection(rm, 10, (char *)"Alice", 2) == 1, "create1-rust");
        CHECK(cm->Create_Connection(20, (char *)"Bob", 5) == 1, "create2-cpp");
        CHECK(cnc_tenmgr_create_connection(rm, 20, (char *)"Bob", 5) == 1, "create2-rust");
        CHECK(cm->Create_Connection(30, (char *)"Carol", 7) == 1, "create3-cpp");
        CHECK(cnc_tenmgr_create_connection(rm, 30, (char *)"Carol", 7) == 1, "create3-rust");
        compare("created", cm, rm);
        CHECK(cm->Num_Connections() == 3 && cnc_tenmgr_num_connections(rm) == 3, "numconn");
        CHECK(cm->Connection_ID(0) == 10 && cnc_tenmgr_connection_id(rm, 0) == 10, "connid0");
        CHECK(cm->Connection_ID(2) == 30 && cnc_tenmgr_connection_id(rm, 2) == 30, "connid2");
        CHECK(cm->Connection_ID(3) == CONNECTION_NONE && cnc_tenmgr_connection_id(rm, 3) == CONNECTION_NONE, "connid-oob");
        CHECK(cm->Connection_ID(-1) == CONNECTION_NONE && cnc_tenmgr_connection_id(rm, -1) == CONNECTION_NONE, "connid-neg");
        CHECK(cm->Connection_Index(20) == 1 && cnc_tenmgr_connection_index(rm, 20) == 1, "connidx");
        CHECK(cm->Connection_Index(99) == CONNECTION_NONE && cnc_tenmgr_connection_index(rm, 99) == CONNECTION_NONE, "connidx-miss");
        const char *n1 = cm->Connection_Name(20);
        const char *n2 = cnc_tenmgr_connection_name(rm, 20);
        CHECK(n1 && n2 && strcmp(n1, "Bob") == 0 && strcmp(n1, n2) == 0, "connname");
        CHECK(cm->Connection_Name(99) == NULL && cnc_tenmgr_connection_name(rm, 99) == NULL, "connname-null");
        CHECK(cm->Connection_Address(30) == 7 && cnc_tenmgr_connection_address(rm, 30) == 7, "connaddr");
        CHECK(cm->Connection_Address(99) == 0 && cnc_tenmgr_connection_address(rm, 99) == 0, "connaddr-miss");

        CHECK(cm->Delete_Connection(20) == 1, "del-cpp");
        CHECK(cnc_tenmgr_delete_connection(rm, 20) == 1, "del-rust");
        compare("deleted-mid", cm, rm);
        CHECK(cm->Delete_Connection(99) == 0, "del-miss-cpp");
        CHECK(cnc_tenmgr_delete_connection(rm, 99) == 0, "del-miss-rust");
        compare("deleted-miss", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
    }
    // Sends: private broadcast/unicast, global flag set+clear.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        cm->Create_Connection(10, (char *)"Alice", 2);
        cnc_tenmgr_create_connection(rm, 10, (char *)"Alice", 2);
        unsigned char b1[8] = {0x01, 2, 3, 4, 0, 0, 0, 0};
        unsigned char b2[8] = {0x01, 2, 3, 4, 0, 0, 0, 0};
        CHECK(cm->Send_Private_Message(b1, 8, 1, CONNECTION_NONE) == 1, "sp-bcast-rel-cpp");
        CHECK(cnc_tenmgr_send_private_message(rm, b2, 8, 1, CONNECTION_NONE) == 1, "sp-bcast-rel-rust");
        compare("sp-bcast-rel", cm, rm);
        CHECK(cm->Send_Private_Message(b1, 8, 0, CONNECTION_NONE) == 1, "sp-bcast-unrel-cpp");
        CHECK(cnc_tenmgr_send_private_message(rm, b2, 8, 0, CONNECTION_NONE) == 1, "sp-bcast-unrel-rust");
        compare("sp-bcast-unrel", cm, rm);
        CHECK(cm->Send_Private_Message(b1, 8, 1, 10) == 1, "sp-uni-cpp");
        CHECK(cnc_tenmgr_send_private_message(rm, b2, 8, 1, 10) == 1, "sp-uni-rust");
        compare("sp-uni", cm, rm);
        // Unknown conn id -> address 0 -> pid 0 send.
        CHECK(cm->Send_Private_Message(b1, 8, 0, 99) == 1, "sp-unknown-cpp");
        CHECK(cnc_tenmgr_send_private_message(rm, b2, 8, 0, 99) == 1, "sp-unknown-rust");
        compare("sp-unknown", cm, rm);

        unsigned char g1[8] = {0x02, 0, 0, 0, 0, 0, 0, 0};
        unsigned char g2[8] = {0x02, 0, 0, 0, 0, 0, 0, 0};
        CHECK(cm->Send_Global_Message(g1, 8, 1, -1) == 1, "sg-bcast-cpp");
        CHECK(cnc_tenmgr_send_global_message(rm, g2, 8, 1, -1) == 1, "sg-bcast-rust");
        CHECK(g1[0] == 0x02 && g2[0] == 0x02, "sg-flag-cleared");
        compare("sg-bcast", cm, rm);
        CHECK(cm->Send_Global_Message(g1, 8, 0, 3) == 1, "sg-uni-cpp");
        CHECK(cnc_tenmgr_send_global_message(rm, g2, 8, 0, 3) == 1, "sg-uni-rust");
        compare("sg-uni", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
    }
    // Receives: scripted queue contents, unknown sender, empty queues.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        cm->Create_Connection(10, (char *)"Alice", 2);
        cnc_tenmgr_create_connection(rm, 10, (char *)"Alice", 2);
        cm->Create_Connection(20, (char *)"Bob", 5);
        cnc_tenmgr_create_connection(rm, 20, (char *)"Bob", 5);
        const unsigned char *priv = (const unsigned char *)"hello-private";
        CNC_TENMGR_QueueContent_Set(1, priv, 13, 5);
        cnc_tenmgr_queue_content_set(1, priv, 13, 5);
        CNC_TENMGR_NumReceive_Set(0, 1); cnc_tenmgr_num_receive_set(0, 1);
        unsigned char b1[64], b2[64];
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        int l1 = -1, l2 = -1, c1 = -99, c2 = -99;
        CHECK(cm->Get_Private_Message(b1, &l1, &c1) == 1, "gp-hit-cpp");
        CHECK(cnc_tenmgr_get_private_message(rm, b2, &l2, &c2) == 1, "gp-hit-rust");
        CHECK(l1 == 13 && l1 == l2 && c1 == 20 && c1 == c2, "gp-hit-fields");
        CHECK(memcmp(b1, b2, 13) == 0 && memcmp(b1, "hello-private", 13) == 0, "gp-hit-buf");
        compare("gp-hit", cm, rm);

        CNC_TENMGR_QueueContent_Set(1, priv, 13, 9);
        cnc_tenmgr_queue_content_set(1, priv, 13, 9);
        CHECK(cm->Get_Private_Message(b1, &l1, &c1) == 0, "gp-unknown-cpp");
        CHECK(cnc_tenmgr_get_private_message(rm, b2, &l2, &c2) == 0, "gp-unknown-rust");
        CHECK(c1 == CONNECTION_NONE && c2 == CONNECTION_NONE, "gp-unknown-conn");
        compare("gp-unknown", cm, rm);

        CNC_TENMGR_NumReceive_Set(0, 0); cnc_tenmgr_num_receive_set(0, 0);
        CHECK(cm->Get_Private_Message(b1, &l1, &c1) == 0, "gp-empty-cpp");
        CHECK(cnc_tenmgr_get_private_message(rm, b2, &l2, &c2) == 0, "gp-empty-rust");
        compare("gp-empty", cm, rm);

        const unsigned char *glob = (const unsigned char *)"global-pkt";
        CNC_TENMGR_QueueContent_Set(0, glob, 10, 7);
        cnc_tenmgr_queue_content_set(0, glob, 10, 7);
        CNC_TENMGR_NumReceive_Set(1, 0); cnc_tenmgr_num_receive_set(1, 0);
        int a1 = -1, a2 = -1;
        CHECK(cm->Get_Global_Message(b1, &l1, &a1) == 1, "gg-hit-cpp");
        CHECK(cnc_tenmgr_get_global_message(rm, b2, &l2, &a2) == 1, "gg-hit-rust");
        CHECK(l1 == 10 && l1 == l2 && a1 == 7 && a1 == a2, "gg-hit-fields");
        CHECK(memcmp(b1, b2, 10) == 0, "gg-hit-buf");
        compare("gg-hit", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
    }
    // Queue counters, Flush_All drain, Response_Time, no-op timing/debug.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        CHECK(cm->Global_Num_Send() == 0 && cnc_tenmgr_global_num_send(rm) == 0, "gns");
        CHECK(cm->Private_Num_Send() == 0 && cnc_tenmgr_private_num_send(rm, CONNECTION_NONE) == 0, "pns");
        CNC_TENMGR_NumReceive_Set(3, 2); cnc_tenmgr_num_receive_set(3, 2);
        CHECK(cm->Global_Num_Receive() == 3 && cnc_tenmgr_global_num_receive(rm) == 3, "gnr");
        CHECK(cm->Private_Num_Receive() == 2 && cnc_tenmgr_private_num_receive(rm, CONNECTION_NONE) == 2, "pnr");
        compare("counters", cm, rm);

        // NOTE: Flush_All's `while (i++ < 1000)` reads an uninitialized
        // i in the shipped code (UB): the C++ harness binary's stack
        // garbage skips the loop entirely while the Rust translation
        // zero-initializes i and enters it. The loop body is therefore
        // not differentially comparable; Flush_All is pinned
        // Rust-side only (tenArSetOption before the loop) in parity.rs.

        CNC_TENMGR_NetResponse_Set(300); cnc_tenmgr_net_response_set(300);
        CHECK(cm->Response_Time() == 18, "resptime-cpp");
        CHECK(cnc_tenmgr_response_time(rm) == 18, "resptime-rust");
        CNC_TENMGR_NetResponse_Set(250); cnc_tenmgr_net_response_set(250);
        CHECK(cm->Response_Time() == 15, "resptime2-cpp");
        CHECK(cnc_tenmgr_response_time(rm) == 15, "resptime2-rust");
        cm->Reset_Response_Time(); cnc_tenmgr_reset_response_time(rm);
        cm->Set_Timing(1, 2, 3); cnc_tenmgr_set_timing(rm, 1, 2, 3);
        cm->Configure_Debug(0, 0, 0, NULL, 0, 0); cnc_tenmgr_configure_debug(rm, 0, 0, 0, NULL, 0, 0);
        cm->Mono_Debug_Print(1, 1); cnc_tenmgr_mono_debug_print(rm, 1, 1);
        compare("timing-noop", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
    }
    // Callbacks: incoming packet routing, player entered, pregame hook.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        cm->Init(); cnc_tenmgr_init(rm);
        Ten = cm; cnc_tenmgr_set_ten(rm);
        unsigned char pkt1[4] = {0x85, 1, 2, 3};
        unsigned char pkt2[4] = {0x85, 1, 2, 3};
        doIncomingPacket(4, pkt1, 4);
        cnc_tenmgr_do_incoming_packet(4, pkt2, 4);
        CHECK(pkt1[0] == 0x05 && pkt2[0] == 0x05, "incoming-global-flag-cleared");
        compare("incoming-global", cm, rm);
        unsigned char pkt3[4] = {0x03, 1, 2, 3};
        unsigned char pkt4[4] = {0x03, 1, 2, 3};
        doIncomingPacket(6, pkt3, 4);
        cnc_tenmgr_do_incoming_packet(6, pkt4, 4);
        compare("incoming-private", cm, rm);

        doPlayerEntered(42, 1, NULL, NULL, NULL, 0, NULL);
        cnc_tenmgr_do_player_entered(42, 1, NULL, NULL, NULL, 0, NULL);
        CHECK(Session.TenPlayerID == 42, "entered-you");
        doPlayerEntered(7, 0, NULL, NULL, NULL, 0, NULL);
        cnc_tenmgr_do_player_entered(7, 0, NULL, NULL, NULL, 0, NULL);
        compare("player-entered", cm, rm);

        cnc_tenmgr_invoke_pregame((char *)"create");
        // C++ side via the registered routine pointer:
        CNC_TENMGR_Record_Get()->PregameRoutine((char *)"create", NULL, NULL, NULL, NULL, NULL);
        compare("pregame-create", cm, rm);
        CHECK(cm->IsHost == 1, "pregame-host");
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
        Ten = NULL; cnc_tenmgr_set_ten(NULL);
    }
    // debugMessage / doAlert sinks: mono path and message box.
    {
        reset_both();
        ten_size_both(256);
        TenConnManClass *cm = make_cpp();
        void *rm = cnc_tenmgr_new();
        cm->Init(); cnc_tenmgr_init(rm);
        CNC_TENMGR_Mono_Set(1); cnc_tenmgr_mono_set(1);
        CNC_TENMGR_GameActive_Set(1); cnc_tenmgr_game_active_set(1);
        cnc_tenmgr_invoke_debug(0, (char *)"dbg-one");
        CNC_TENMGR_Record_Get()->DebugRoutine(0, (char *)"dbg-one");
        compare("debug-mono", cm, rm);
        cnc_tenmgr_invoke_alert(0, 0, (char *)"alert-one");
        CNC_TENMGR_Record_Get()->AlertRoutine(0, 0, (char *)"alert-one");
        compare("alert-mono", cm, rm);
        CNC_TENMGR_Mono_Set(0); cnc_tenmgr_mono_set(0);
        cnc_tenmgr_invoke_debug(0, (char *)"dbg-two");
        CNC_TENMGR_Record_Get()->DebugRoutine(0, (char *)"dbg-two");
        compare("debug-file", cm, rm);
        cm->~TenConnManClass(); cnc_tenmgr_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
