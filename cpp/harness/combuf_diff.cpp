// Differential test: CommBufferClass from REDALERT/COMBUF.CPP vs the
// cpp2rust translation.
//
// The C++ side is the extraction (`cpp/extracted/combuf`): the shipped
// queue logic over `combufstub.h` (mono recorders forwarding into the
// Rust recorder, `ConnectionClass::Command_Name`). Both sides run the
// same operations in lockstep; after every step the full queue state
// (header, index arrays, per-entry scalars and buffer bytes) and, for
// the mono printers, the recorded mono log are compared.
//
// Swept: construction, queue/unqueue send and receive (including
// oversize packets, oversize extras, full queues and middle-index
// removal shifting the index array), Init/Init_Send_Queue, the
// response-time statistics across the 256-sample switch, and both
// mono debug printers (narrow delegation and the wide layout) with
// and without the Configure_Debug name table.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/combuf -isystem cpp/win32shim \
//     cpp/harness/combuf_diff.cpp cpp/extracted/combuf/combuf.cpp \
//     cpp/extracted/combuf/combufstub.cpp \
//     rust/target/release/libcnc_combuf.a -lpthread -ldl -lm \
//     -o /tmp/cnc_combuf_diff
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#define private public
#include "combuf.h"
#undef private

extern "C" {
void *cnc_combuf_new(int numsend, int numreceive, int maxlen, int extralen);
void cnc_combuf_destroy(void *ptr);
void cnc_combuf_init(void *ptr);
void cnc_combuf_init_send_queue(void *ptr);
int cnc_combuf_queue_send(void *ptr, void *buf, int buflen, void *extrabuf, int extralen);
int cnc_combuf_unqueue_send(void *ptr, void *buf, int *buflen, int index, void *extrabuf, int *extralen);
int cnc_combuf_queue_receive(void *ptr, void *buf, int buflen, void *extrabuf, int extralen);
int cnc_combuf_unqueue_receive(void *ptr, void *buf, int *buflen, int index, void *extrabuf, int *extralen);
void cnc_combuf_add_delay(void *ptr, uint64_t delay);
uint64_t cnc_combuf_avg_response_time(void *ptr);
uint64_t cnc_combuf_max_response_time(void *ptr);
void cnc_combuf_reset_response_time(void *ptr);
void cnc_combuf_configure_debug(void *ptr, int offset, int size, char **names, int start, int count);
void cnc_combuf_mono_debug_print(void *ptr, int refresh);
void cnc_combuf_mono_debug_print2(void *ptr, int refresh);
int cnc_combuf_snapshot(void *ptr, int64_t *out, int len);
int cnc_combuf_send_buffer(void *ptr, int slot, char *out, int cap);
int cnc_combuf_send_extra(void *ptr, int slot, char *out, int cap);
int cnc_combuf_receive_buffer(void *ptr, int slot, char *out, int cap);
int cnc_combuf_receive_extra(void *ptr, int slot, char *out, int cap);
void cnc_combuf_mono_log_reset(void);
int cnc_combuf_mono_log_copy(char *out, int cap);
}

namespace {

int checks = 0;
int failures = 0;
int case_id = 0;

void check_eq(int64_t actual, int64_t expected, const char *what) {
    checks++;
    if (actual != expected) {
        failures++;
        std::printf("FAILURE: %s (case %d): rust=%lld cpp=%lld\n", what, case_id,
                    (long long)actual, (long long)expected);
    }
}

void check_bytes(void const *actual, void const *expected, int len, const char *what) {
    checks++;
    if (len > 0 && std::memcmp(actual, expected, (size_t)len) != 0) {
        failures++;
        std::printf("FAILURE: %s (case %d): buffer bytes differ\n", what, case_id);
    }
}

// The snapshot layout shared with `cnc_combuf_snapshot` (lib.rs).
std::vector<int64_t> cpp_snapshot(CommBufferClass const &q) {
    std::vector<int64_t> cells;
    cells.push_back(q.MaxSend);
    cells.push_back(q.MaxReceive);
    cells.push_back(q.MaxPacketSize);
    cells.push_back(q.MaxExtraSize);
    cells.push_back((int64_t)q.DelaySum);
    cells.push_back((int64_t)q.NumDelay);
    cells.push_back((int64_t)q.MeanDelay);
    cells.push_back((int64_t)q.MaxDelay);
    cells.push_back(q.SendCount);
    cells.push_back((int64_t)q.SendTotal);
    cells.push_back(q.ReceiveCount);
    cells.push_back((int64_t)q.ReceiveTotal);
    cells.push_back(q.DebugOffset);
    cells.push_back(q.DebugSize);
    cells.push_back(q.DebugNameStart);
    cells.push_back(q.DebugNameCount);
    for (int i = 0; i < q.MaxSend; i++) cells.push_back(q.SendIndex[i]);
    for (int i = 0; i < q.MaxReceive; i++) cells.push_back(q.ReceiveIndex[i]);
    for (int i = 0; i < q.MaxSend; i++) {
        SendQueueType const &e = q.SendQueue[i];
        cells.push_back(e.IsActive);
        cells.push_back(e.IsACK);
        cells.push_back((int64_t)e.FirstTime);
        cells.push_back((int64_t)e.LastTime);
        cells.push_back((int64_t)e.SendCount);
        cells.push_back(e.BufLen);
        cells.push_back(e.ExtraLen);
    }
    for (int i = 0; i < q.MaxReceive; i++) {
        ReceiveQueueType const &e = q.ReceiveQueue[i];
        cells.push_back(e.IsActive);
        cells.push_back(e.IsRead);
        cells.push_back(e.IsACK);
        cells.push_back(e.BufLen);
        cells.push_back(e.ExtraLen);
    }
    return cells;
}

void compare_state(CommBufferClass const &cpp, void *rust, const char *what) {
    std::vector<int64_t> expected = cpp_snapshot(cpp);
    std::vector<int64_t> actual(expected.size(), -9999);
    int needed = cnc_combuf_snapshot(rust, actual.data(), (int)actual.size());
    check_eq(needed, (int64_t)expected.size(), what);
    int n = needed < (int)expected.size() ? needed : (int)expected.size();
    for (int i = 0; i < n; i++) {
        checks++;
        if (actual[i] != expected[i]) {
            failures++;
            std::printf("FAILURE: %s cell %d (case %d): rust=%lld cpp=%lld\n", what, i,
                        case_id, (long long)actual[i], (long long)expected[i]);
            break;
        }
    }
    // Buffer bytes per slot.
    std::vector<char> rbuf(64), ebuf(64);
    for (int i = 0; i < cpp.MaxSend; i++) {
        int rlen = cnc_combuf_send_buffer(rust, i, rbuf.data(), (int)rbuf.size());
        check_eq(rlen, cpp.SendQueue[i].BufLen, "send buflen");
        if (rlen > 0 && cpp.SendQueue[i].Buffer)
            check_bytes(rbuf.data(), cpp.SendQueue[i].Buffer, rlen, "send buffer");
        int elen = cnc_combuf_send_extra(rust, i, rbuf.data(), (int)rbuf.size());
        check_eq(elen, cpp.SendQueue[i].ExtraLen, "send extralen");
        if (elen > 0 && cpp.SendQueue[i].ExtraBuffer)
            check_bytes(rbuf.data(), cpp.SendQueue[i].ExtraBuffer, elen, "send extra");
    }
    for (int i = 0; i < cpp.MaxReceive; i++) {
        int rlen = cnc_combuf_receive_buffer(rust, i, rbuf.data(), (int)rbuf.size());
        check_eq(rlen, cpp.ReceiveQueue[i].BufLen, "receive buflen");
        if (rlen > 0 && cpp.ReceiveQueue[i].Buffer)
            check_bytes(rbuf.data(), cpp.ReceiveQueue[i].Buffer, rlen, "receive buffer");
        int elen = cnc_combuf_receive_extra(rust, i, rbuf.data(), (int)rbuf.size());
        check_eq(elen, cpp.ReceiveQueue[i].ExtraLen, "receive extralen");
        if (elen > 0 && cpp.ReceiveQueue[i].ExtraBuffer)
            check_bytes(rbuf.data(), cpp.ReceiveQueue[i].ExtraBuffer, elen, "receive extra");
    }
}

std::string mono_copy() {
    std::vector<char> buf(65536);
    int len = cnc_combuf_mono_log_copy(buf.data(), (int)buf.size());
    if (len < 0) len = 0;
    if (len >= (int)buf.size()) len = (int)buf.size() - 1;
    return std::string(buf.data(), (size_t)len);
}

void compare_mono(CommBufferClass &cpp, void *rust, bool second, int refresh, const char *what) {
    cnc_combuf_mono_log_reset();
    if (second) cpp.Mono_Debug_Print2(refresh); else cpp.Mono_Debug_Print(refresh);
    std::string expected = mono_copy();
    cnc_combuf_mono_log_reset();
    if (second) cnc_combuf_mono_debug_print2(rust, refresh); else cnc_combuf_mono_debug_print(rust, refresh);
    std::string actual = mono_copy();
    checks++;
    if (actual != expected) {
        failures++;
        std::printf("FAILURE: %s mono log (case %d):\n--- rust ---\n%s\n--- cpp ---\n%s\n",
                    what, case_id, actual.c_str(), expected.c_str());
    }
}

struct CommHdr {
    unsigned short MagicNumber;
    unsigned char Code;
    unsigned long PacketID;
};

void make_packet(char *buf, int len, unsigned long id, unsigned char code, int debug_val) {
    std::memset(buf, 'P', (size_t)len);
    CommHdr *hdr = (CommHdr *)buf;
    hdr->MagicNumber = 0x1234;
    hdr->Code = code;
    hdr->PacketID = id;
    if (len >= 20) {
        int v = debug_val;
        std::memcpy(buf + 16, &v, sizeof(v));
    }
}

char *debug_names[] = {(char *)"zero", (char *)"one", (char *)"two", (char *)"three"};

} // namespace

int main() {
    std::printf("CommBufferClass differential test (original C++ semantics vs translated Rust)\n");

    // ---- main queue pair -------------------------------------------------
    {
        CommBufferClass cpp(4, 3, 16, 4);
        // Shipped Init() never writes DebugNameStart (uninitialized
        // until Configure_Debug); the Rust side zero-initializes, so
        // pin the C++ cell to 0 for the snapshot comparison.
        cpp.DebugNameStart = 0;
        void *rust = cnc_combuf_new(4, 3, 16, 4);
        compare_state(cpp, rust, "construct");

        char pkt[32];
        char out[32];
        char extra_out[16];
        int blen = 0, elen = 0;

        make_packet(pkt, 12, 42, 7, 2);
        check_eq(cnc_combuf_queue_send(rust, pkt, 12, (void *)"xy", 2),
                 cpp.Queue_Send(pkt, 12, (void *)"xy", 2), "queue_send 1");
        compare_state(cpp, rust, "queue_send 1");

        make_packet(pkt, 12, 43, 9, 1);
        check_eq(cnc_combuf_queue_send(rust, pkt, 12, NULL, 0),
                 cpp.Queue_Send(pkt, 12, NULL, 0), "queue_send 2");
        compare_state(cpp, rust, "queue_send 2");

        // Oversize packet rejected on both.
        make_packet(pkt, 17, 44, 1, 0);
        check_eq(cnc_combuf_queue_send(rust, pkt, 17, NULL, 0),
                 cpp.Queue_Send(pkt, 17, NULL, 0), "queue_send oversize");
        compare_state(cpp, rust, "queue_send oversize");

        // Oversize extra: packet queued, extra dropped.
        make_packet(pkt, 8, 45, 2, 0);
        check_eq(cnc_combuf_queue_send(rust, pkt, 8, (void *)"toolong!", 8),
                 cpp.Queue_Send(pkt, 8, (void *)"toolong!", 8), "queue_send big extra");
        compare_state(cpp, rust, "queue_send big extra");

        make_packet(pkt, 8, 46, 3, 0);
        check_eq(cnc_combuf_queue_send(rust, pkt, 8, NULL, 0),
                 cpp.Queue_Send(pkt, 8, NULL, 0), "queue_send 4");
        compare_state(cpp, rust, "queue_send 4");

        // Full now.
        make_packet(pkt, 8, 47, 4, 0);
        check_eq(cnc_combuf_queue_send(rust, pkt, 8, NULL, 0),
                 cpp.Queue_Send(pkt, 8, NULL, 0), "queue_send full");
        compare_state(cpp, rust, "queue_send full");

        // Unqueue the middle entry; indices shift.
        std::memset(out, 0, sizeof(out));
        int rrc = cnc_combuf_unqueue_send(rust, out, &blen, 1, extra_out, &elen);
        char rout[32]; std::memcpy(rout, out, sizeof(out));
        int rlen = blen, relen = elen;
        std::memset(out, 0, sizeof(out));
        int crc = cpp.UnQueue_Send(out, &blen, 1, extra_out, &elen);
        check_eq(rrc, crc, "unqueue_send mid rc");
        check_eq(rlen, blen, "unqueue_send mid len");
        check_eq(relen, elen, "unqueue_send mid elen");
        check_bytes(rout, out, rlen, "unqueue_send mid bytes");
        compare_state(cpp, rust, "unqueue_send mid");

        // Receive queue.
        make_packet(pkt, 12, 100, 5, 3);
        check_eq(cnc_combuf_queue_receive(rust, pkt, 12, (void *)"ex", 2),
                 cpp.Queue_Receive(pkt, 12, (void *)"ex", 2), "queue_receive 1");
        compare_state(cpp, rust, "queue_receive 1");
        make_packet(pkt, 12, 101, 6, 0);
        check_eq(cnc_combuf_queue_receive(rust, pkt, 12, NULL, 0),
                 cpp.Queue_Receive(pkt, 12, NULL, 0), "queue_receive 2");
        compare_state(cpp, rust, "queue_receive 2");

        std::memset(out, 0, sizeof(out));
        rrc = cnc_combuf_unqueue_receive(rust, out, &blen, 0, extra_out, &elen);
        std::memcpy(rout, out, sizeof(out));
        rlen = blen; relen = elen;
        std::memset(out, 0, sizeof(out));
        crc = cpp.UnQueue_Receive(out, &blen, 0, extra_out, &elen);
        check_eq(rrc, crc, "unqueue_receive rc");
        check_eq(rlen, blen, "unqueue_receive len");
        check_bytes(rout, out, rlen, "unqueue_receive bytes");
        compare_state(cpp, rust, "unqueue_receive");

        // Mono printers on the live queues (no debug config yet).
        compare_mono(cpp, rust, true, 1, "print2 no-config");
        compare_mono(cpp, rust, false, 0, "print delegates");

        // Configure debug names (int at offset 16) and reprint.
        cpp.Configure_Debug(16, 4, debug_names, 0, 4);
        cnc_combuf_configure_debug(rust, 16, 4, debug_names, 0, 4);
        compare_state(cpp, rust, "configure_debug");
        compare_mono(cpp, rust, true, 1, "print2 configured");
        compare_mono(cpp, rust, true, 0, "print2 configured norefresh");

        // Init_Send_Queue clears only the send side.
        cpp.Init_Send_Queue();
        cnc_combuf_init_send_queue(rust);
        compare_state(cpp, rust, "init_send_queue");

        // Delay statistics across the 256-sample switch.
        cpp.Reset_Response_Time();
        cnc_combuf_reset_response_time(rust);
        for (int i = 0; i < 300; i++) {
            unsigned long d = (unsigned long)((i * 37 + 11) % 251);
            cpp.Add_Delay(d);
            cnc_combuf_add_delay(rust, d);
            check_eq((int64_t)cnc_combuf_avg_response_time(rust), (int64_t)cpp.Avg_Response_Time(), "avg delay");
            check_eq((int64_t)cnc_combuf_max_response_time(rust), (int64_t)cpp.Max_Response_Time(), "max delay");
        }
        compare_state(cpp, rust, "delays");

        cpp.Init();
        cnc_combuf_init(rust);
        compare_state(cpp, rust, "init");

        // Unqueue from empty.
        check_eq(cnc_combuf_unqueue_send(rust, out, &blen, 0, NULL, NULL),
                 cpp.UnQueue_Send(out, &blen, 0, NULL, NULL), "unqueue empty");
        compare_state(cpp, rust, "unqueue empty");

        cnc_combuf_destroy(rust);
    }
    case_id++;

    // ---- wide mono layout (MaxSend > 16) ---------------------------------
    {
        CommBufferClass cpp(20, 18, 16, 0);
        cpp.DebugNameStart = 0; // see above
        void *rust = cnc_combuf_new(20, 18, 16, 0);
        char pkt[16];
        for (int i = 0; i < 5; i++) {
            make_packet(pkt, 16, (unsigned long)(1000 + i), (unsigned char)i, 0);
            check_eq(cnc_combuf_queue_send(rust, pkt, 16, NULL, 0),
                     cpp.Queue_Send(pkt, 16, NULL, 0), "wide queue_send");
            make_packet(pkt, 16, (unsigned long)(2000 + i), (unsigned char)(i + 2), 0);
            check_eq(cnc_combuf_queue_receive(rust, pkt, 16, NULL, 0),
                     cpp.Queue_Receive(pkt, 16, NULL, 0), "wide queue_receive");
        }
        compare_state(cpp, rust, "wide queues");
        compare_mono(cpp, rust, false, 1, "wide print");
        compare_mono(cpp, rust, false, 0, "wide print norefresh");
        compare_mono(cpp, rust, true, 1, "wide print2");
        cnc_combuf_destroy(rust);
    }

    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
