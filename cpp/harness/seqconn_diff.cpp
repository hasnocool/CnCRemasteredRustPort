// Differential test: SequencedConnClass from REDALERT/SEQCONN.CPP vs the
// cpp2rust translation.
//
// The shipped file is compiled out (`#if (0)//PG`); the C++ side is the
// extraction (`cpp/extracted/seqconn`), the same resurrect­ed body cpp2rust
// consumed, over stub ConnectionClass/CommQueueClass classes. The clock
// and the hardware Send are harness inputs on both sides
// (`seqconnstub.cpp` / the Rust recorder).
//
// Swept: construction and Init; Send_Packet ACK/NOACK queueing, packet
// IDs and queue-full refusal; Receive_Packet magic rejection, in/out of
// sequence DATA_ACK, DATA_NOACK, ACK marking (right and wrong ID) and
// unknown codes; Get_Packet read-once semantics; Service_Send_Queue
// first send, retry timing, NOACK self-ACK, ACK unqueueing, MaxRetries
// and Timeout failures; Service_Receive_Queue ACK emission, the resend
// re-ACK path, and read+ACK unqueueing. After every step the counters,
// queue depths/totals and the recorded sent packet (header fields and
// payload) are compared.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/seqconn \
//     cpp/harness/seqconn_diff.cpp cpp/extracted/seqconn/seqconn.cpp \
//     cpp/extracted/seqconn/seqconnstub.cpp \
//     rust/target/release/libcnc_seqconn.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "seqconn.h"

extern "C" {
void cnc_seqconn_stub_set_time(uint32_t value);
void cnc_seqconn_stub_reset_send(void);
int cnc_seqconn_stub_send_count(void);
int cnc_seqconn_stub_last_send_len(void);
char const *cnc_seqconn_stub_last_send(void);

void cnc_seqconn_r_set_time(uint32_t value);
void cnc_seqconn_r_reset_send(void);
int cnc_seqconn_r_send_count(void);
int cnc_seqconn_r_last_send_len(void);
int cnc_seqconn_r_last_send(unsigned char *out, int cap);

void *cnc_seqconn_new(int numsend, int numreceive, int maxlen,
                      unsigned short magicnum, uint32_t retry_delta,
                      uint32_t max_retries, uint32_t timeout);
void cnc_seqconn_destroy(void *c);
void cnc_seqconn_init(void *c);
int cnc_seqconn_send_packet(void *c, void const *buf, int buflen, int ack);
int cnc_seqconn_receive_packet(void *c, void const *buf, int buflen);
int cnc_seqconn_get_packet(void *c, void *buf, int *buflen);
int cnc_seqconn_service_send(void *c);
int cnc_seqconn_service_receive(void *c);
int cnc_seqconn_max_packet_len(void *c);
int cnc_seqconn_magic_num(void *c);
uint32_t cnc_seqconn_num_send_ack(void *c);
uint32_t cnc_seqconn_num_send_noack(void *c);
uint32_t cnc_seqconn_num_rec_ack(void *c);
uint32_t cnc_seqconn_num_rec_noack(void *c);
int cnc_seqconn_queue_num_send(void *c);
int cnc_seqconn_queue_num_receive(void *c);
uint32_t cnc_seqconn_queue_send_total(void *c);
uint32_t cnc_seqconn_queue_receive_total(void *c);
}

namespace {

// Expose the protected queue services and counters for comparison.
struct TestConn : SequencedConnClass {
    TestConn(int numsend, int numreceive, int maxlen, unsigned short magic,
             uint32_t retry, uint32_t retries, uint32_t timeout)
        : SequencedConnClass(numsend, numreceive, maxlen, magic, retry,
                             retries, timeout) {}
    int SvcSend() { return Service_Send_Queue(); }
    int SvcRecv() { return Service_Receive_Queue(); }
    uint32_t SendAck() const { return NumSendAck; }
    uint32_t SendNoAck() const { return NumSendNoAck; }
    uint32_t RecAck() const { return NumRecAck; }
    uint32_t RecNoAck() const { return NumRecNoAck; }
};

int failures = 0;
int checks = 0;

void check_eq(long got, long want, char const *what, int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %ld want %ld (case %d)\n", what, got,
                    want, index);
    }
}

struct Pair {
    TestConn c;
    void *r;
    Pair(int ns, int nr, int maxlen, unsigned short magic, uint32_t retry,
         uint32_t retries, uint32_t timeout)
        : c(ns, nr, maxlen, magic, retry, retries, timeout),
          r(cnc_seqconn_new(ns, nr, maxlen, magic, retry, retries, timeout)) {}
    ~Pair() { cnc_seqconn_destroy(r); }
};

void check_state(Pair &p, char const *what, int index) {
    check_eq(cnc_seqconn_num_send_ack(p.r), p.c.SendAck(), what, index);
    check_eq(cnc_seqconn_num_send_noack(p.r), p.c.SendNoAck(), what, index);
    check_eq(cnc_seqconn_num_rec_ack(p.r), p.c.RecAck(), what, index);
    check_eq(cnc_seqconn_num_rec_noack(p.r), p.c.RecNoAck(), what, index);
    check_eq(cnc_seqconn_queue_num_send(p.r), p.c.Queue->Num_Send(), what,
             index);
    check_eq(cnc_seqconn_queue_num_receive(p.r), p.c.Queue->Num_Receive(),
             what, index);
}

void set_time(uint32_t t) {
    cnc_seqconn_stub_set_time(t);
    cnc_seqconn_r_set_time(t);
}

void reset_send() {
    cnc_seqconn_stub_reset_send();
    cnc_seqconn_r_reset_send();
}

// Compare the recorded sends: count, length, header fields, payload bytes.
void check_send(int index) {
    check_eq(cnc_seqconn_r_send_count(), cnc_seqconn_stub_send_count(),
             "send count", index);
    int clen = cnc_seqconn_stub_last_send_len();
    int rlen = cnc_seqconn_r_last_send_len();
    check_eq(rlen, clen, "last send len", index);
    if (clen == 0) {
        return;
    }
    std::vector<unsigned char> rbuf(clen);
    cnc_seqconn_r_last_send(rbuf.data(), clen);
    unsigned char const *cbuf =
        reinterpret_cast<unsigned char const *>(cnc_seqconn_stub_last_send());
    if (clen >= 8) {
        // Header: compare fields, not the padding byte.
        check_eq(rbuf[0] | (rbuf[1] << 8), cbuf[0] | (cbuf[1] << 8),
                 "packet magic", index);
        check_eq(rbuf[2], cbuf[2], "packet code", index);
        uint32_t rid = rbuf[4] | (rbuf[5] << 8) | (rbuf[6] << 16) |
                       ((uint32_t)rbuf[7] << 24);
        uint32_t cid = cbuf[4] | (cbuf[5] << 8) | (cbuf[6] << 16) |
                       ((uint32_t)cbuf[7] << 24);
        check_eq(rid, cid, "packet id", index);
    }
    checks++;
    if (clen > 8 && std::memcmp(rbuf.data() + 8, cbuf + 8, clen - 8) != 0) {
        failures++;
        std::printf("FAILURES: sent payload mismatch (case %d)\n", index);
    }
}

// Build a wire packet: header (magic, code, pad=0, id LE) + payload.
std::vector<unsigned char> packet(unsigned short magic, int code,
                                  uint32_t id, char const *payload) {
    std::vector<unsigned char> v(8);
    v[0] = magic & 0xFF;
    v[1] = (magic >> 8) & 0xFF;
    v[2] = (unsigned char)code;
    v[3] = 0;
    v[4] = id & 0xFF;
    v[5] = (id >> 8) & 0xFF;
    v[6] = (id >> 16) & 0xFF;
    v[7] = (id >> 24) & 0xFF;
    if (payload) {
        v.insert(v.end(), payload, payload + std::strlen(payload));
    }
    return v;
}

int send_both(Pair &p, char const *data, int ack) {
    int clen = (int)std::strlen(data);
    int cr = p.c.Send_Packet(const_cast<char *>(data), clen, ack);
    int rr = cnc_seqconn_send_packet(p.r, data, clen, ack);
    return cr == rr ? cr : -100 - cr * 10 - rr;
}

int recv_both(Pair &p, std::vector<unsigned char> const &pkt) {
    int cr = p.c.Receive_Packet(const_cast<unsigned char *>(pkt.data()),
                                (int)pkt.size());
    int rr = cnc_seqconn_receive_packet(p.r, pkt.data(), (int)pkt.size());
    return cr == rr ? cr : -100 - cr * 10 - rr;
}

void get_both(Pair &p, int index, char const *want) {
    unsigned char cbuf[128];
    unsigned char rbuf[128];
    int clen = -7;
    int rlen = -7;
    int cr = p.c.Get_Packet(cbuf, &clen);
    int rr = cnc_seqconn_get_packet(p.r, rbuf, &rlen);
    check_eq(rr, cr, "get_packet result", index);
    if (cr) {
        check_eq(rlen, clen, "get_packet len", index);
        checks++;
        if (std::memcmp(cbuf, rbuf, clen) != 0) {
            failures++;
            std::printf("FAILURES: get_packet payload (case %d)\n", index);
        }
        if (want) {
            checks++;
            if ((int)std::strlen(want) != clen ||
                std::memcmp(cbuf, want, clen) != 0) {
                failures++;
                std::printf("FAILURES: get_packet want (case %d)\n", index);
            }
        }
    }
}

constexpr unsigned short MAGIC = 0xBEEF;
constexpr uint32_t NO_LIMIT = 0xFFFFFFFFu;

void case_ctor_init(int index) {
    Pair p(4, 4, 100, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    check_eq(cnc_seqconn_max_packet_len(p.r), 108, "max packet len", index);
    check_eq(cnc_seqconn_magic_num(p.r), MAGIC, "magic", index);
    check_state(p, "ctor counters", index);
    send_both(p, "hello", 1);
    p.c.Init();
    cnc_seqconn_init(p.r);
    check_state(p, "after init", index);
    check_eq(cnc_seqconn_queue_send_total(p.r), 0, "send total reset", index);
}

void case_send_ack_service(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    check_eq(send_both(p, "hello", 1), 1, "send ack", index);
    check_state(p, "after send ack", index);
    reset_send();
    set_time(1000);
    check_eq(p.c.SvcSend(), cnc_seqconn_service_send(p.r), "svc send 1", index);
    check_send(index);
    // Too soon to resend.
    reset_send();
    set_time(1030);
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_eq(cnc_seqconn_stub_send_count(), 0, "no early resend cpp", index);
    check_send(index);
    // Retry window elapsed: resend.
    reset_send();
    set_time(1061);
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_send(index);
    // ACK it, then service unqueues without sending.
    recv_both(p, packet(MAGIC, 2, 0, nullptr));
    reset_send();
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_eq(cnc_seqconn_stub_send_count(), 0, "ack unqueue no send", index);
    check_state(p, "after ack unqueue", index);
}

void case_send_noack_and_full(int index) {
    Pair p(2, 2, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    check_eq(send_both(p, "aa", 0), 1, "send noack 1", index);
    check_eq(send_both(p, "bb", 0), 1, "send noack 2", index);
    check_eq(send_both(p, "cc", 0), 0, "queue full", index);
    check_state(p, "after noack sends", index);
    reset_send();
    set_time(5000);
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_send(index); // first packet, id 0
    // NOACK self-ACKs on first send: next service unqueues it silently.
    reset_send();
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_eq(cnc_seqconn_stub_send_count(), 0, "noack unqueue no send", index);
    check_state(p, "after noack unqueue", index);
}

void case_receive(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    // Bad magic.
    check_eq(recv_both(p, packet(0x1234, 1, 0, "xx")), 0, "bad magic", index);
    // Unknown code: accepted, ignored.
    check_eq(recv_both(p, packet(MAGIC, 99, 0, "xx")), 1, "unknown code", index);
    check_state(p, "after bad/unknown", index);
    // DATA_NOACK always saved.
    check_eq(recv_both(p, packet(MAGIC, 1, 7, "data")), 1, "noack recv", index);
    check_state(p, "after noack recv", index);
    get_both(p, index, "data");
    get_both(p, index, nullptr); // read-once
    // DATA_ACK out of sequence (expecting id 0).
    check_eq(recv_both(p, packet(MAGIC, 0, 5, "late")), 1, "ack oos", index);
    check_state(p, "after oos ack", index);
    // In-sequence DATA_ACK x2.
    check_eq(recv_both(p, packet(MAGIC, 0, 0, "one")), 1, "ack id0", index);
    check_eq(recv_both(p, packet(MAGIC, 0, 1, "two")), 1, "ack id1", index);
    check_state(p, "after ack recv", index);
}

void case_receive_service_ack(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    recv_both(p, packet(MAGIC, 0, 0, "one"));
    reset_send();
    check_eq(p.c.SvcRecv(), cnc_seqconn_service_receive(p.r), "svc recv", index);
    check_send(index); // ACK packet id 0
    // Resend of id0: marks the queued entry not-ACK'd; service re-ACKs.
    recv_both(p, packet(MAGIC, 0, 0, "one"));
    reset_send();
    p.c.SvcRecv();
    cnc_seqconn_service_receive(p.r);
    check_send(index);
    check_state(p, "after re-ack", index);
}

void case_receive_unqueue_after_read(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    recv_both(p, packet(MAGIC, 1, 0, "first"));
    recv_both(p, packet(MAGIC, 1, 1, "second"));
    get_both(p, index, "first");
    reset_send();
    p.c.SvcRecv();
    cnc_seqconn_service_receive(p.r);
    check_state(p, "after read+ack unqueue", index);
    get_both(p, index, "second");
}

void case_ack_wrong_id(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    send_both(p, "ping", 1);
    recv_both(p, packet(MAGIC, 2, 9, nullptr)); // ACK for id 9: ignored
    reset_send();
    set_time(9000);
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    check_send(index); // resend of id 0 proves it was not marked
    check_state(p, "after wrong ack", index);
}

void case_max_retries(int index) {
    Pair p(4, 4, 64, MAGIC, 60, 2, NO_LIMIT);
    send_both(p, "ping", 1);
    set_time(1000);
    reset_send();
    check_eq(p.c.SvcSend(), 1, "retry send1 cpp", index);
    cnc_seqconn_service_send(p.r);
    set_time(2000);
    reset_send();
    int cr = p.c.SvcSend();
    int rr = cnc_seqconn_service_send(p.r);
    check_eq(rr, cr, "retry send2 result", index);
    check_send(index);
    set_time(3000);
    reset_send();
    cr = p.c.SvcSend();
    rr = cnc_seqconn_service_send(p.r);
    check_eq(cr, 0, "max retries exceeded cpp", index);
    check_eq(rr, cr, "max retries result", index);
    check_send(index);
}

void case_timeout(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, 100);
    send_both(p, "ping", 1);
    set_time(1000);
    p.c.SvcSend();
    cnc_seqconn_service_send(p.r);
    set_time(1150);
    reset_send();
    int cr = p.c.SvcSend();
    int rr = cnc_seqconn_service_send(p.r);
    check_eq(cr, 0, "timeout exceeded cpp", index);
    check_eq(rr, cr, "timeout result", index);
    check_send(index);
}

void case_empty_services(int index) {
    Pair p(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    reset_send();
    check_eq(p.c.SvcSend(), 1, "empty send svc cpp", index);
    check_eq(cnc_seqconn_service_send(p.r), 1, "empty send svc rust", index);
    check_eq(p.c.SvcRecv(), 1, "empty recv svc cpp", index);
    check_eq(cnc_seqconn_service_receive(p.r), 1, "empty recv svc rust", index);
    check_send(index);
}

} // namespace

int main() {
    std::printf("SequencedConnClass differential test (original C++ "
                "semantics vs translated Rust)\n");
    int index = 0;
    case_ctor_init(index++);
    case_send_ack_service(index++);
    case_send_noack_and_full(index++);
    case_receive(index++);
    case_receive_service_ack(index++);
    case_receive_unqueue_after_read(index++);
    case_ack_wrong_id(index++);
    case_max_retries(index++);
    case_timeout(index++);
    case_empty_services(index++);
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
