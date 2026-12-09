// Differential test: `WinsockInterfaceClass` from REDALERT/WSPROTO.CPP vs the
// cpp2rust translation.
//
// The extraction in `cpp/extracted/wsproto/` is the shipped class,
// de-virtualized, with its `DynamicVectorClass<WinsockBufferType *>` members
// replaced by the concrete `PacketList` and every Winsock call routed onto the
// `cnc_wsproto_*` stub ABI. That stub is one socket state shared with the Rust
// crate, so both halves compile the same bodies and the same socket stub; what
// is compared is the shipped logic.
//
// Both sides are driven through identical scenarios and recorded in two
// structurally identical `Snapshot`s: the object's own fields plus the stub
// state each side left behind. Every recorded field is checked between the two
// sides and, where it is a shipped constant, against that constant too.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#define private public
#define protected public
#include "wsproto.h"
#undef private
#undef protected

#include <cstdio>
#include <cstring>
#include <cstdint>

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long c, long long r, char const *what, char const *step) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s: %s C++=%lld Rust=%lld\n", step, what, c, r);
		failures++;
	}
}

/// The Rust crate's opaque `WinsockInterface`.
struct RustObject;

extern "C" {
RustObject *cnc_wsproto_new();
void cnc_wsproto_destroy(RustObject *object);
int cnc_wsproto_init(RustObject *object);
void cnc_wsproto_close(RustObject *object);
void cnc_wsproto_close_socket(RustObject *object);
int cnc_wsproto_start_listening(RustObject *object);
void cnc_wsproto_stop_listening(RustObject *object);
void cnc_wsproto_discard_in_buffers(RustObject *object);
void cnc_wsproto_discard_out_buffers(RustObject *object);
int cnc_wsproto_read(RustObject *object, uint8_t *buffer, int *buffer_len,
                     uint8_t *address, int *address_len);
void cnc_wsproto_write_to(RustObject *object, const uint8_t *buffer,
                          int buffer_len, const uint8_t *address);
void cnc_wsproto_broadcast(RustObject *object, const uint8_t *buffer,
                           int buffer_len);
void cnc_wsproto_clear_socket_error(RustObject *object, uint32_t socket);
int cnc_wsproto_set_socket_options(RustObject *object);
int cnc_wsproto_initialised(RustObject *object);
uint32_t cnc_wsproto_socket(RustObject *object);
uint64_t cnc_wsproto_async(RustObject *object);
void cnc_wsproto_set_socket(RustObject *object, uint32_t socket);
void cnc_wsproto_set_async(RustObject *object, uint64_t handle);
int cnc_wsproto_in_count(RustObject *object);
int cnc_wsproto_out_count(RustObject *object);
int cnc_wsproto_packet_len(RustObject *object, int incoming, int index);
uint8_t cnc_wsproto_packet_byte(RustObject *object, int incoming, int index,
                                int offset);
uint8_t cnc_wsproto_packet_address_byte(RustObject *object, int incoming,
                                        int index, int offset);
int cnc_wsproto_packet_broadcast(RustObject *object, int index);
void cnc_wsproto_stub_push_packet(RustObject *object, int incoming,
                                  const uint8_t *buffer, int length,
                                  const uint8_t *address);

void cnc_wsproto_stub_reset();
void cnc_wsproto_stub_set_startup_fail(int fail);
void cnc_wsproto_stub_set_wsa_version(uint16_t version);
void cnc_wsproto_stub_set_async_select_fail(int fail);
void cnc_wsproto_stub_set_setsockopt_fail(int fail);
void cnc_wsproto_stub_set_main_window(uint64_t window);
int cnc_wsproto_stub_startup_count();
int cnc_wsproto_stub_cleanup_count();
int cnc_wsproto_stub_async_select_count();
uint32_t cnc_wsproto_stub_async_socket();
uint32_t cnc_wsproto_stub_async_message();
int cnc_wsproto_stub_async_events();
uint64_t cnc_wsproto_stub_async_window();
int cnc_wsproto_stub_cancel_count();
uint64_t cnc_wsproto_stub_cancel_request();
int cnc_wsproto_stub_close_count();
uint32_t cnc_wsproto_stub_closed_socket();
int cnc_wsproto_stub_setsockopt_count();
int cnc_wsproto_stub_getsockopt_count();
int cnc_wsproto_stub_rcvbuf();
int cnc_wsproto_stub_sndbuf();
int cnc_wsproto_stub_keyboard_checks();
int cnc_wsproto_stub_send_message_count();
int cnc_wsproto_stub_error_clears();
int cnc_wsproto_stub_last_error();
}

const uint32_t kInvalidSocket = 0xFFFFFFFFu;
const uint64_t kInvalidHandle = 0xFFFFFFFFFFFFFFFFull;

/// The recorded answer of one side. Every field is filled by the same reads in
/// `snapshot_c` and `snapshot_rust`; only the entry point differs.
struct Snapshot {
	int initialised;
	uint32_t socket;
	uint64_t async;
	int in_count;
	int out_count;
	int out_len;
	int out_broadcast;
	uint8_t out_buffer[8];
	uint8_t out_address[10];
	int in_len;
	uint8_t in_buffer[8];
	uint8_t in_address[10];
	int read_result;
	int read_address_len;
	uint8_t read_buffer[8];
	uint8_t read_address[12];
	int startup_count;
	int cleanup_count;
	int async_select_count;
	uint32_t async_socket;
	uint32_t async_message;
	int async_events;
	uint64_t async_window;
	int cancel_count;
	uint64_t cancel_request;
	int close_count;
	uint32_t closed_socket;
	int setsockopt_count;
	int getsockopt_count;
	int rcvbuf;
	int sndbuf;
	int keyboard_checks;
	int send_message_count;
	int error_clears;
	int last_error;
};

void record_stub(Snapshot &s) {
	s.startup_count = cnc_wsproto_stub_startup_count();
	s.cleanup_count = cnc_wsproto_stub_cleanup_count();
	s.async_select_count = cnc_wsproto_stub_async_select_count();
	s.async_socket = cnc_wsproto_stub_async_socket();
	s.async_message = cnc_wsproto_stub_async_message();
	s.async_events = cnc_wsproto_stub_async_events();
	s.async_window = cnc_wsproto_stub_async_window();
	s.cancel_count = cnc_wsproto_stub_cancel_count();
	s.cancel_request = cnc_wsproto_stub_cancel_request();
	s.close_count = cnc_wsproto_stub_close_count();
	s.closed_socket = cnc_wsproto_stub_closed_socket();
	s.setsockopt_count = cnc_wsproto_stub_setsockopt_count();
	s.getsockopt_count = cnc_wsproto_stub_getsockopt_count();
	s.rcvbuf = cnc_wsproto_stub_rcvbuf();
	s.sndbuf = cnc_wsproto_stub_sndbuf();
	s.keyboard_checks = cnc_wsproto_stub_keyboard_checks();
	s.send_message_count = cnc_wsproto_stub_send_message_count();
	s.error_clears = cnc_wsproto_stub_error_clears();
	s.last_error = cnc_wsproto_stub_last_error();
}

void record_packet(Snapshot &s, bool incoming, int length, int broadcast,
                   const uint8_t *buffer, const uint8_t *address) {
	if (incoming) {
		s.in_len = length;
	} else {
		s.out_len = length;
		s.out_broadcast = broadcast;
	}
	for (int i = 0; i < 8; i++) {
		(incoming ? s.in_buffer : s.out_buffer)[i] = buffer[i];
	}
	/* `WriteTo` copies ten address bytes and `Broadcast` copies none; only
	** those bytes are meaningful, so the rest is left zero on both sides. */
	if (!incoming && broadcast) {
		return;
	}
	for (int i = 0; i < 10; i++) {
		(incoming ? s.in_address : s.out_address)[i] = address[i];
	}
}

Snapshot snapshot_c(WinsockInterfaceClass *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.initialised = object->WinsockInitialised ? 1 : 0;
	s.socket = (uint32_t)object->Socket;
	s.async = (uint64_t)(uintptr_t)object->ASync;
	s.in_count = object->InBuffers.Count();
	s.out_count = object->OutBuffers.Count();
	if (s.out_count > 0) {
		WinsockBufferType *packet = object->OutBuffers[0];
		record_packet(s, false, packet->BufferLen, packet->IsBroadcast ? 1 : 0,
			packet->Buffer, packet->Address);
	}
	if (s.in_count > 0) {
		WinsockBufferType *packet = object->InBuffers[0];
		record_packet(s, true, packet->BufferLen, packet->IsBroadcast ? 1 : 0,
			packet->Buffer, packet->Address);
	}
	record_stub(s);
	return s;
}

Snapshot snapshot_rust(RustObject *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.initialised = cnc_wsproto_initialised(object);
	s.socket = cnc_wsproto_socket(object);
	s.async = cnc_wsproto_async(object);
	s.in_count = cnc_wsproto_in_count(object);
	s.out_count = cnc_wsproto_out_count(object);
	if (s.out_count > 0) {
		uint8_t buffer[8];
		uint8_t address[10];
		for (int i = 0; i < 8; i++) {
			buffer[i] = cnc_wsproto_packet_byte(object, 0, 0, i);
		}
		for (int i = 0; i < 10; i++) {
			address[i] = cnc_wsproto_packet_address_byte(object, 0, 0, i);
		}
		record_packet(s, false, cnc_wsproto_packet_len(object, 0, 0),
			cnc_wsproto_packet_broadcast(object, 0), buffer, address);
	}
	if (s.in_count > 0) {
		uint8_t buffer[8];
		uint8_t address[10];
		for (int i = 0; i < 8; i++) {
			buffer[i] = cnc_wsproto_packet_byte(object, 1, 0, i);
		}
		for (int i = 0; i < 10; i++) {
			address[i] = cnc_wsproto_packet_address_byte(object, 1, 0, i);
		}
		record_packet(s, true, cnc_wsproto_packet_len(object, 1, 0), 0,
			buffer, address);
	}
	record_stub(s);
	return s;
}

#define CHECK(field) check_eq(c.field, r.field, #field, step)
#define CHECK_BYTES(field) \
	for (int i = 0; i < (int)sizeof(c.field); i++) { \
		check_eq(c.field[i], r.field[i], #field "[i]", step); \
	}

void compare(const char *step, const Snapshot &c, const Snapshot &r) {
	CHECK(initialised);
	CHECK(socket);
	CHECK(async);
	CHECK(in_count);
	CHECK(out_count);
	CHECK(out_len);
	CHECK(out_broadcast);
	CHECK_BYTES(out_buffer);
	CHECK_BYTES(out_address);
	CHECK(in_len);
	CHECK_BYTES(in_buffer);
	CHECK_BYTES(in_address);
	CHECK(read_result);
	CHECK(read_address_len);
	CHECK_BYTES(read_buffer);
	CHECK_BYTES(read_address);
	CHECK(startup_count);
	CHECK(cleanup_count);
	CHECK(async_select_count);
	CHECK(async_socket);
	CHECK(async_message);
	CHECK(async_events);
	CHECK(async_window);
	CHECK(cancel_count);
	CHECK(cancel_request);
	CHECK(close_count);
	CHECK(closed_socket);
	CHECK(setsockopt_count);
	CHECK(getsockopt_count);
	CHECK(rcvbuf);
	CHECK(sndbuf);
	CHECK(keyboard_checks);
	CHECK(send_message_count);
	CHECK(error_clears);
	CHECK(last_error);
}

const uint8_t kPayload[8] = {1, 2, 3, 4, 5, 6, 7, 8};
uint8_t kAddress[64];

void init_address() {
	for (int i = 0; i < 64; i++) {
		kAddress[i] = (uint8_t)(0x10 + i);
	}
}

void push_c(WinsockInterfaceClass *object, bool incoming) {
	WinsockBufferType *packet = new WinsockBufferType;
	std::memset(packet, 0, sizeof(*packet));
	std::memcpy(packet->Buffer, kPayload, sizeof(kPayload));
	std::memcpy(packet->Address, kAddress, 64);
	packet->BufferLen = (int)sizeof(kPayload);
	packet->IsBroadcast = false;
	(incoming ? object->InBuffers : object->OutBuffers).Add(packet);
}

void push_rust(RustObject *object, bool incoming) {
	cnc_wsproto_stub_push_packet(object, incoming ? 1 : 0, kPayload,
		(int)sizeof(kPayload), kAddress);
}

} // namespace

int main() {
	init_address();

	// --- constructor defaults ---------------------------------------------
	{
		const char *step = "constructor";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.socket, kInvalidSocket, "ctor socket", step);
		check_eq(c.async, kInvalidHandle, "ctor async", step);
		check_eq(c.initialised, 0, "ctor initialised", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Init: success, version mismatch, startup failure -----------------
	{
		const char *step = "init";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Init();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_init(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.initialised, 1, "init initialised", step);
		check_eq(c.startup_count, 1, "init startup count", step);
		cnc_wsproto_destroy(rust);
	}
	{
		const char *step = "init version mismatch";
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_wsa_version(0x0100);
		WinsockInterfaceClass cpp;
		cpp.Init();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_wsa_version(0x0100);
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_init(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.initialised, 0, "version initialised", step);
		cnc_wsproto_destroy(rust);
	}
	{
		const char *step = "init startup failure";
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_startup_fail(1);
		WinsockInterfaceClass cpp;
		cpp.Init();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_startup_fail(1);
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_init(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.initialised, 0, "failure initialised", step);
		check_eq(c.last_error, 10091, "failure last error", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Start_Listening ---------------------------------------------------
	{
		const char *step = "start listening";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Socket = 0x55;
		MainWindow = (HWND)0x1234;
		cnc_wsproto_stub_set_main_window(0x1234);
		cpp.Start_Listening();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_socket(rust, 0x55);
		cnc_wsproto_stub_set_main_window(0x1234);
		cnc_wsproto_start_listening(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.async_select_count, 1, "select count", step);
		check_eq(c.async_message, 0, "select message", step);
		check_eq(c.async_events, 3, "select events", step);
		cnc_wsproto_destroy(rust);
	}
	{
		const char *step = "start listening failure";
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_async_select_fail(1);
		MainWindow = 0;
		cnc_wsproto_stub_set_main_window(0);
		WinsockInterfaceClass cpp;
		cpp.Socket = 0x55;
		cpp.ASync = (HANDLE)0xAB;
		cpp.Start_Listening();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_async_select_fail(1);
		cnc_wsproto_stub_set_main_window(0);
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_socket(rust, 0x55);
		cnc_wsproto_set_async(rust, 0xAB);
		cnc_wsproto_start_listening(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.cancel_count, 1, "cancel count", step);
		check_eq(c.cancel_request, 0xAB, "cancel request", step);
		check_eq(c.async, kInvalidHandle, "async invalidated", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Stop_Listening ----------------------------------------------------
	{
		const char *step = "stop listening";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.ASync = (HANDLE)0x77;
		cpp.Stop_Listening();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_async(rust, 0x77);
		cnc_wsproto_stop_listening(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.cancel_count, 1, "stop cancel count", step);
		check_eq(c.cancel_request, 0x77, "stop cancel request", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Close_Socket ------------------------------------------------------
	{
		const char *step = "close socket";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Socket = 0x99;
		cpp.Close_Socket();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_socket(rust, 0x99);
		cnc_wsproto_close_socket(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.close_count, 1, "close count", step);
		check_eq(c.closed_socket, 0x99, "closed socket", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Close after Init --------------------------------------------------
	{
		const char *step = "close";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.WinsockInitialised = true;
		cpp.Socket = 0x99;
		cpp.ASync = (HANDLE)0x77;
		cnc_wsproto_stub_reset();
		cpp.Close();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_init(rust);
		cnc_wsproto_set_socket(rust, 0x99);
		cnc_wsproto_set_async(rust, 0x77);
		cnc_wsproto_stub_reset();
		cnc_wsproto_close(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.cancel_count, 1, "close cancel", step);
		check_eq(c.close_count, 1, "close close", step);
		check_eq(c.cleanup_count, 1, "close cleanup", step);
		cnc_wsproto_destroy(rust);
	}

	// --- WriteTo -----------------------------------------------------------
	{
		const char *step = "write to";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.WriteTo((void *)kPayload, 5, (void *)kAddress);
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_write_to(rust, kPayload, 5, kAddress);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.out_count, 1, "write out count", step);
		check_eq(c.out_len, 5, "write length", step);
		check_eq(c.out_broadcast, 0, "write broadcast", step);
		check_eq(c.out_address[9], kAddress[9], "write address 9", step);
		check_eq(c.send_message_count, 1, "write send message", step);
		check_eq(c.keyboard_checks, 1, "write keyboard", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Broadcast ---------------------------------------------------------
	{
		const char *step = "broadcast";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Broadcast((void *)kPayload, 6);
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_broadcast(rust, kPayload, 6);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.out_count, 1, "broadcast out count", step);
		check_eq(c.out_len, 6, "broadcast length", step);
		check_eq(c.out_broadcast, 1, "broadcast flag", step);
		check_eq(c.out_address[0], 0, "broadcast address zero", step);
		check_eq(c.send_message_count, 1, "broadcast send message", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Read --------------------------------------------------------------
	{
		const char *step = "read";
		uint8_t cpp_buffer[64];
		uint8_t cpp_address[64];
		std::memset(cpp_buffer, 0, sizeof(cpp_buffer));
		std::memset(cpp_address, 0, sizeof(cpp_address));
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		push_c(&cpp, true);
		Snapshot before_c = snapshot_c(&cpp);
		int cpp_len = (int)sizeof(cpp_buffer);
		int cpp_addr_len = (int)sizeof(cpp_address);
		int cpp_result = cpp.Read(cpp_buffer, cpp_len, cpp_address, cpp_addr_len);
		Snapshot c = snapshot_c(&cpp);
		c.read_result = cpp_result;
		c.read_address_len = cpp_addr_len;
		std::memcpy(c.read_buffer, cpp_buffer, 8);
		std::memcpy(c.read_address, cpp_address, 10);

		uint8_t rust_buffer[64];
		uint8_t rust_address[64];
		std::memset(rust_buffer, 0, sizeof(rust_buffer));
		std::memset(rust_address, 0, sizeof(rust_address));
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		push_rust(rust, true);
		Snapshot before_r = snapshot_rust(rust);
		int rust_len = (int)sizeof(rust_buffer);
		int rust_addr_len = (int)sizeof(rust_address);
		int rust_result = cnc_wsproto_read(rust, rust_buffer, &rust_len,
			rust_address, &rust_addr_len);
		Snapshot r = snapshot_rust(rust);
		r.read_result = rust_result;
		r.read_address_len = rust_addr_len;
		std::memcpy(r.read_buffer, rust_buffer, 8);
		std::memcpy(r.read_address, rust_address, 10);

		compare("read before", before_c, before_r);
		compare(step, c, r);
		check_eq(c.read_result, 8, "read result", step);
		check_eq(c.read_address_len, 64, "read address len", step);
		check_eq(c.in_count, 0, "read consumed", step);
		check_eq(c.keyboard_checks, 1, "read keyboard", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Discard both buffer lists ----------------------------------------
	{
		const char *step = "discard";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		push_c(&cpp, true);
		push_c(&cpp, true);
		push_c(&cpp, false);
		cpp.Discard_In_Buffers();
		cpp.Discard_Out_Buffers();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		push_rust(rust, true);
		push_rust(rust, true);
		push_rust(rust, false);
		cnc_wsproto_discard_in_buffers(rust);
		cnc_wsproto_discard_out_buffers(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.in_count, 0, "discard in", step);
		check_eq(c.out_count, 0, "discard out", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Clear_Socket_Error ------------------------------------------------
	{
		const char *step = "clear socket error";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Clear_Socket_Error(0x42);
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_clear_socket_error(rust, 0x42);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.getsockopt_count, 1, "getsockopt count", step);
		check_eq(c.setsockopt_count, 1, "setsockopt count", step);
		check_eq(c.error_clears, 1, "error clears", step);
		cnc_wsproto_destroy(rust);
	}

	// --- Set_Socket_Options ------------------------------------------------
	{
		const char *step = "set socket options";
		cnc_wsproto_stub_reset();
		WinsockInterfaceClass cpp;
		cpp.Socket = 0x42;
		cpp.Set_Socket_Options();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_socket(rust, 0x42);
		cnc_wsproto_set_socket_options(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.setsockopt_count, 2, "options count", step);
		check_eq(c.rcvbuf, 1024 * 128, "receive buffer", step);
		check_eq(c.sndbuf, 1024 * 128, "send buffer", step);
		cnc_wsproto_destroy(rust);
	}
	{
		const char *step = "set socket options failure";
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_setsockopt_fail(1);
		WinsockInterfaceClass cpp;
		cpp.Socket = 0x42;
		bool cpp_ok = cpp.Set_Socket_Options();
		Snapshot c = snapshot_c(&cpp);
		cnc_wsproto_stub_reset();
		cnc_wsproto_stub_set_setsockopt_fail(1);
		RustObject *rust = cnc_wsproto_new();
		cnc_wsproto_set_socket(rust, 0x42);
		int rust_ok = cnc_wsproto_set_socket_options(rust);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(cpp_ok ? 1 : 0, rust_ok, "options result", step);
		check_eq(c.setsockopt_count, 2, "failure count", step);
		check_eq(c.last_error, 10042, "failure last error", step);
		cnc_wsproto_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
		failures == 0 ? "all ok" : "FAILED", checks, failures);
	return failures == 0 ? 0 : 1;
}
