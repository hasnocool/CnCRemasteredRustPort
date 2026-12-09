// Differential harness: the Red Alert `NullModemConnClass` from
// `REDALERT/NULLCONN.CPP` vs the `cnc_nullconn` Rust translation.
//
// The shipped `nullconn.cpp` is compiled into this TU against
// `nullconnstub.h`, which supplies only the reached slice of the Red Alert
// `ConnectionClass`. Both sides are driven with the same inputs and every
// value is compared against the other.
//
// **The width trap.** `CommHeaderType` is 8 bytes on Win32 (`unsigned short` +
// `unsigned char` + 1 byte padding + `unsigned long`), so `MaxPacketLen` is
// `maxlen + 8` and `Actual_Max_Packet` adds the 6-byte `SerialHeaderType`, a
// 4-byte serial CRC and one `char`, for `maxlen + 19`. A translation that left
// the host's 64-bit `unsigned long` in place would answer `maxlen + 23` and
// this harness would catch it.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#define protected public
#define private public
#include "nullconn.h"
#undef protected
#undef private

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_nullconn_new(int32_t numsend, int32_t numreceive, int32_t maxlen,
                       uint16_t magicnum);
void cnc_nullconn_free(void *conn);
int32_t cnc_nullconn_max_packet_len(void *conn);
uint16_t cnc_nullconn_magic_num(void *conn);
uint32_t cnc_nullconn_retry_delta(void *conn);
uint32_t cnc_nullconn_max_retries(void *conn);
uint32_t cnc_nullconn_time_out(void *conn);
uint32_t cnc_nullconn_actual_max_packet(void *conn);
bool cnc_nullconn_packet_buf_is_allocated(void *conn);
bool cnc_nullconn_send_buf_is_allocated(void *conn);
void cnc_nullconn_init(void *conn, void *port_handle);
uintptr_t cnc_nullconn_port(void *conn);
int32_t cnc_nullconn_send(void *conn, char *buf, int32_t buflen,
                          void *extrabuf, int32_t extralen);
int32_t cnc_nullconn_compute_crc(uint8_t *buf, int32_t buflen);
int32_t cnc_nullconn_packet_overhead_size(void);
}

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

struct Snapshot {
	int32_t max_packet_len;
	uint16_t magic_num;
	uint32_t retry_delta;
	uint32_t max_retries;
	uint32_t time_out;
	uint32_t actual_max_packet;
	bool packet_buf;
	bool send_buf;
};

Snapshot c_side(int numsend, int numreceive, int maxlen, uint16_t magicnum)
{
	NullModemConnClass conn(numsend, numreceive, maxlen, magicnum);
	Snapshot s;
	s.max_packet_len = conn.MaxPacketLen;
	s.magic_num = conn.MagicNum;
	s.retry_delta = conn.RetryDelta;
	s.max_retries = conn.MaxRetries;
	s.time_out = conn.Timeout;
	s.actual_max_packet = conn.Actual_Max_Packet();
	s.packet_buf = conn.PacketBuf != nullptr;
	s.send_buf = conn.SendBuf != nullptr;
	return s;
}

Snapshot r_side(void *conn)
{
	Snapshot s;
	s.max_packet_len = cnc_nullconn_max_packet_len(conn);
	s.magic_num = cnc_nullconn_magic_num(conn);
	s.retry_delta = cnc_nullconn_retry_delta(conn);
	s.max_retries = cnc_nullconn_max_retries(conn);
	s.time_out = cnc_nullconn_time_out(conn);
	s.actual_max_packet = cnc_nullconn_actual_max_packet(conn);
	s.packet_buf = cnc_nullconn_packet_buf_is_allocated(conn);
	s.send_buf = cnc_nullconn_send_buf_is_allocated(conn);
	return s;
}

void check_snapshot(Snapshot const &c, Snapshot const &r)
{
	check_eq(c.max_packet_len, r.max_packet_len, "max_packet_len");
	check_eq(c.magic_num, r.magic_num, "magic_num");
	check_eq(c.retry_delta, r.retry_delta, "retry_delta");
	check_eq(c.max_retries, r.max_retries, "max_retries");
	check_eq(c.time_out, r.time_out, "time_out");
	check_eq(c.actual_max_packet, r.actual_max_packet, "actual_max_packet");
	check_eq(c.packet_buf, r.packet_buf, "packet_buf allocated");
	check_eq(c.send_buf, r.send_buf, "send_buf allocated");
}

struct Config {
	int numsend;
	int numreceive;
	int maxlen;
	uint16_t magicnum;
};

} // namespace

int main()
{
	Config const configs[] = {
		{8, 8, 0, 0x0000},
		{8, 8, 1, 0x0001},
		{16, 4, 32, 0xDABD},
		{1, 1, 100, 0xFFFF},
		{64, 64, 1200, 0xDEAF},
	};

	// The constructor chain and the two staging buffers.
	for (Config const &cfg : configs) {
		char label[96];
		std::snprintf(label, sizeof label,
		              "constructor numsend=%d numreceive=%d maxlen=%d magic=0x%04X",
		              cfg.numsend, cfg.numreceive, cfg.maxlen,
		              static_cast<unsigned>(cfg.magicnum));
		begin(label);
		Snapshot c = c_side(cfg.numsend, cfg.numreceive, cfg.maxlen,
		                    cfg.magicnum);
		void *rust = cnc_nullconn_new(cfg.numsend, cfg.numreceive, cfg.maxlen,
		                              cfg.magicnum);
		Snapshot r = r_side(rust);
		check_snapshot(c, r);
		check_eq(c.max_packet_len, cfg.maxlen + 8,
		         "cpp max_packet_len is maxlen + sizeof(CommHeaderType)");
		check_eq(c.retry_delta, 60u, "shipped retry delta");
		check_eq(c.max_retries, 0xFFFFFFFFu, "shipped -1 max retries");
		check_eq(c.time_out, 1200u, "shipped timeout");
		cnc_nullconn_free(rust);
	}

	// `Actual_Max_Packet` across the same widths, independently.
	{
		begin("Actual_Max_Packet is maxlen + 19");
		for (Config const &cfg : configs) {
			NullModemConnClass c(cfg.numsend, cfg.numreceive, cfg.maxlen,
			                     cfg.magicnum);
			void *rust = cnc_nullconn_new(cfg.numsend, cfg.numreceive,
			                              cfg.maxlen, cfg.magicnum);
			check_eq(c.Actual_Max_Packet(),
			         cnc_nullconn_actual_max_packet(rust),
			         "actual_max_packet");
			check_eq(c.Actual_Max_Packet(),
			         static_cast<uint32_t>(cfg.maxlen + 19),
			         "cpp actual_max_packet is maxlen + 19");
			cnc_nullconn_free(rust);
		}
	}

	// `Packet_Overhead_Size`: 6 + 4 + 8.
	{
		begin("Packet_Overhead_Size");
		check_eq(NullModemConnClass::Packet_Overhead_Size(),
		         cnc_nullconn_packet_overhead_size(), "overhead");
		check_eq(NullModemConnClass::Packet_Overhead_Size(), 18,
		         "cpp overhead is 18");
	}

	// `Compute_CRC` over the shipped rotate-in-the-high-bit accumulation.
	{
		begin("Compute_CRC");
		std::vector<std::vector<uint8_t> > const samples = {
			{},
			{0x00},
			{0xFF},
			{'1', '2', '3', '4', '5', '6', '7', '8', '9'},
			{'A', 'B', 'C', 'D'},
			{0x00, 0x01, 0x02, 0x03},
			{'n', 'u', 'l', 'l', 'm', 'o', 'd', 'e', 'm'},
			{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15},
			{0xFF, 0xFF, 0xFF, 0xFF},
			{0x80, 0x00, 0x00, 0x00, 0x01},
			{0x7F, 0x80, 0x00, 0xFF, 0x55, 0xAA, 0x01, 0xFE},
		};
		for (std::vector<uint8_t> const &sample : samples) {
			std::vector<uint8_t> copy = sample;
			int32_t cpp = NullModemConnClass::Compute_CRC(
				reinterpret_cast<char *>(copy.data()),
				static_cast<int>(copy.size()));
			int32_t rust = cnc_nullconn_compute_crc(
				copy.data(), static_cast<int32_t>(copy.size()));
			check_eq(cpp, rust, "compute_crc");
		}
		// The shipped literal `"123456789"` answer, measured.
		char digits[] = "123456789";
		check_eq(NullModemConnClass::Compute_CRC(digits, 9), 25541,
		         "cpp crc of 123456789");
	}

	// `Send` always answers 0, including the dead serial-write inputs.
	{
		begin("Send always answers 0");
		NullModemConnClass c(8, 8, 32, 0xDABD);
		void *rust = cnc_nullconn_new(8, 8, 32, 0xDABD);
		char buf[4096] = {0};
		char extra[16] = {0};
		int const lengths[] = {0, 1, 4, 32, 4096};
		for (int buflen : lengths) {
			int32_t cpp = c.Send(buf, buflen, extra, buflen);
			int32_t r = cnc_nullconn_send(rust, buf, buflen, extra, buflen);
			check_eq(cpp, r, "send");
			check_eq(cpp, 0, "cpp send answer");
		}
		check_eq(c.Send(nullptr, 0, nullptr, 0),
		         cnc_nullconn_send(rust, nullptr, 0, nullptr, 0),
		         "send null buffers");
		cnc_nullconn_free(rust);
	}

	// `Init` stores the port handle after the base `Init`.
	{
		begin("Init stores the port handle");
		NullModemConnClass c(8, 8, 32, 0xDABD);
		void *rust = cnc_nullconn_new(8, 8, 32, 0xDABD);
		check_eq(c.PortHandle == nullptr, true, "cpp NullModem PortHandle starts NULL");
		check_eq(cnc_nullconn_port(rust), 0u, "rust port starts null");
		void *handle = reinterpret_cast<void *>(static_cast<uintptr_t>(0x1234));
		c.Init(reinterpret_cast<HANDLE>(handle));
		cnc_nullconn_init(rust, handle);
		check_eq(reinterpret_cast<uintptr_t>(c.PortHandle),
		         cnc_nullconn_port(rust), "port handle");
		check_eq(reinterpret_cast<uintptr_t>(c.PortHandle),
		         static_cast<uintptr_t>(0x1234), "cpp port handle stored");
		check_eq(c.Actual_Max_Packet(),
		         cnc_nullconn_actual_max_packet(rust),
		         "actual max packet after Init");
		cnc_nullconn_free(rust);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
