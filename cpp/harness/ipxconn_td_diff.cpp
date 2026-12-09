// Differential test: IPXConnClass from TIBERIANDAWN/IPXCONN.CPP vs the cpp2rust
// translation (`cnc_ipxconn`).
//
// The unit is the IPX connection: the constructor's bridge pre-compute,
// `Configure`, the two listening toggles, `Send`/`Send_To`/`Broadcast`, and the
// socket open/close pair. Both halves compile the same extraction
// (`cpp/extracted/ipxconn_td`), whose `ipxconnstub.h` spells `IPXAddressClass`,
// the reduced `ConnectionClass`, the two `TcpipManagerClass` members and the
// IPX runtime. The stub ABI is the Rust crate's, so the C++ half reads the same
// scripted answers the Rust half does; each half is re-armed and its records
// compared.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/ipxconn_td -Icpp/win32shim \
//     cpp/harness/ipxconn_diff.cpp cpp/extracted/ipxconn_td/ipxconn.cpp \
//     cpp/extracted/ipxconn_td/ipxconnstub.cpp rust/target/release/libcnc_ipxconn_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ipxconn_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>

#define protected public
#define private public
#include "ipxconn.h"
#undef private
#undef protected

extern "C" {
void *cnc_ipxconn_create(int numsend, int numreceive, int maxlen,
                         unsigned short magicnum, unsigned char const *net,
                         unsigned char const *node, int id, char const *name);
void cnc_ipxconn_destroy(void *handle);
int cnc_ipxconn_immed_set(void const *handle);
int cnc_ipxconn_id(void const *handle);
int cnc_ipxconn_immediate_address_byte(void const *handle, int index);
int cnc_ipxconn_name(void const *handle, char *out, int capacity);
int cnc_ipxconn_address_net_byte(void const *handle, int index);
int cnc_ipxconn_address_node_byte(void const *handle, int index);
void cnc_ipxconn_init(void *handle);
int cnc_ipxconn_send(void *handle, unsigned char *buf, int length);
void cnc_ipxconn_configure(unsigned short socket, int conn_num,
                           void *listen_ecb, void *send_ecb,
                           void *listen_header, void *send_header,
                           char *listen_buf, char *send_buf,
                           int handler_rm_ptr, int maxpacketlen);
int cnc_ipxconn_start_listening_static();
int cnc_ipxconn_stop_listening();
int cnc_ipxconn_broadcast(unsigned char *buf, int length);
int cnc_ipxconn_configured();
int cnc_ipxconn_socket_open();
int cnc_ipxconn_listening();
int cnc_ipxconn_packet_len();
int cnc_ipxconn_socket();
int cnc_ipxconn_connection_num();
int cnc_ipxconn_handler();
void cnc_ipxconn_reset_class_state();

void cnc_ipxconn_set_winsock_connected(int value);
int cnc_ipxconn_winsock_writes();
int cnc_ipxconn_winsock_write_len();
int cnc_ipxconn_winsock_write_byte(int index);
void cnc_ipxconn_set_open_socket_results(int first, int after);
int cnc_ipxconn_open_socket_calls();
int cnc_ipxconn_open_socket_last();
int cnc_ipxconn_close_socket_calls();
int cnc_ipxconn_close_socket_last();
void cnc_ipxconn_set_local_target(int result, unsigned char const *bridge);
int cnc_ipxconn_local_target_calls();
int cnc_ipxconn_local_target_socket();
void cnc_ipxconn_set_send_result(int value);
int cnc_ipxconn_send_calls();
int cnc_ipxconn_send_len();
int cnc_ipxconn_send_byte(int index);
int cnc_ipxconn_send_dest_byte(int index);
int cnc_ipxconn_send_net_byte(int index);
int cnc_ipxconn_send_node_byte(int index);
void cnc_ipxconn_set_broadcast_result(int value);
int cnc_ipxconn_broadcast_calls();
int cnc_ipxconn_broadcast_len();
int cnc_ipxconn_broadcast_byte(int index);
void cnc_ipxconn_set_start_listening_result(int value);
int cnc_ipxconn_shut_down_calls();
void cnc_ipxconn_stub_reset();
}

namespace {

int checks = 0;
int failures = 0;

void check_int(int cpp, int rust, char const *what) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
}

struct ConnState {
	int id;
	int immed_set;
	unsigned char immediate[6];
	unsigned char net[4];
	unsigned char node[6];
	std::string name;
};

ConnState read_cpp(IPXConnClass &conn) {
	ConnState s;
	s.id = conn.ID;
	s.immed_set = conn.Immed_Set;
	std::memcpy(s.immediate, conn.ImmediateAddress, 6);
	std::memcpy(s.net, conn.Address.NetworkNumber, 4);
	std::memcpy(s.node, conn.Address.NodeAddress, 6);
	s.name = std::string(conn.Name);
	return s;
}

ConnState read_rust(void *handle) {
	ConnState s;
	s.id = cnc_ipxconn_id(handle);
	s.immed_set = cnc_ipxconn_immed_set(handle);
	for (int i = 0; i < 6; i++) {
		s.immediate[i] = (unsigned char)cnc_ipxconn_immediate_address_byte(handle, i);
	}
	for (int i = 0; i < 4; i++) {
		s.net[i] = (unsigned char)cnc_ipxconn_address_net_byte(handle, i);
	}
	for (int i = 0; i < 6; i++) {
		s.node[i] = (unsigned char)cnc_ipxconn_address_node_byte(handle, i);
	}
	char name[64];
	std::memset(name, 0, sizeof(name));
	cnc_ipxconn_name(handle, name, sizeof(name));
	s.name = std::string(name);
	return s;
}

void check_state(ConnState const &cpp, ConnState const &rust, char const *what) {
	check_int(cpp.id, rust.id, what);
	check_int(cpp.immed_set, rust.immed_set, what);
	for (int i = 0; i < 6; i++) {
		check_int(cpp.immediate[i], rust.immediate[i], what);
	}
	for (int i = 0; i < 4; i++) {
		check_int(cpp.net[i], rust.net[i], what);
	}
	for (int i = 0; i < 6; i++) {
		check_int(cpp.node[i], rust.node[i], what);
	}
	checks++;
	if (cpp.name != rust.name) {
		std::printf("FAIL %s name: cpp='%s' rust='%s'\n", what, cpp.name.c_str(),
		            rust.name.c_str());
		failures++;
	}
}

struct Recs {
	int open_calls, open_last, close_calls, close_last;
	int target_calls, target_socket;
	int send_calls, send_len;
	int bc_calls, bc_len;
	int writes, write_len;
	int shut_downs;
	int send_dest[6], send_net[4], send_node[6];
	int send_bytes[8], bc_bytes[8], write_bytes[8];
};

Recs read_recs() {
	Recs r;
	r.open_calls = (int)cnc_ipxconn_open_socket_calls();
	r.open_last = cnc_ipxconn_open_socket_last();
	r.close_calls = (int)cnc_ipxconn_close_socket_calls();
	r.close_last = cnc_ipxconn_close_socket_last();
	r.target_calls = (int)cnc_ipxconn_local_target_calls();
	r.target_socket = cnc_ipxconn_local_target_socket();
	r.send_calls = (int)cnc_ipxconn_send_calls();
	r.send_len = cnc_ipxconn_send_len();
	r.bc_calls = (int)cnc_ipxconn_broadcast_calls();
	r.bc_len = cnc_ipxconn_broadcast_len();
	r.writes = (int)cnc_ipxconn_winsock_writes();
	r.write_len = cnc_ipxconn_winsock_write_len();
	r.shut_downs = (int)cnc_ipxconn_shut_down_calls();
	for (int i = 0; i < 6; i++) {
		r.send_dest[i] = cnc_ipxconn_send_dest_byte(i);
		r.send_node[i] = cnc_ipxconn_send_node_byte(i);
	}
	for (int i = 0; i < 4; i++) {
		r.send_net[i] = cnc_ipxconn_send_net_byte(i);
	}
	for (int i = 0; i < 8; i++) {
		r.send_bytes[i] = cnc_ipxconn_send_byte(i);
		r.bc_bytes[i] = cnc_ipxconn_broadcast_byte(i);
		r.write_bytes[i] = cnc_ipxconn_winsock_write_byte(i);
	}
	return r;
}

void check_recs(Recs const &cpp, Recs const &rust, char const *what) {
	check_int(cpp.open_calls, rust.open_calls, what);
	check_int(cpp.open_last, rust.open_last, what);
	check_int(cpp.close_calls, rust.close_calls, what);
	check_int(cpp.close_last, rust.close_last, what);
	check_int(cpp.target_calls, rust.target_calls, what);
	check_int(cpp.target_socket, rust.target_socket, what);
	check_int(cpp.send_calls, rust.send_calls, what);
	check_int(cpp.send_len, rust.send_len, what);
	check_int(cpp.bc_calls, rust.bc_calls, what);
	check_int(cpp.bc_len, rust.bc_len, what);
	check_int(cpp.writes, rust.writes, what);
	check_int(cpp.write_len, rust.write_len, what);
	check_int(cpp.shut_downs, rust.shut_downs, what);
	for (int i = 0; i < 6; i++) {
		check_int(cpp.send_dest[i], rust.send_dest[i], what);
		check_int(cpp.send_node[i], rust.send_node[i], what);
	}
	for (int i = 0; i < 4; i++) {
		check_int(cpp.send_net[i], rust.send_net[i], what);
	}
	for (int i = 0; i < 8; i++) {
		check_int(cpp.send_bytes[i], rust.send_bytes[i], what);
		check_int(cpp.bc_bytes[i], rust.bc_bytes[i], what);
		check_int(cpp.write_bytes[i], rust.write_bytes[i], what);
	}
}

// The constructor branch that reads `Configured==0` only exists before the
// first `Configure`, so this case runs first.
void case_ctor_unconfigured() {
	unsigned char net[4] = {9, 8, 7, 6};
	unsigned char node[6] = {1, 2, 3, 4, 5, 6};

	cnc_ipxconn_stub_reset();
	cnc_ipxconn_reset_class_state();
	IPXAddressClass cpp_addr;
	cpp_addr.Set_Address(net, node);
	IPXConnClass cpp(0, 0, 64, 0x1234, &cpp_addr, 7, (char *)"conn");
	void *rust = cnc_ipxconn_create(0, 0, 64, 0x1234, net, node, 7, "conn");
	check_state(read_cpp(cpp), read_rust(rust), "ctor configured=0");
	cnc_ipxconn_destroy(rust);

	// A null address keeps IPXAddressClass's broadcast default.
	cnc_ipxconn_stub_reset();
	IPXConnClass cpp_null(0, 0, 64, 0x1234, NULL, 9, (char *)"null");
	void *rust_null = cnc_ipxconn_create(0, 0, 64, 0x1234, NULL, NULL, 9, "null");
	check_state(read_cpp(cpp_null), read_rust(rust_null), "ctor null address");
	cnc_ipxconn_destroy(rust_null);

	// The connected constructor leaves the immediate address at its default;
	// the shipped object leaves it uninitialised, so only the stored fields are
	// compared.
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_set_winsock_connected(1);
	IPXConnClass cpp_conn(0, 0, 64, 0x1234, &cpp_addr, 11, (char *)"connected");
	void *rust_conn = cnc_ipxconn_create(0, 0, 64, 0x1234, net, node, 11, "connected");
	ConnState a = read_cpp(cpp_conn);
	ConnState b = read_rust(rust_conn);
	check_int(a.id, b.id, "ctor connected id");
	check_int(a.net[0], b.net[0], "ctor connected net");
	check_int(a.node[0], b.node[0], "ctor connected node");
	checks++;
	if (a.name != b.name) {
		std::printf("FAIL ctor connected name\n");
		failures++;
	}
	check_int(cnc_ipxconn_local_target_calls(), 0, "ctor connected no target");
	cnc_ipxconn_destroy(rust_conn);
	cnc_ipxconn_stub_reset();
}

void configure_both(unsigned short socket, int conn_num, int handler, int maxlen) {
	cnc_ipxconn_configure(socket, conn_num, NULL, NULL, NULL, NULL, NULL, NULL,
	                      handler, maxlen);
	IPXConnClass::Configure(socket, conn_num, NULL, NULL, NULL, NULL, NULL, NULL,
	                        handler, maxlen);
}

void case_configure() {
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_reset_class_state();
	configure_both(0x0abc, 3, 0x1234, 512);
	check_int(IPXConnClass::Configured, cnc_ipxconn_configured(), "configured");
	check_int(IPXConnClass::Socket, cnc_ipxconn_socket(), "configure socket");
	check_int(IPXConnClass::ConnectionNum, cnc_ipxconn_connection_num(),
	          "configure conn num");
	check_int(IPXConnClass::Handler, cnc_ipxconn_handler(), "configure handler");
	check_int(IPXConnClass::PacketLen, cnc_ipxconn_packet_len(),
	          "configure packet len");
}

void case_precompute() {
	unsigned char net[4] = {1, 2, 3, 4};
	unsigned char node[6] = {0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff};
	unsigned char bridge[6] = {0x11, 0x22, 0x33, 0x44, 0x55, 0x66};

	// Logged out: the node is the immediate address, IPX is not asked.
	cnc_ipxconn_stub_reset();
	configure_both(0x4321, 0, 0, 64);
	IPXAddressClass addr;
	addr.Set_Address(net, node);
	{
		IPXConnClass cpp(0, 0, 64, 1, &addr, 5, (char *)"loggedout");
		ConnState cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		void *rust = cnc_ipxconn_create(0, 0, 64, 1, net, node, 5, "loggedout");
		check_state(cpp_state, read_rust(rust), "precompute logged out");
		Recs rust_recs = read_recs();
		check_recs(cpp_recs, rust_recs, "precompute logged out recs");
		cnc_ipxconn_destroy(rust);
	}

	// Logged in: the bridge lookup is used on success.
	cnc_ipxconn_stub_reset();
	configure_both(0x4321, 5, 0, 64);
	{
		cnc_ipxconn_set_local_target(0, bridge);
		IPXConnClass cpp(0, 0, 64, 1, &addr, 5, (char *)"bridge");
		Recs cpp_recs = read_recs();
		ConnState cpp_state = read_cpp(cpp);
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_local_target(0, bridge);
		void *rust = cnc_ipxconn_create(0, 0, 64, 1, net, node, 5, "bridge");
		Recs rust_recs = read_recs();
		check_state(cpp_state, read_rust(rust), "precompute bridge");
		check_recs(cpp_recs, rust_recs, "precompute bridge recs");
		cnc_ipxconn_destroy(rust);
	}

	// Logged in, lookup fails: the node is the fallback.
	cnc_ipxconn_stub_reset();
	configure_both(0x4321, 5, 0, 64);
	{
		unsigned char none[6] = {0, 0, 0, 0, 0, 0};
		cnc_ipxconn_set_local_target(1, none);
		IPXConnClass cpp(0, 0, 64, 1, &addr, 5, (char *)"fallback");
		ConnState cpp_state = read_cpp(cpp);
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_local_target(1, none);
		void *rust = cnc_ipxconn_create(0, 0, 64, 1, net, node, 5, "fallback");
		check_state(cpp_state, read_rust(rust), "precompute fallback");
		cnc_ipxconn_destroy(rust);
	}
}

void case_send() {
	unsigned char net[4] = {9, 8, 7, 6};
	unsigned char node[6] = {0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5};
	unsigned char packet[5] = {'h', 'e', 'l', 'l', 'o'};

	cnc_ipxconn_stub_reset();
	configure_both(0x4321, 0, 0, 64);
	IPXAddressClass addr;
	addr.Set_Address(net, node);
	{
		cnc_ipxconn_set_send_result(1);
		IPXConnClass cpp(0, 0, 64, 1, &addr, 5, (char *)"send");
		int cpp_ret = cpp.Send((char *)packet, 5);
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_send_result(1);
		void *rust = cnc_ipxconn_create(0, 0, 64, 1, net, node, 5, "send");
		int rust_ret = cnc_ipxconn_send(rust, packet, 5);
		Recs rust_recs = read_recs();
		check_int(cpp_ret, rust_ret, "send return");
		check_recs(cpp_recs, rust_recs, "send recs");
		cnc_ipxconn_destroy(rust);
	}

	// The connected path writes through Winsock and succeeds.
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_set_winsock_connected(1);
	{
		IPXConnClass cpp(0, 0, 64, 1, &addr, 5, (char *)"connected");
		int cpp_ret = cpp.Send((char *)packet, 5);
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_winsock_connected(1);
		void *rust = cnc_ipxconn_create(0, 0, 64, 1, net, node, 5, "connected");
		int rust_ret = cnc_ipxconn_send(rust, packet, 5);
		Recs rust_recs = read_recs();
		check_int(cpp_ret, rust_ret, "connected send return");
		check_recs(cpp_recs, rust_recs, "connected send recs");
		cnc_ipxconn_destroy(rust);
	}
	cnc_ipxconn_stub_reset();
}

void case_broadcast() {
	unsigned char packet[4] = {'b', 'c', 'a', 's'};

	cnc_ipxconn_stub_reset();
	cnc_ipxconn_set_broadcast_result(1);
	{
		int cpp_ret = IPXConnClass::Broadcast((char *)packet, 4);
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_broadcast_result(1);
		int rust_ret = cnc_ipxconn_broadcast(packet, 4);
		Recs rust_recs = read_recs();
		check_int(cpp_ret, rust_ret, "broadcast return");
		check_recs(cpp_recs, rust_recs, "broadcast recs");
	}

	// Connected: the packet goes through Winsock.
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_set_winsock_connected(1);
	{
		int cpp_ret = IPXConnClass::Broadcast((char *)packet, 4);
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		cnc_ipxconn_set_winsock_connected(1);
		int rust_ret = cnc_ipxconn_broadcast(packet, 4);
		Recs rust_recs = read_recs();
		check_int(cpp_ret, rust_ret, "connected broadcast return");
		check_recs(cpp_recs, rust_recs, "connected broadcast recs");
	}
	cnc_ipxconn_stub_reset();
}

void case_listening() {
	// Not listening: stop answers false without touching IPX.
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_reset_class_state();
	configure_both(0x4321, 0, 0, 64);
	{
		int cpp_ret = IPXConnClass::Stop_Listening();
		Recs cpp_recs = read_recs();
		cnc_ipxconn_stub_reset();
		int rust_ret = cnc_ipxconn_stop_listening();
		Recs rust_recs = read_recs();
		check_int(cpp_ret, rust_ret, "stop idle return");
		check_recs(cpp_recs, rust_recs, "stop idle recs");
	}

	// The shipped socket-already-open error: close, retry, then listen.
	cnc_ipxconn_stub_reset();
	configure_both(0x4321, 0, 0, 64);
	{
		cnc_ipxconn_set_open_socket_results(0x00ff, 0);
		cnc_ipxconn_set_start_listening_result(1);
		int cpp_ret = IPXConnClass::Start_Listening();
		Recs cpp_recs = read_recs();
		check_int(cpp_ret, 1, "start retried return");
		check_int(IPXConnClass::SocketOpen, 1, "start retried socket open");
		check_int(IPXConnClass::Listening, 1, "start retried listening");
		IPXConnClass::Stop_Listening();

		cnc_ipxconn_stub_reset();
		cnc_ipxconn_reset_class_state();
		configure_both(0x4321, 0, 0, 64);
		cnc_ipxconn_set_open_socket_results(0x00ff, 0);
		cnc_ipxconn_set_start_listening_result(1);
		int rust_ret = cnc_ipxconn_start_listening_static();
		Recs rust_recs = read_recs();
		check_int(rust_ret, 1, "start retried rust return");
		check_int(cnc_ipxconn_socket_open(), 1, "start retried rust open");
		check_int(cnc_ipxconn_listening(), 1, "start retried rust listening");
		check_recs(cpp_recs, rust_recs, "start retried recs");
		cnc_ipxconn_stop_listening();
	}

	// Only the retried socket error fails the open; a failed listen then
	// answers false and leaves the socket open (Tiberian Dawn does not close
	// it, unlike Red Alert).
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_reset_class_state();
	configure_both(0x4321, 0, 0, 64);
	{
		cnc_ipxconn_set_open_socket_results(0x00ff, 0x00ff);
		cnc_ipxconn_set_start_listening_result(0);
		int cpp_ret = IPXConnClass::Start_Listening();
		Recs cpp_recs = read_recs();
		check_int(cpp_ret, 0, "failed listen cpp return");
		check_int(IPXConnClass::SocketOpen, 0, "failed listen cpp open");

		cnc_ipxconn_stub_reset();
		cnc_ipxconn_reset_class_state();
		configure_both(0x4321, 0, 0, 64);
		cnc_ipxconn_set_open_socket_results(0x00ff, 0x00ff);
		cnc_ipxconn_set_start_listening_result(0);
		int rust_ret = cnc_ipxconn_start_listening_static();
		Recs rust_recs = read_recs();
		check_int(rust_ret, 0, "failed listen rust return");
		check_int(cnc_ipxconn_socket_open(), 0, "failed listen rust open");
		check_recs(cpp_recs, rust_recs, "failed listen recs");
	}

	// A non-socket-error answer falls through to success (`:263-268`).
	cnc_ipxconn_stub_reset();
	cnc_ipxconn_reset_class_state();
	configure_both(0x4321, 0, 0, 64);
	{
		cnc_ipxconn_set_open_socket_results(7, 7);
		cnc_ipxconn_set_start_listening_result(1);
		int cpp_ret = IPXConnClass::Start_Listening();
		Recs cpp_recs = read_recs();
		check_int(cpp_ret, 1, "odd open cpp return");
		check_int(IPXConnClass::SocketOpen, 1, "odd open cpp open");

		cnc_ipxconn_stub_reset();
		cnc_ipxconn_reset_class_state();
		configure_both(0x4321, 0, 0, 64);
		cnc_ipxconn_set_open_socket_results(7, 7);
		cnc_ipxconn_set_start_listening_result(1);
		int rust_ret = cnc_ipxconn_start_listening_static();
		Recs rust_recs = read_recs();
		check_int(rust_ret, 1, "odd open rust return");
		check_int(cnc_ipxconn_socket_open(), 1, "odd open rust open");
		check_recs(cpp_recs, rust_recs, "odd open recs");
	}
}

} // namespace

int main() {
	case_ctor_unconfigured();
	case_configure();
	case_precompute();
	case_send();
	case_broadcast();
	case_listening();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
