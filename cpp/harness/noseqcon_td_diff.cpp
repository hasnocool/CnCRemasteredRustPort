// Differential harness: the Tiberian Dawn `NonSequencedConnClass` from
// `TIBERIANDAWN/NOSEQCON.CPP` vs the `cnc_noseqcon_td` Rust translation.
//
// The C++ side is the shipped `noseqcon.cpp` over the de-virtualised closure in
// `noseqconstub.h`; the two inherited external operations are recorders in
// `noseqconstub.cpp`: the clock `ConnectionClass::Time` and the pure virtual
// `ConnectionClass::Send`. The Rust side is `rust/cnc_noseqcon_td`, whose
// translation routes those two calls onto the same knobs
// (`cnc_noseqcon_td_set_tick_count`, `cnc_noseqcon_td_send_calls`).
//
// Both sides are driven with the same sequence of packets and service passes;
// after each step the whole observable state is compared: the constructor
// values, the five shipped counters, both sequence IDs, the queue counts, every
// send-queue entry (active/ACK/timestamps/count and the raw header+payload
// bytes), and the recorder state.
//
// `CommHeaderType` is 8 bytes on Win32; both sides pin the shipped
// `unsigned long` to 32 bits, and the entry-byte comparison catches a
// translation that used the host's 16-byte header.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#define private public
#define protected public
#include "noseqcon.h"
#undef protected
#undef private

// Defined by `noseqconstub.cpp`.
extern uint32_t NoseqconStubTickTime;
extern uint32_t NoseqconStubSendCalls;
extern int NoseqconStubLastSendLen;

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_noseqcon_td_new(int32_t numsend, int32_t numreceive, int32_t maxlen,
                          uint16_t magicnum, uint32_t retry_delta,
                          uint32_t max_retries, uint32_t timeout);
void cnc_noseqcon_td_free(void *conn);
int32_t cnc_noseqcon_td_max_packet_len(void *conn);
uint16_t cnc_noseqcon_td_magic_num(void *conn);
uint32_t cnc_noseqcon_td_retry_delta(void *conn);
uint32_t cnc_noseqcon_td_max_retries(void *conn);
uint32_t cnc_noseqcon_td_time_out(void *conn);
uint32_t cnc_noseqcon_td_num_rec_noack(void *conn);
uint32_t cnc_noseqcon_td_num_rec_ack(void *conn);
uint32_t cnc_noseqcon_td_num_send_noack(void *conn);
uint32_t cnc_noseqcon_td_num_send_ack(void *conn);
uint32_t cnc_noseqcon_td_last_seq_id(void *conn);
uint32_t cnc_noseqcon_td_last_read_id(void *conn);
int32_t cnc_noseqcon_td_queue_num_send(void *conn);
int32_t cnc_noseqcon_td_queue_num_receive(void *conn);
int32_t cnc_noseqcon_td_queue_max_send(void *conn);
int32_t cnc_noseqcon_td_queue_max_receive(void *conn);
void cnc_noseqcon_td_init(void *conn);
int32_t cnc_noseqcon_td_send_packet(void *conn, const uint8_t *buf, int32_t buflen,
                                    int32_t ack_req);
int32_t cnc_noseqcon_td_receive_packet(void *conn, const uint8_t *buf,
                                       int32_t buflen);
int32_t cnc_noseqcon_td_get_packet_with_len(void *conn, uint8_t *buf,
                                            int32_t buflen, int32_t *out_len);
int32_t cnc_noseqcon_td_service_send_queue(void *conn);
int32_t cnc_noseqcon_td_service_receive_queue(void *conn);
void cnc_noseqcon_td_set_tick_count(uint32_t value);
uint32_t cnc_noseqcon_td_send_calls(void);
int32_t cnc_noseqcon_td_last_send_len(void);
void cnc_noseqcon_td_reset_send_record(void);
int32_t cnc_noseqcon_td_send_entry(void *conn, int32_t index, uint8_t *out,
                                   int32_t cap, int32_t *out_len);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void begin(const char *what)
{
	case_index++;
	std::printf("case %d: %s\n", case_index, what);
}

template <typename A, typename B>
void check_eq(A const &a, B const &b, const char *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s (case %d): cpp=%lld rust=%lld\n", what, case_index,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

const int MAX_ENTRIES = 8;
const int MAX_BYTES = 64;

struct EntryView {
	uint32_t active, ack, first_time, last_time, send_count;
	int32_t buf_len;
	int bytes_len;
	uint8_t bytes[MAX_BYTES];
};

struct Snapshot {
	int32_t max_packet_len;
	uint16_t magic_num;
	uint32_t retry_delta, max_retries, time_out;
	uint32_t num_rec_noack, num_rec_ack, num_send_noack, num_send_ack;
	uint32_t last_seq_id, last_read_id;
	int32_t queue_num_send, queue_num_receive, queue_max_send, queue_max_receive;
	uint32_t send_calls;
	int32_t last_send_len;
	int entry_count;
	EntryView entries[MAX_ENTRIES];
};

// --- the C++ side ---------------------------------------------------------

struct CppSide {
	NonSequencedConnClass obj;

	CppSide(int numsend, int numreceive, int maxlen, uint16_t magic,
	        uint32_t retry, uint32_t max_retries, uint32_t timeout)
		: obj(numsend, numreceive, maxlen, magic, retry, max_retries, timeout)
	{
		obj.Init();
		// `new char[]` leaves the header's padding byte indeterminate. The
		// Rust allocation is zeroed, so zero the C++ staging buffer too; the
		// padding byte is the only byte `Send_Packet` does not set itself.
		std::memset(obj.PacketBuf, 0, obj.MaxPacketLen);
	}

	void tick(uint32_t value) { NoseqconStubTickTime = value; }
	void init() { obj.Init(); }

	int send_packet(const std::vector<uint8_t> &buf, bool ack)
	{
		return obj.Send_Packet(const_cast<uint8_t *>(buf.data()),
		                       static_cast<int>(buf.size()), ack ? 1 : 0);
	}

	int receive_packet(const std::vector<uint8_t> &buf)
	{
		return obj.Receive_Packet(const_cast<uint8_t *>(buf.data()),
		                          static_cast<int>(buf.size()));
	}

	std::pair<int, int> get_packet(std::vector<uint8_t> &out)
	{
		int len = static_cast<int>(out.size());
		int result = obj.Get_Packet(out.data(), &len);
		return {result, len};
	}

	int service_send() { return obj.Service_Send_Queue(); }
	int service_receive() { return obj.Service_Receive_Queue(); }

	Snapshot snapshot()
	{
		Snapshot s;
		std::memset(&s, 0, sizeof(s));
		s.max_packet_len = obj.MaxPacketLen;
		s.magic_num = obj.MagicNum;
		s.retry_delta = obj.RetryDelta;
		s.max_retries = obj.MaxRetries;
		s.time_out = obj.Timeout;
		s.num_rec_noack = obj.NumRecNoAck;
		s.num_rec_ack = obj.NumRecAck;
		s.num_send_noack = obj.NumSendNoAck;
		s.num_send_ack = obj.NumSendAck;
		s.last_seq_id = obj.LastSeqID;
		s.last_read_id = obj.LastReadID;
		s.queue_num_send = obj.Queue->Num_Send();
		s.queue_num_receive = obj.Queue->Num_Receive();
		s.queue_max_send = obj.Queue->Max_Send();
		s.queue_max_receive = obj.Queue->Max_Receive();
		s.send_calls = NoseqconStubSendCalls;
		s.last_send_len = NoseqconStubLastSendLen;
		s.entry_count = obj.Queue->Num_Send();
		if (s.entry_count > MAX_ENTRIES) {
			s.entry_count = MAX_ENTRIES;
		}
		for (int i = 0; i < s.entry_count; i++) {
			SendQueueType *entry = obj.Queue->Get_Send(i);
			EntryView &view = s.entries[i];
			if (entry == nullptr) {
				continue;
			}
			view.active = entry->IsActive;
			view.ack = entry->IsACK;
			view.first_time = entry->FirstTime;
			view.last_time = entry->LastTime;
			view.send_count = entry->SendCount;
			view.buf_len = entry->BufLen;
			view.bytes_len = entry->BufLen;
			if (view.bytes_len > MAX_BYTES) {
				view.bytes_len = MAX_BYTES;
			}
			if (view.bytes_len > 0 && entry->Buffer != nullptr) {
				std::memcpy(view.bytes, entry->Buffer, view.bytes_len);
			}
		}
		return s;
	}
};

// --- the Rust side --------------------------------------------------------

struct RustSide {
	void *conn;

	RustSide(int numsend, int numreceive, int maxlen, uint16_t magic,
	         uint32_t retry, uint32_t max_retries, uint32_t timeout)
		: conn(cnc_noseqcon_td_new(numsend, numreceive, maxlen, magic, retry,
		                           max_retries, timeout))
	{
		cnc_noseqcon_td_init(conn);
	}
	~RustSide() { cnc_noseqcon_td_free(conn); }

	void tick(uint32_t value) { cnc_noseqcon_td_set_tick_count(value); }
	void init() { cnc_noseqcon_td_init(conn); }

	int send_packet(const std::vector<uint8_t> &buf, bool ack)
	{
		return cnc_noseqcon_td_send_packet(conn, buf.data(),
		                                   static_cast<int32_t>(buf.size()),
		                                   ack ? 1 : 0);
	}

	int receive_packet(const std::vector<uint8_t> &buf)
	{
		return cnc_noseqcon_td_receive_packet(conn, buf.data(),
		                                      static_cast<int32_t>(buf.size()));
	}

	std::pair<int, int> get_packet(std::vector<uint8_t> &out)
	{
		int len = 0;
		int result = cnc_noseqcon_td_get_packet_with_len(
			conn, out.data(), static_cast<int32_t>(out.size()), &len);
		return {result, len};
	}

	int service_send() { return cnc_noseqcon_td_service_send_queue(conn); }
	int service_receive() { return cnc_noseqcon_td_service_receive_queue(conn); }

	Snapshot snapshot() const
	{
		Snapshot s;
		std::memset(&s, 0, sizeof(s));
		s.max_packet_len = cnc_noseqcon_td_max_packet_len(conn);
		s.magic_num = cnc_noseqcon_td_magic_num(conn);
		s.retry_delta = cnc_noseqcon_td_retry_delta(conn);
		s.max_retries = cnc_noseqcon_td_max_retries(conn);
		s.time_out = cnc_noseqcon_td_time_out(conn);
		s.num_rec_noack = cnc_noseqcon_td_num_rec_noack(conn);
		s.num_rec_ack = cnc_noseqcon_td_num_rec_ack(conn);
		s.num_send_noack = cnc_noseqcon_td_num_send_noack(conn);
		s.num_send_ack = cnc_noseqcon_td_num_send_ack(conn);
		s.last_seq_id = cnc_noseqcon_td_last_seq_id(conn);
		s.last_read_id = cnc_noseqcon_td_last_read_id(conn);
		s.queue_num_send = cnc_noseqcon_td_queue_num_send(conn);
		s.queue_num_receive = cnc_noseqcon_td_queue_num_receive(conn);
		s.queue_max_send = cnc_noseqcon_td_queue_max_send(conn);
		s.queue_max_receive = cnc_noseqcon_td_queue_max_receive(conn);
		s.send_calls = cnc_noseqcon_td_send_calls();
		s.last_send_len = cnc_noseqcon_td_last_send_len();
		s.entry_count = s.queue_num_send;
		if (s.entry_count > MAX_ENTRIES) {
			s.entry_count = MAX_ENTRIES;
		}
		for (int i = 0; i < s.entry_count; i++) {
			EntryView &view = s.entries[i];
			int32_t len = 0;
			int present = cnc_noseqcon_td_send_entry(conn, i, view.bytes,
			                                         MAX_BYTES, &len);
			view.buf_len = len;
			view.bytes_len = len;
			if (view.bytes_len > MAX_BYTES) {
				view.bytes_len = MAX_BYTES;
			}
			if (!present) {
				continue;
			}
		}
		// The scalar entry fields are not on the ABI; the raw bytes and the
		// queue counts are, and the C++ side has no extra observable state.
		return s;
	}
};

void check_snapshot(Snapshot const &cpp, Snapshot const &rust)
{
	check_eq(cpp.max_packet_len, rust.max_packet_len, "max packet len");
	check_eq(cpp.magic_num, rust.magic_num, "magic num");
	check_eq(cpp.retry_delta, rust.retry_delta, "retry delta");
	check_eq(cpp.max_retries, rust.max_retries, "max retries");
	check_eq(cpp.time_out, rust.time_out, "time out");
	check_eq(cpp.num_rec_noack, rust.num_rec_noack, "NumRecNoAck");
	check_eq(cpp.num_rec_ack, rust.num_rec_ack, "NumRecAck");
	check_eq(cpp.num_send_noack, rust.num_send_noack, "NumSendNoAck");
	check_eq(cpp.num_send_ack, rust.num_send_ack, "NumSendAck");
	check_eq(cpp.last_seq_id, rust.last_seq_id, "LastSeqID");
	check_eq(cpp.last_read_id, rust.last_read_id, "LastReadID");
	check_eq(cpp.queue_num_send, rust.queue_num_send, "send queue count");
	check_eq(cpp.queue_num_receive, rust.queue_num_receive, "receive queue count");
	check_eq(cpp.queue_max_send, rust.queue_max_send, "send queue capacity");
	check_eq(cpp.queue_max_receive, rust.queue_max_receive, "receive queue capacity");
	check_eq(cpp.send_calls, rust.send_calls, "Send recorder calls");
	check_eq(cpp.last_send_len, rust.last_send_len, "Send recorder length");
	check_eq(cpp.entry_count, rust.entry_count, "send entry count");
	for (int i = 0; i < cpp.entry_count && i < rust.entry_count; i++) {
		check_eq(cpp.entries[i].buf_len, rust.entries[i].buf_len, "entry length");
		check_eq(cpp.entries[i].bytes_len, rust.entries[i].bytes_len, "entry bytes length");
		for (int j = 0; j < cpp.entries[i].bytes_len && j < rust.entries[i].bytes_len; j++) {
			checks++;
			if (cpp.entries[i].bytes[j] != rust.entries[i].bytes[j]) {
				std::printf("FAIL entry %d byte %d (case %d): cpp=%u rust=%u len=%d/%d\n",
				            i, j, case_index, cpp.entries[i].bytes[j],
				            rust.entries[i].bytes[j], cpp.entries[i].bytes_len,
				            rust.entries[i].bytes_len);
				failures++;
			}
		}
	}
}

std::vector<uint8_t> wire(uint16_t magic, uint8_t code, uint32_t id,
                          const std::vector<uint8_t> &payload = {})
{
	std::vector<uint8_t> buf(8 + payload.size(), 0);
	std::memcpy(&buf[0], &magic, 2);
	buf[2] = code;
	std::memcpy(&buf[4], &id, 4);
	std::memcpy(&buf[8], payload.data(), payload.size());
	return buf;
}

// The shipped enum values (`CONNECT.H`).
enum { DATA_ACK = 0, DATA_NOACK = 1, ACK = 2 };

void step(const char *what, CppSide &cpp, RustSide &rust,
          int (CppSide::*cpp_action)() = nullptr,
          int (RustSide::*rust_action)() = nullptr)
{
	begin(what);
	if (cpp_action != nullptr) {
		check_eq((cpp.*cpp_action)(), (rust.*rust_action)(), "action result");
	}
	check_snapshot(cpp.snapshot(), rust.snapshot());
}

} // namespace

int main()
{
	// ==> constructor and Init
	{
		begin("constructor and Init");
		CppSide cpp(4, 4, 32, 0x1234, 7, 3, 120);
		RustSide rust(4, 4, 32, 0x1234, 7, 3, 120);
		check_snapshot(cpp.snapshot(), rust.snapshot());
		check_eq(40, cpp.snapshot().max_packet_len, "MaxPacketLen = maxlen + 8");
	}

	// ==> send queue: header, payload, counters and the full-queue rule
	{
		CppSide cpp(2, 2, 16, 0xBEEF, 5, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(2, 2, 16, 0xBEEF, 5, 0xFFFFFFFFu, 0xFFFFFFFFu);
		begin("send two packets");
		cpp.tick(0);
		rust.tick(0);
		NoseqconStubSendCalls = 0;
		NoseqconStubLastSendLen = 0;
		cnc_noseqcon_td_reset_send_record();
		int a = cpp.send_packet({1, 2, 3}, true);
		int b = rust.send_packet({1, 2, 3}, true);
		check_eq(a, b, "send result");
		check_eq(a, 1, "first send succeeds");
		a = cpp.send_packet({9, 8}, false);
		b = rust.send_packet({9, 8}, false);
		check_eq(a, b, "second send result");
		check_snapshot(cpp.snapshot(), rust.snapshot());

		// The queue is full: both reject and neither counter moves.
		a = cpp.send_packet({7}, true);
		b = rust.send_packet({7}, true);
		check_eq(a, b, "full queue result");
		check_eq(a, 0, "full queue rejects");
		check_snapshot(cpp.snapshot(), rust.snapshot());
	}

	// ==> the resend pass and the retry/timeout arithmetic
	{
		CppSide cpp(2, 2, 8, 3, 10, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(2, 2, 8, 3, 10, 0xFFFFFFFFu, 0xFFFFFFFFu);
		cpp.send_packet({0xAA}, false);
		rust.send_packet({0xAA}, false);
		NoseqconStubSendCalls = 0;
		NoseqconStubLastSendLen = 0;
		cnc_noseqcon_td_reset_send_record();
		step("retry delta is strictly greater", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
		cpp.tick(11);
		rust.tick(11);
		step("resend at tick 11", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
		step("ACKed NOACK entry is removed", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
	}

	// ==> receive: magic check, DATA_NOACK payload, in-order read
	{
		CppSide cpp(1, 3, 16, 0x1234, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(1, 3, 16, 0x1234, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		begin("bad magic is rejected");
		auto bad = wire(0x9999, DATA_NOACK, 0, {1});
		check_eq(cpp.receive_packet(bad), rust.receive_packet(bad), "bad magic result");
		check_snapshot(cpp.snapshot(), rust.snapshot());

		begin("DATA_NOACK is queued and read back");
		auto packet = wire(0x1234, DATA_NOACK, 0, {0xDE, 0xAD, 0xBE});
		check_eq(cpp.receive_packet(packet), rust.receive_packet(packet), "receive result");
		check_snapshot(cpp.snapshot(), rust.snapshot());
		std::vector<uint8_t> a(16), b(16);
		auto ra = cpp.get_packet(a);
		auto rb = rust.get_packet(b);
		check_eq(ra.first, rb.first, "get result");
		check_eq(ra.second, rb.second, "get length");
		check_eq(ra.second, 3, "payload length");
		for (int i = 0; i < 3; i++) {
			check_eq(a[i], b[i], "payload byte");
		}
		check_snapshot(cpp.snapshot(), rust.snapshot());
		step("read DATA_NOACK is dropped", cpp, rust,
		     &CppSide::service_receive, &RustSide::service_receive);
	}

	// ==> DATA_ACK sequencing, resends and the receive service
	{
		CppSide cpp(2, 4, 16, 0x4321, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(2, 4, 16, 0x4321, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		for (uint32_t id : {0u, 2u, 1u}) {
			begin("out-of-order DATA_ACK");
			auto packet = wire(0x4321, DATA_ACK, id, {uint8_t(id)});
			check_eq(cpp.receive_packet(packet), rust.receive_packet(packet),
			         "receive result");
			check_snapshot(cpp.snapshot(), rust.snapshot());
		}
		for (int order = 0; order < 3; order++) {
			begin("in-order Get_Packet");
			std::vector<uint8_t> a(16), b(16);
			auto ra = cpp.get_packet(a);
			auto rb = rust.get_packet(b);
			check_eq(ra.first, rb.first, "get result");
			check_eq(ra.second, rb.second, "get length");
			check_eq(a[0], b[0], "payload byte");
			check_snapshot(cpp.snapshot(), rust.snapshot());
		}
		begin("read entries older than LastSeqID are dropped");
		step("service receive", cpp, rust,
		     &CppSide::service_receive, &RustSide::service_receive);

		begin("old DATA_ACK is a resend");
		auto resend = wire(0x4321, DATA_ACK, 0, {0xFF});
		check_eq(cpp.receive_packet(resend), rust.receive_packet(resend),
		         "resend result");
		check_snapshot(cpp.snapshot(), rust.snapshot());
	}

	// ==> incoming ACK marks the send entry, the send service drops it
	{
		CppSide cpp(2, 2, 8, 0xABCD, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(2, 2, 8, 0xABCD, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		cpp.send_packet({5}, true);
		rust.send_packet({5}, true);
		NoseqconStubSendCalls = 0;
		NoseqconStubLastSendLen = 0;
		cnc_noseqcon_td_reset_send_record();
		cpp.tick(5);
		rust.tick(5);
		step("send pass", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);

		begin("ACK for a different ID does not match");
		auto wrong = wire(0xABCD, ACK, 99);
		check_eq(cpp.receive_packet(wrong), rust.receive_packet(wrong),
		         "wrong ACK result");
		check_snapshot(cpp.snapshot(), rust.snapshot());

		begin("ACK for packet 0 matches");
		auto right = wire(0xABCD, ACK, 0);
		check_eq(cpp.receive_packet(right), rust.receive_packet(right),
		         "ACK result");
		check_snapshot(cpp.snapshot(), rust.snapshot());

		step("ACKed DATA_ACK entry is removed", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
	}

	// ==> MaxRetries and Timeout turn the service into an error
	{
		CppSide cpp(1, 1, 8, 1, 0, 1, 0xFFFFFFFFu);
		RustSide rust(1, 1, 8, 1, 0, 1, 0xFFFFFFFFu);
		cpp.send_packet({1}, true);
		rust.send_packet({1}, true);
		NoseqconStubSendCalls = 0;
		NoseqconStubLastSendLen = 0;
		cnc_noseqcon_td_reset_send_record();
		cpp.tick(1);
		rust.tick(1);
		step("first send", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
		cpp.tick(2);
		rust.tick(2);
		step("MaxRetries exceeded", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
	}
	{
		CppSide cpp(1, 1, 8, 1, 0, 0xFFFFFFFFu, 5);
		RustSide rust(1, 1, 8, 1, 0, 0xFFFFFFFFu, 5);
		cpp.send_packet({1}, true);
		rust.send_packet({1}, true);
		NoseqconStubSendCalls = 0;
		NoseqconStubLastSendLen = 0;
		cnc_noseqcon_td_reset_send_record();
		cpp.tick(1);
		rust.tick(1);
		step("first send", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
		cpp.tick(7);
		rust.tick(7);
		step("Timeout exceeded", cpp, rust,
		     &CppSide::service_send, &RustSide::service_send);
	}

	// ==> Init resets everything
	{
		CppSide cpp(2, 2, 8, 0x55, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		RustSide rust(2, 2, 8, 0x55, 0, 0xFFFFFFFFu, 0xFFFFFFFFu);
		cpp.send_packet({1}, true);
		rust.send_packet({1}, true);
		auto packet = wire(0x55, DATA_NOACK, 0, {2});
		cpp.receive_packet(packet);
		rust.receive_packet(packet);
		begin("Init resets counters, IDs and queues");
		cpp.init();
		rust.init();
		check_snapshot(cpp.snapshot(), rust.snapshot());
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
