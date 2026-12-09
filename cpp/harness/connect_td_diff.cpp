// Differential harness: the Tiberian Dawn `ConnectionClass` from
// `TIBERIANDAWN/CONNECT.CPP` vs the `cnc_connect_td` Rust translation.
//
// The unit is the shipped connection base: the constructor sizing the packet
// staging buffer, the destructor, the `Service` polling branch, the clock read
// and the command-name table. The C++ side is the shipped `connect.cpp` over
// `connectstub.h`; its two pure virtual queue services are implemented here by
// `TestConnection`, which records whether each was called. The Rust side is
// `rust/cnc_connect_td`, whose lowered queue slots carry the same result and call
// counts. Both are driven with the same inputs and every value is compared
// against the other side.
//
// **The width trap.** `CommHeaderType` is 8 bytes on Win32 (`unsigned short` +
// `unsigned char` + 1 byte padding + `unsigned long`), so `MaxPacketLen` is
// `maxlen + 8`. The header pins every shipped `unsigned long` to `uint32_t`;
// a translation that left the host's 64-bit `unsigned long` in place would
// answer `maxlen + 16` and this harness would catch it.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <initializer_list>

#define private public
#define protected public
#include "connect.h"
#undef protected
#undef private

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_connect_new(int32_t maxlen, uint16_t magicnum, uint32_t retry_delta,
                      uint32_t max_retries, uint32_t timeout);
void cnc_connect_free(void *conn);
int32_t cnc_connect_max_packet_len(void *conn);
uint16_t cnc_connect_magic_num(void *conn);
uint32_t cnc_connect_retry_delta(void *conn);
uint32_t cnc_connect_max_retries(void *conn);
uint32_t cnc_connect_time_out(void *conn);
void cnc_connect_set_retry_delta(void *conn, uint32_t delta);
void cnc_connect_set_max_retries(void *conn, uint32_t retries);
void cnc_connect_set_time_out(void *conn, uint32_t timeout);
uintptr_t cnc_connect_packet_buf_len(void *conn);
int32_t cnc_connect_service(void *conn, int32_t send, int32_t recv);
uint32_t cnc_connect_send_queue_calls(void *conn);
uint32_t cnc_connect_receive_queue_calls(void *conn);
void cnc_connect_set_tick_count(uint32_t value);
uint32_t cnc_connect_time(void);
const char *cnc_connect_command_name(int32_t command);
}

// The harness's clock knob, defined in `connectstub.cpp`.
extern uint32_t ConnectStubTickTime;

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void begin(char const *what)
{
	case_index++;
	std::printf("case %d: %s\n", case_index, what);
}

template <typename A, typename B>
void check_eq(A const &a, B const &b, char const *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s (case %d): cpp=%lld rust=%lld\n", what, case_index,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

// --- the C++ side ---------------------------------------------------------

class TestConnection : public ConnectionClass {
	public:
		TestConnection(int maxlen, uint16_t magicnum, uint32_t retry_delta,
		               uint32_t max_retries, uint32_t timeout)
			: ConnectionClass(maxlen, magicnum, retry_delta, max_retries, timeout),
			  send_result(0), recv_result(0), send_calls(0), recv_calls(0)
		{
		}

		int Send_Packet(void *, int, int) override { return 0; }
		int Receive_Packet(void *, int) override { return 0; }
		int Get_Packet(void *, int *) override { return 0; }
		int Service_Send_Queue(void) override { send_calls++; return send_result; }
		int Service_Receive_Queue(void) override { recv_calls++; return recv_result; }
		int Send(char *, int) override { return 0; }

		int send_result;
		int recv_result;
		uint32_t send_calls;
		uint32_t recv_calls;
};

// --- the snapshot both sides fill ----------------------------------------

enum { NAME_PROBES = 5 };
static int const NAME_COMMANDS[NAME_PROBES] = {-1, 0, 1, 2, 3};

struct Snapshot {
	int32_t ctor_max_packet_len;
	uint16_t ctor_magic_num;
	uint32_t ctor_retry_delta;
	uint32_t ctor_max_retries;
	uint32_t ctor_time_out;
	int32_t ctor_buf_len;

	uint32_t set_retry_delta;
	uint32_t set_max_retries;
	uint32_t set_time_out;

	int32_t service_result;
	uint32_t send_calls;
	uint32_t recv_calls;
	uint32_t time_value;

	int32_t name_valid[NAME_PROBES];
	char name_text[NAME_PROBES][8];
};

void check_snapshot(Snapshot const &cpp, Snapshot const &rust)
{
	check_eq(cpp.ctor_max_packet_len, rust.ctor_max_packet_len, "max packet len");
	check_eq(cpp.ctor_magic_num, rust.ctor_magic_num, "magic num");
	check_eq(cpp.ctor_retry_delta, rust.ctor_retry_delta, "retry delta");
	check_eq(cpp.ctor_max_retries, rust.ctor_max_retries, "max retries");
	check_eq(cpp.ctor_time_out, rust.ctor_time_out, "time out");
	check_eq(cpp.ctor_buf_len, rust.ctor_buf_len, "staging buffer length");
	check_eq(cpp.set_retry_delta, rust.set_retry_delta, "set retry delta");
	check_eq(cpp.set_max_retries, rust.set_max_retries, "set max retries");
	check_eq(cpp.set_time_out, rust.set_time_out, "set time out");
	check_eq(cpp.service_result, rust.service_result, "service result");
	check_eq(cpp.send_calls, rust.send_calls, "send queue calls");
	check_eq(cpp.recv_calls, rust.recv_calls, "receive queue calls");
	check_eq(cpp.time_value, rust.time_value, "time value");
	for (int i = 0; i < NAME_PROBES; i++) {
		check_eq(cpp.name_valid[i], rust.name_valid[i], "command-name validity");
		check_eq(std::strcmp(cpp.name_text[i], rust.name_text[i]), 0,
		         "command-name text");
	}
}

struct Params {
	int32_t maxlen;
	uint16_t magicnum;
	uint32_t retry_delta;
	uint32_t max_retries;
	uint32_t timeout;
	uint32_t set_retry_delta;
	uint32_t set_max_retries;
	uint32_t set_time_out;
	int32_t send_result;
	int32_t recv_result;
	uint32_t tick;
};

Snapshot cpp_snapshot(Params const &p)
{
	Snapshot s;
	TestConnection conn(p.maxlen, p.magicnum, p.retry_delta, p.max_retries,
	                    p.timeout);

	s.ctor_max_packet_len = conn.MaxPacketLen;
	s.ctor_magic_num = conn.Magic_Num();
	s.ctor_retry_delta = conn.Retry_Delta();
	s.ctor_max_retries = conn.Max_Retries();
	s.ctor_time_out = conn.Time_Out();
	s.ctor_buf_len = conn.PacketBuf == nullptr ? 0 : conn.MaxPacketLen;

	conn.Set_Retry_Delta(p.set_retry_delta);
	conn.Set_Max_Retries(p.set_max_retries);
	conn.Set_TimeOut(p.set_time_out);
	s.set_retry_delta = conn.Retry_Delta();
	s.set_max_retries = conn.Max_Retries();
	s.set_time_out = conn.Time_Out();

	conn.send_result = p.send_result;
	conn.recv_result = p.recv_result;
	conn.send_calls = 0;
	conn.recv_calls = 0;
	s.service_result = conn.Service();
	s.send_calls = conn.send_calls;
	s.recv_calls = conn.recv_calls;

	ConnectStubTickTime = p.tick;
	s.time_value = ConnectionClass::Time();

	for (int i = 0; i < NAME_PROBES; i++) {
		char *name = ConnectionClass::Command_Name(NAME_COMMANDS[i]);
		s.name_valid[i] = name != nullptr;
		std::memset(s.name_text[i], 0, sizeof(s.name_text[i]));
		if (name != nullptr) {
			std::strncpy(s.name_text[i], name, sizeof(s.name_text[i]) - 1);
		}
	}
	return s;
}

Snapshot rust_snapshot(Params const &p)
{
	Snapshot s;
	void *conn = cnc_connect_new(p.maxlen, p.magicnum, p.retry_delta,
	                             p.max_retries, p.timeout);

	s.ctor_max_packet_len = cnc_connect_max_packet_len(conn);
	s.ctor_magic_num = cnc_connect_magic_num(conn);
	s.ctor_retry_delta = cnc_connect_retry_delta(conn);
	s.ctor_max_retries = cnc_connect_max_retries(conn);
	s.ctor_time_out = cnc_connect_time_out(conn);
	s.ctor_buf_len = static_cast<int32_t>(cnc_connect_packet_buf_len(conn));

	cnc_connect_set_retry_delta(conn, p.set_retry_delta);
	cnc_connect_set_max_retries(conn, p.set_max_retries);
	cnc_connect_set_time_out(conn, p.set_time_out);
	s.set_retry_delta = cnc_connect_retry_delta(conn);
	s.set_max_retries = cnc_connect_max_retries(conn);
	s.set_time_out = cnc_connect_time_out(conn);

	s.service_result = cnc_connect_service(conn, p.send_result, p.recv_result);
	s.send_calls = cnc_connect_send_queue_calls(conn);
	s.recv_calls = cnc_connect_receive_queue_calls(conn);

	cnc_connect_set_tick_count(p.tick);
	s.time_value = cnc_connect_time();

	for (int i = 0; i < NAME_PROBES; i++) {
		char const *name = cnc_connect_command_name(NAME_COMMANDS[i]);
		s.name_valid[i] = name != nullptr;
		std::memset(s.name_text[i], 0, sizeof(s.name_text[i]));
		if (name != nullptr) {
			std::strncpy(s.name_text[i], name, sizeof(s.name_text[i]) - 1);
		}
	}

	cnc_connect_free(conn);
	return s;
}

} // namespace

int main()
{
	Params cases[] = {
		// maxlen, magic, retry, max_retries, timeout, set_retry, set_max,
		// set_timeout, send, recv, tick
		{100, 0x1234, 7, 3, 120, 7, 3, 120, 1, 1, 60},
		{0, 0x0000, 0, 0, 0, 0, 0, 0, 0, 1, 0},
		{1, 0xFFFF, 0xFFFFFFFEu, 0x80000000u, 0xDEADBEEFu,
		 0xFFFFFFFEu, 0x80000000u, 0xDEADBEEFu, 1, 0, 0xFFFFFFFFu},
		{255, 0xABCD, 100, 200, 300, 11, 22, 33, 0, 0, 12345},
	};

	for (Params const &p : cases) {
		begin("constructor, setters, service, clock and command table");
		Snapshot cpp = cpp_snapshot(p);
		Snapshot rust = rust_snapshot(p);
		check_snapshot(cpp, rust);
	}

	// The shipped `Service` is `Service_Send_Queue() && Service_Receive_Queue()`.
	// The second call must be short-circuited when the first returns zero.
	for (int send = 0; send <= 1; send++) {
		for (int recv = 0; recv <= 1; recv++) {
			begin("service truth table");
			Params p = {4, 0, 0, 0, 0, 0, 0, 0, send, recv, 0};
			Snapshot cpp = cpp_snapshot(p);
			Snapshot rust = rust_snapshot(p);
			check_snapshot(cpp, rust);
			check_eq(cpp.service_result, send && recv ? 1 : 0,
			         "shipped `&&` result");
			check_eq(cpp.recv_calls, send ? 1u : 0u,
			         "shipped short-circuit");
		}
	}

	for (uint32_t tick : {0u, 1u, 0xFFFFFFFFu}) {
		begin("clock read");
		Params p = {4, 0, 0, 0, 0, 0, 0, 0, 1, 1, tick};
		Snapshot cpp = cpp_snapshot(p);
		Snapshot rust = rust_snapshot(p);
		check_eq(cpp.time_value, tick, "the clock value is the input");
		check_snapshot(cpp, rust);
	}

	// The shipped constructor sizes the buffer with `sizeof(CommHeaderType)`
	// = 8 on Win32; a 64-bit `unsigned long` would make this 16.
	for (int32_t maxlen : {0, 1, 7, 100, 1000}) {
		begin("Win32 header size in MaxPacketLen");
		Params p = {maxlen, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0};
		Snapshot cpp = cpp_snapshot(p);
		Snapshot rust = rust_snapshot(p);
		check_eq(cpp.ctor_max_packet_len, maxlen + 8, "maxlen + 8");
		check_eq(cpp.ctor_buf_len, maxlen + 8, "buffer length");
		check_snapshot(cpp, rust);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
