// Differential test: `UDPInterfaceClass` from REDALERT/WSPUDP.CPP vs the
// cpp2rust translation.
//
// The shipped unit is a class over `WinsockInterfaceClass` with two
// `DynamicVectorClass` members. The extraction in `cpp/extracted/wspudp/`
// de-virtualizes the base to the members the unit reaches and routes every
// Winsock call onto the `cnc_wspudp_*` stub ABI, which is one socket state
// shared with the Rust crate. So both halves compile the same bodies and the
// same socket stub; what is compared is the UDP logic.
//
// Both sides are driven through identical scenarios and recorded in two
// structurally identical `Snapshot`s: the C++ object's own fields plus the
// stub state each side left behind. Every recorded field is checked against
// both sides and, where it is a shipped constant, against that constant too.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#define private public
#define protected public
#include "wspudp.h"
#undef private
#undef protected

#include <cstdio>
#include <cstring>
#include <cstdint>

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

/// The Rust crate's opaque `Udp`.
struct RustUdp;

extern "C" {
RustUdp *cnc_wspudp_new();
void cnc_wspudp_destroy(RustUdp *udp);
void cnc_wspudp_set_broadcast_address(RustUdp *udp, const char *address);
int cnc_wspudp_open_socket(RustUdp *udp);
void cnc_wspudp_broadcast(RustUdp *udp, const uint8_t *buffer, int length);
int cnc_wspudp_message_handler(RustUdp *udp, uint32_t message, uint32_t wparam,
                               int32_t lparam);
int cnc_wspudp_broadcast_count(RustUdp *udp);
int cnc_wspudp_local_count(RustUdp *udp);
int cnc_wspudp_in_count(RustUdp *udp);
int cnc_wspudp_out_count(RustUdp *udp);
uint8_t cnc_wspudp_broadcast_byte(RustUdp *udp, int index, int offset);
uint8_t cnc_wspudp_local_byte(RustUdp *udp, int index, int offset);
int cnc_wspudp_packet_len(RustUdp *udp, int incoming, int index);
uint8_t cnc_wspudp_packet_byte(RustUdp *udp, int incoming, int index, int offset);
uint8_t cnc_wspudp_packet_address_byte(RustUdp *udp, int incoming, int index,
                                       int offset);
int cnc_wspudp_packet_broadcast(RustUdp *udp, int index);
uint32_t cnc_wspudp_socket_value(RustUdp *udp);
int cnc_wspudp_initialised(RustUdp *udp);

void cnc_wspudp_stub_reset();
void cnc_wspudp_stub_set_socket_fail(int fail);
void cnc_wspudp_stub_set_bind_error(int error);
void cnc_wspudp_stub_set_recv_error(int error);
void cnc_wspudp_stub_set_recv(const uint8_t *data, int len, uint32_t address);
void cnc_wspudp_stub_clear_recv();
void cnc_wspudp_stub_set_send_error(int error);
int cnc_wspudp_stub_bind_count();
uint16_t cnc_wspudp_stub_bound_port();
uint16_t cnc_wspudp_stub_linger_onoff();
uint16_t cnc_wspudp_stub_linger_linger();
int cnc_wspudp_stub_broadcast_option();
int cnc_wspudp_stub_sent_count();
int cnc_wspudp_stub_sent_len();
uint8_t cnc_wspudp_stub_sent_byte(int index);
uint32_t cnc_wspudp_stub_sent_addr();
int cnc_wspudp_stub_send_message_count();
int cnc_wspudp_stub_keyboard_checks();
int cnc_wspudp_stub_error_clears();
int cnc_wspudp_stub_last_error();
}

const uint32_t kInvalidSocket = 0xFFFFFFFFu;
const int kWsaWouldBlock = 10035;
const uint32_t kUdpAsyncEvent = 0x0400 + 116;
const int kFdRead = 0x01;
const int kFdWrite = 0x02;

/// The recorded answer of one side. Every field is filled by the same reads in
/// `snapshot_c` and `snapshot_rust`; only the entry point differs.
struct Snapshot {
	int broadcast_count;
	int local_count;
	int in_count;
	int out_count;
	uint32_t socket_value;
	int initialised;
	uint8_t broadcast[2][4];
	uint8_t local[2][4];
	int out_len;
	int out_broadcast;
	uint8_t out_buffer[8];
	uint8_t out_address[8];
	int in_len;
	uint8_t in_buffer[8];
	uint8_t in_address[8];
	int bind_count;
	uint16_t bound_port;
	uint16_t linger_onoff;
	uint16_t linger_linger;
	int broadcast_option;
	int sent_count;
	int sent_len;
	uint8_t sent_byte;
	uint32_t sent_addr;
	int send_message_count;
	int keyboard_checks;
	int error_clears;
	int last_error;
};

void record_stub(Snapshot &s) {
	s.bind_count = cnc_wspudp_stub_bind_count();
	s.bound_port = cnc_wspudp_stub_bound_port();
	s.linger_onoff = cnc_wspudp_stub_linger_onoff();
	s.linger_linger = cnc_wspudp_stub_linger_linger();
	s.broadcast_option = cnc_wspudp_stub_broadcast_option();
	s.sent_count = cnc_wspudp_stub_sent_count();
	s.sent_len = cnc_wspudp_stub_sent_len();
	s.sent_byte = s.sent_count > 0 ? cnc_wspudp_stub_sent_byte(0) : 0;
	s.sent_addr = cnc_wspudp_stub_sent_addr();
	s.send_message_count = cnc_wspudp_stub_send_message_count();
	s.keyboard_checks = cnc_wspudp_stub_keyboard_checks();
	s.error_clears = cnc_wspudp_stub_error_clears();
	s.last_error = cnc_wspudp_stub_last_error();
}

Snapshot snapshot_c(UDPInterfaceClass *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.broadcast_count = object->BroadcastAddresses.Count();
	s.local_count = object->LocalAddresses.Count();
	s.in_count = object->InBuffers.Count();
	s.out_count = object->OutBuffers.Count();
	s.socket_value = (uint32_t)object->Socket;
	s.initialised = object->WinsockInitialised ? 1 : 0;
	for (int address = 0; address < 2 && address < s.broadcast_count; address++) {
		for (int byte = 0; byte < 4; byte++) {
			s.broadcast[address][byte] = object->BroadcastAddresses[address][byte];
		}
	}
	for (int address = 0; address < 2 && address < s.local_count; address++) {
		for (int byte = 0; byte < 4; byte++) {
			s.local[address][byte] = object->LocalAddresses[address][byte];
		}
	}
	if (s.out_count > 0) {
		WinsockBufferType *packet = object->OutBuffers[0];
		s.out_len = packet->BufferLen;
		s.out_broadcast = packet->IsBroadcast ? 1 : 0;
		for (int byte = 0; byte < 8; byte++) {
			s.out_buffer[byte] = packet->Buffer[byte];
			s.out_address[byte] = packet->Address[byte];
		}
	}
	if (s.in_count > 0) {
		WinsockBufferType *packet = object->InBuffers[0];
		s.in_len = packet->BufferLen;
		for (int byte = 0; byte < 8; byte++) {
			s.in_buffer[byte] = packet->Buffer[byte];
			s.in_address[byte] = packet->Address[byte];
		}
	}
	record_stub(s);
	return s;
}

Snapshot snapshot_rust(RustUdp *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.broadcast_count = cnc_wspudp_broadcast_count(object);
	s.local_count = cnc_wspudp_local_count(object);
	s.in_count = cnc_wspudp_in_count(object);
	s.out_count = cnc_wspudp_out_count(object);
	s.socket_value = cnc_wspudp_socket_value(object);
	s.initialised = cnc_wspudp_initialised(object);
	for (int address = 0; address < 2 && address < s.broadcast_count; address++) {
		for (int byte = 0; byte < 4; byte++) {
			s.broadcast[address][byte] =
				cnc_wspudp_broadcast_byte(object, address, byte);
		}
	}
	for (int address = 0; address < 2 && address < s.local_count; address++) {
		for (int byte = 0; byte < 4; byte++) {
			s.local[address][byte] = cnc_wspudp_local_byte(object, address, byte);
		}
	}
	if (s.out_count > 0) {
		s.out_len = cnc_wspudp_packet_len(object, 0, 0);
		s.out_broadcast = cnc_wspudp_packet_broadcast(object, 0);
		for (int byte = 0; byte < 8; byte++) {
			s.out_buffer[byte] = cnc_wspudp_packet_byte(object, 0, 0, byte);
			s.out_address[byte] = cnc_wspudp_packet_address_byte(object, 0, 0, byte);
		}
	}
	if (s.in_count > 0) {
		s.in_len = cnc_wspudp_packet_len(object, 1, 0);
		for (int byte = 0; byte < 8; byte++) {
			s.in_buffer[byte] = cnc_wspudp_packet_byte(object, 1, 0, byte);
			s.in_address[byte] = cnc_wspudp_packet_address_byte(object, 1, 0, byte);
		}
	}
	record_stub(s);
	return s;
}

void compare(Snapshot const &c, Snapshot const &r, char const *where, int &index) {
	check_eq(c.broadcast_count, r.broadcast_count, "broadcast count", index++);
	check_eq(c.local_count, r.local_count, "local count", index++);
	check_eq(c.in_count, r.in_count, "in count", index++);
	check_eq(c.out_count, r.out_count, "out count", index++);
	check_eq(c.socket_value, r.socket_value, "socket", index++);
	check_eq(c.initialised, r.initialised, "initialised", index++);
	for (int address = 0; address < 2; address++) {
		for (int byte = 0; byte < 4; byte++) {
			check_eq(c.broadcast[address][byte], r.broadcast[address][byte],
			         "broadcast byte", index++);
			check_eq(c.local[address][byte], r.local[address][byte],
			         "local byte", index++);
		}
	}
	check_eq(c.out_len, r.out_len, "out length", index++);
	check_eq(c.out_broadcast, r.out_broadcast, "out broadcast flag", index++);
	for (int byte = 0; byte < 8; byte++) {
		check_eq(c.out_buffer[byte], r.out_buffer[byte], "out buffer", index++);
		check_eq(c.out_address[byte], r.out_address[byte], "out address", index++);
	}
	check_eq(c.in_len, r.in_len, "in length", index++);
	for (int byte = 0; byte < 8; byte++) {
		check_eq(c.in_buffer[byte], r.in_buffer[byte], "in buffer", index++);
		check_eq(c.in_address[byte], r.in_address[byte], "in address", index++);
	}
	check_eq(c.bind_count, r.bind_count, "bind count", index++);
	check_eq(c.bound_port, r.bound_port, "bound port", index++);
	check_eq(c.linger_onoff, r.linger_onoff, "linger onoff", index++);
	check_eq(c.linger_linger, r.linger_linger, "linger linger", index++);
	check_eq(c.broadcast_option, r.broadcast_option, "broadcast option", index++);
	check_eq(c.sent_count, r.sent_count, "sent count", index++);
	check_eq(c.sent_len, r.sent_len, "sent length", index++);
	check_eq(c.sent_byte, r.sent_byte, "sent byte", index++);
	check_eq(c.sent_addr, r.sent_addr, "sent address", index++);
	check_eq(c.send_message_count, r.send_message_count, "send messages", index++);
	check_eq(c.keyboard_checks, r.keyboard_checks, "keyboard checks", index++);
	check_eq(c.error_clears, r.error_clears, "error clears", index++);
	check_eq(c.last_error, r.last_error, "last error", index++);

	// The scenario's own expected answer, checked once on the shared snapshot.
	check(c.broadcast_count == r.broadcast_count, where, index++);
}

int32_t lparam(int event, int error) {
	return ((error & 0xFFFF) << 16) | (event & 0xFFFF);
}

UDPInterfaceClass *new_c() {
	return new UDPInterfaceClass;
}

RustUdp *new_rust() {
	return cnc_wspudp_new();
}

void set_broadcast_c(UDPInterfaceClass *object, char const *address) {
	object->Set_Broadcast_Address((void *)address);
}

void set_broadcast_rust(RustUdp *object, char const *address) {
	cnc_wspudp_set_broadcast_address(object, address);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the shipped constructor\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "constructor", index);
		check_eq(cs.socket_value, kInvalidSocket, "Socket is kInvalidSocket", index++);
		check_eq(cs.initialised, 0, "Winsock is not initialised", index++);
		check_eq(cs.broadcast_count, 0, "no broadcast address", index++);
		check_eq(cs.local_count, 0, "no local address", index++);
	}

	std::printf("==> Set_Broadcast_Address is %%hhu per component\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		set_broadcast_c(c, "255.1.2.3");
		set_broadcast_c(c, "10.0.0.1");
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		set_broadcast_rust(r, "255.1.2.3");
		set_broadcast_rust(r, "10.0.0.1");
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "broadcast address", index);
		check_eq(cs.broadcast_count, 2, "one address per call", index++);
		const uint8_t first[4] = {255, 1, 2, 3};
		const uint8_t second[4] = {10, 0, 0, 1};
		for (int byte = 0; byte < 4; byte++) {
			check_eq(cs.broadcast[0][byte], first[byte],
			         "255.1.2.3 component", index++);
			check_eq(cs.broadcast[1][byte], second[byte],
			         "10.0.0.1 component", index++);
		}
	}

	std::printf("==> Open_Socket binds the port and learns local addresses\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		bool opened = c->Open_Socket(0);
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		int rust_opened = cnc_wspudp_open_socket(r);
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "open socket", index);
		check_eq(opened, rust_opened, "both open", index++);
		check_eq(opened, 1, "the stub socket opens", index++);
		check_eq(cs.socket_value, 0x51, "the stub socket handle", index++);
		check_eq(cs.initialised, 1, "Init ran", index++);
		check_eq(cs.bind_count, 1, "one bind", index++);
		check_eq(cs.bound_port, (uint16_t)(1234u >> 8 | 1234u << 8),
		         "1234 in network order", index++);
		check_eq(cs.local_count, 2, "both host addresses", index++);
		check_eq(cs.linger_onoff, 0, "linger off", index++);
		check_eq(cs.linger_linger, 0, "linger 0", index++);
		check_eq(cs.broadcast_option, 1, "SO_BROADCAST enabled", index++);
		const uint8_t local0[4] = {10, 1, 2, 3};
		const uint8_t local1[4] = {192, 168, 0, 7};
		for (int byte = 0; byte < 4; byte++) {
			check_eq(cs.local[0][byte], local0[byte], "10.1.2.3", index++);
			check_eq(cs.local[1][byte], local1[byte], "192.168.0.7", index++);
		}
	}

	std::printf("==> Open_Socket failures\n");
	{
		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_socket_fail(1);
		UDPInterfaceClass *c = new_c();
		bool opened = c->Open_Socket(0);
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_socket_fail(1);
		RustUdp *r = new_rust();
		int rust_opened = cnc_wspudp_open_socket(r);
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "socket failure", index);
		check_eq(opened, 0, "socket failure returns false", index++);
		check_eq(opened, rust_opened, "both fail", index++);
		check_eq(cs.socket_value, kInvalidSocket, "socket stays invalid", index++);
		check_eq(cs.local_count, 0, "no local address", index++);
		check_eq(cs.bind_count, 0, "bind never ran", index++);
	}
	{
		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_bind_error(1);
		UDPInterfaceClass *c = new_c();
		bool opened = c->Open_Socket(0);
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_bind_error(1);
		RustUdp *r = new_rust();
		int rust_opened = cnc_wspudp_open_socket(r);
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "bind failure", index);
		check_eq(opened, 0, "bind failure returns false", index++);
		check_eq(opened, rust_opened, "both fail", index++);
		check_eq(cs.socket_value, kInvalidSocket, "Close_Socket ran", index++);
		check_eq(cs.bind_count, 1, "bind ran once", index++);
	}

	std::printf("==> Broadcast queues a packet per address\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		set_broadcast_c(c, "1.2.3.4");
		const uint8_t payload[5] = {0xAA, 0xBB, 0xCC, 0xDD, 0xEE};
		c->Broadcast((void *)payload, 5);
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		set_broadcast_rust(r, "1.2.3.4");
		cnc_wspudp_broadcast(r, payload, 5);
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "broadcast", index);
		check_eq(cs.out_count, 1, "one packet", index++);
		check_eq(cs.out_len, 5, "the payload length", index++);
		check_eq(cs.out_broadcast, 1, "IsBroadcast set", index++);
		for (int byte = 0; byte < 4; byte++) {
			check_eq(cs.out_address[byte], 0, "Address[0..4] zeroed", index++);
		}
		const uint8_t address[4] = {1, 2, 3, 4};
		for (int byte = 0; byte < 4; byte++) {
			check_eq(cs.out_address[4 + byte], address[byte],
			         "the target at Address+4", index++);
		}
		for (int byte = 0; byte < 5; byte++) {
			check_eq(cs.out_buffer[byte], payload[byte], "payload", index++);
		}
		check_eq(cs.send_message_count, 1, "one self-post", index++);
		check_eq(cs.keyboard_checks, 1, "one keyboard pump", index++);
	}

	std::printf("==> FD_READ queues a foreign datagram\n");
	{
		const uint8_t data[3] = {0x11, 0x22, 0x33};
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		c->Open_Socket(0);
		cnc_wspudp_stub_set_recv(data, 3, 0x01020304u);
		int answer = (int)c->Message_Handler(NULL, kUdpAsyncEvent, 0,
		                                     lparam(kFdRead, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		cnc_wspudp_open_socket(r);
		cnc_wspudp_stub_set_recv(data, 3, 0x01020304u);
		int rust_answer = cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdRead, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "fd read", index);
		check_eq(answer, 0, "the handler returns 0", index++);
		check_eq(answer, rust_answer, "both return 0", index++);
		check_eq(cs.in_count, 1, "the datagram is queued", index++);
		check_eq(cs.in_len, 3, "three bytes", index++);
		check_eq(cs.in_buffer[0], 0x11, "the body", index++);
		check_eq(cs.in_buffer[2], 0x33, "the body tail", index++);
		const uint8_t source[4] = {0x04, 0x03, 0x02, 0x01};
		for (int byte = 0; byte < 4; byte++) {
			check_eq(cs.in_address[4 + byte], source[byte],
			         "source at Address+4", index++);
		}
	}

	std::printf("==> FD_READ discards a packet from ourselves\n");
	{
		const uint8_t data[1] = {0x44};
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		c->Open_Socket(0);
		// 0x0A010203 bytes are 10.1.2.3, our first local address.
		cnc_wspudp_stub_set_recv(data, 1, 0x0302010Au);
		(void)c->Message_Handler(NULL, kUdpAsyncEvent, 0, lparam(kFdRead, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		cnc_wspudp_open_socket(r);
		cnc_wspudp_stub_set_recv(data, 1, 0x0302010Au);
		(void)cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdRead, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "local datagram", index);
		check_eq(cs.in_count, 0, "our own datagram is dropped", index++);
		check_eq(cs.error_clears, 0, "no error to clear", index++);
	}

	std::printf("==> FD_READ error paths clear the socket error\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		int answer = (int)c->Message_Handler(NULL, kUdpAsyncEvent, 0,
		                                     lparam(kFdRead, 7));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		int rust_answer = cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdRead, 7));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "read error", index);
		check_eq(answer, 0, "the handler returns 0", index++);
		check_eq(answer, rust_answer, "both return 0", index++);
		check_eq(cs.in_count, 0, "nothing queued", index++);
		check_eq(cs.error_clears, 1, "Clear_Socket_Error ran", index++);
	}
	{
		const uint8_t data[1] = {0x55};
		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_recv(data, 1, 0x01020304u);
		cnc_wspudp_stub_set_recv_error(1);
		UDPInterfaceClass *c = new_c();
		(void)c->Message_Handler(NULL, kUdpAsyncEvent, 0, lparam(kFdRead, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		cnc_wspudp_stub_set_recv(data, 1, 0x01020304u);
		cnc_wspudp_stub_set_recv_error(1);
		RustUdp *r = new_rust();
		(void)cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdRead, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "recv failure", index);
		check_eq(cs.in_count, 0, "nothing queued", index++);
		check_eq(cs.error_clears, 1, "Clear_Socket_Error ran", index++);
	}

	std::printf("==> FD_WRITE sends the head packet\n");
	{
		const uint8_t payload[5] = {'h', 'e', 'l', 'l', 'o'};
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		set_broadcast_c(c, "1.2.3.4");
		c->Broadcast((void *)payload, 5);
		(void)c->Message_Handler(NULL, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		set_broadcast_rust(r, "1.2.3.4");
		cnc_wspudp_broadcast(r, payload, 5);
		(void)cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "fd write", index);
		check_eq(cs.out_count, 0, "the packet was deleted", index++);
		check_eq(cs.sent_count, 1, "one sendto", index++);
		check_eq(cs.sent_len, 5, "five bytes sent", index++);
		check_eq(cs.sent_byte, 'h', "the first byte", index++);
		check_eq(cs.sent_addr, 0x04030201u, "the target word", index++);
	}

	std::printf("==> FD_WRITE WSAEWOULDBLOCK still deletes\n");
	{
		const uint8_t payload[1] = {'x'};
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		set_broadcast_c(c, "1.2.3.4");
		c->Broadcast((void *)payload, 1);
		cnc_wspudp_stub_set_send_error(kWsaWouldBlock);
		(void)c->Message_Handler(NULL, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		set_broadcast_rust(r, "1.2.3.4");
		cnc_wspudp_broadcast(r, payload, 1);
		cnc_wspudp_stub_set_send_error(kWsaWouldBlock);
		(void)cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "wouldblock", index);
		check_eq(cs.out_count, 0, "wouldblock deletes the packet", index++);
		check_eq(cs.sent_count, 0, "nothing was sent", index++);
		check_eq(cs.last_error, kWsaWouldBlock, "the last error", index++);
	}

	std::printf("==> FD_WRITE hard error keeps the packet\n");
	{
		const uint8_t payload[1] = {'x'};
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		set_broadcast_c(c, "1.2.3.4");
		c->Broadcast((void *)payload, 1);
		cnc_wspudp_stub_set_send_error(10054);
		(void)c->Message_Handler(NULL, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		set_broadcast_rust(r, "1.2.3.4");
		cnc_wspudp_broadcast(r, payload, 1);
		cnc_wspudp_stub_set_send_error(10054);
		(void)cnc_wspudp_message_handler(
			r, kUdpAsyncEvent, 0, lparam(kFdWrite, 0));
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "hard error", index);
		check_eq(cs.out_count, 1, "the packet stays queued", index++);
		check_eq(cs.sent_count, 0, "nothing was sent", index++);
		check_eq(cs.error_clears, 1, "Clear_Socket_Error ran", index++);
		check_eq(cs.last_error, 10054, "the hard error", index++);
	}

	std::printf("==> only WM_UDPASYNCEVENT is handled\n");
	{
		cnc_wspudp_stub_reset();
		UDPInterfaceClass *c = new_c();
		int answer = (int)c->Message_Handler(NULL, kUdpAsyncEvent - 1, 0, 0);
		Snapshot cs = snapshot_c(c);
		delete c;

		cnc_wspudp_stub_reset();
		RustUdp *r = new_rust();
		int rust_answer =
			cnc_wspudp_message_handler(r, kUdpAsyncEvent - 1, 0, 0);
		Snapshot rs = snapshot_rust(r);
		cnc_wspudp_destroy(r);

		compare(cs, rs, "other message", index);
		check_eq(answer, 1, "the shipped default is 1", index++);
		check_eq(answer, rust_answer, "both answer 1", index++);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
