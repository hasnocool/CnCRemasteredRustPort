// Differential test: IPXGlobalConnClass from REDALERT/IPXGCONN.CPP vs the
// cpp2rust translation (`cnc_ipxgconn`).
//
// The unit is the multi-system IPX connection: the constructor's packet sizing,
// `Send_Packet`/`Receive_Packet`/`Get_Packet`, the address-embedded `Send`, the
// resend-detecting `Receive_Packet`, the ACK-marking path, the queue-servicing
// `Service_Receive_Queue`, and `Set_Bridge`. Both halves compile the same
// extraction (`cpp/extracted/ipxgconn`), whose `ipxgconnstub.h` spells
// `IPXAddressClass`, the reduced `CommBufferClass`/`ConnectionClass` chain, the
// two `TcpipManagerClass` members and the IPX runtime. The stub ABI is the Rust
// crate's, so the C++ half reads the same scripted answers the Rust half does;
// each half is re-armed and its records compared.
//
// Red Alert's global header is `CommHeaderType` + `ProductID` (12 bytes with
// tail padding); the sender's address travels in the queue entry's extra
// buffer, not in the packet.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/ipxgconn -Icpp/win32shim \
//     cpp/harness/ipxgconn_diff.cpp cpp/extracted/ipxgconn/ipxconn.cpp \
//     cpp/extracted/ipxgconn/ipxgconn.cpp \
//     cpp/extracted/ipxgconn/ipxgconnstub.cpp \
//     rust/target/release/libcnc_ipxgconn.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ipxgconn_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>

#define protected public
#define private public
#include "ipxgconn.h"
#undef private
#undef protected

extern "C" {
void *cnc_ipxgconn_create(int numsend, int numreceive, int maxlen,
                          unsigned short product_id);
void cnc_ipxgconn_destroy(void *handle);
unsigned short cnc_ipxgconn_product_id(void const *handle);
int cnc_ipxgconn_is_bridge(void const *handle);
int cnc_ipxgconn_bridge_net_byte(void const *handle, int index);
int cnc_ipxgconn_bridge_node_byte(void const *handle, int index);
unsigned short cnc_ipxgconn_magic_num(void const *handle);
int cnc_ipxgconn_max_packet_len(void const *handle);
unsigned int cnc_ipxgconn_send_total(void const *handle);
int cnc_ipxgconn_num_send(void const *handle);
int cnc_ipxgconn_num_receive(void const *handle);
int cnc_ipxgconn_send_entry_byte(void const *handle, int index, int offset);
int cnc_ipxgconn_receive_entry_byte(void const *handle, int index, int offset);
int cnc_ipxgconn_send_entry_extra_byte(void const *handle, int index, int offset);
int cnc_ipxgconn_receive_entry_extra_byte(void const *handle, int index, int offset);
int cnc_ipxgconn_send_entry_is_ack(void const *handle, int index);
int cnc_ipxgconn_receive_entry_is_read(void const *handle, int index);
int cnc_ipxgconn_receive_entry_is_ack(void const *handle, int index);
int cnc_ipxgconn_send_packet_public(void *handle, unsigned char *buf, int length,
                                    unsigned char const *net,
                                    unsigned char const *node, int ack_req);
int cnc_ipxgconn_receive_packet(void *handle, unsigned char *buf, int length,
                                unsigned char const *net,
                                unsigned char const *node);
int cnc_ipxgconn_get_packet(void *handle, unsigned char *buf, int length,
                            int *out_len, unsigned char *out_net,
                            unsigned char *out_node, unsigned short *out_product);
int cnc_ipxgconn_send(void *handle, unsigned char *buf, int length,
                      unsigned char const *net, unsigned char const *node);
int cnc_ipxgconn_service_receive_queue(void *handle);
void cnc_ipxgconn_set_bridge(void *handle, unsigned char const *bridge);
void cnc_ipxgconn_configure(unsigned short socket, int conn_num,
                            int handler_rm_ptr, int maxpacketlen);
int cnc_ipxgconn_configured();
unsigned short cnc_ipxgconn_socket();
int cnc_ipxgconn_connection_num();
int cnc_ipxgconn_handler();
int cnc_ipxgconn_packet_len();
void cnc_ipxgconn_reset_class_state();

void cnc_ipxgconn_set_winsock_connected(int value);
int cnc_ipxgconn_winsock_writes();
int cnc_ipxgconn_winsock_write_len();
int cnc_ipxgconn_winsock_write_byte(int index);
void cnc_ipxgconn_set_open_socket_results(int first, int after);
int cnc_ipxgconn_open_socket_calls();
int cnc_ipxgconn_open_socket_last();
int cnc_ipxgconn_close_socket_calls();
int cnc_ipxgconn_close_socket_last();
void cnc_ipxgconn_set_local_target(int result, unsigned char const *bridge);
int cnc_ipxgconn_local_target_calls();
int cnc_ipxgconn_local_target_socket();
void cnc_ipxgconn_set_send_result(int value);
int cnc_ipxgconn_send_calls();
int cnc_ipxgconn_send_len();
int cnc_ipxgconn_send_byte(int index);
int cnc_ipxgconn_send_dest_byte(int index);
int cnc_ipxgconn_send_net_byte(int index);
int cnc_ipxgconn_send_node_byte(int index);
void cnc_ipxgconn_set_broadcast_result(int value);
int cnc_ipxgconn_broadcast_calls();
int cnc_ipxgconn_broadcast_len();
int cnc_ipxgconn_broadcast_byte(int index);
void cnc_ipxgconn_set_start_listening_result(int value);
int cnc_ipxgconn_shut_down_calls();
void cnc_ipxgconn_stub_reset();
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

int const HEADER_LEN = (int)sizeof(GlobalHeaderType);

// The two padding runs `CommHeaderType` and `GlobalHeaderType` carry: the
// shipped writer never stores them, so the two allocators differ there.
bool is_padding(int offset) {
	return offset == 3 || offset == 10 || offset == 11;
}

struct Snapshot {
	int product_id, is_bridge, magic_num, max_packet_len;
	unsigned int send_total;
	int num_send, num_receive;
	int bridge_net[4];
	int bridge_node[6];
};

Snapshot read_cpp(IPXGlobalConnClass &conn) {
	Snapshot s;
	s.product_id = conn.ProductID;
	s.is_bridge = conn.IsBridge;
	s.magic_num = conn.MagicNum;
	s.max_packet_len = conn.MaxPacketLen;
	s.send_total = (unsigned int)conn.Queue->Send_Total();
	s.num_send = conn.Queue->Num_Send();
	s.num_receive = conn.Queue->Num_Receive();
	for (int i = 0; i < 4; i++) {
		s.bridge_net[i] = conn.BridgeNet[i];
	}
	for (int i = 0; i < 6; i++) {
		s.bridge_node[i] = conn.BridgeNode[i];
	}
	return s;
}

Snapshot read_rust(void *handle) {
	Snapshot s;
	s.product_id = cnc_ipxgconn_product_id(handle);
	s.is_bridge = cnc_ipxgconn_is_bridge(handle);
	s.magic_num = cnc_ipxgconn_magic_num(handle);
	s.max_packet_len = cnc_ipxgconn_max_packet_len(handle);
	s.send_total = cnc_ipxgconn_send_total(handle);
	s.num_send = cnc_ipxgconn_num_send(handle);
	s.num_receive = cnc_ipxgconn_num_receive(handle);
	for (int i = 0; i < 4; i++) {
		s.bridge_net[i] = cnc_ipxgconn_bridge_net_byte(handle, i);
	}
	for (int i = 0; i < 6; i++) {
		s.bridge_node[i] = cnc_ipxgconn_bridge_node_byte(handle, i);
	}
	return s;
}

void check_snapshot(Snapshot const &cpp, Snapshot const &rust, char const *what) {
	check_int(cpp.product_id, rust.product_id, what);
	check_int(cpp.is_bridge, rust.is_bridge, what);
	check_int(cpp.magic_num, rust.magic_num, what);
	check_int(cpp.max_packet_len, rust.max_packet_len, what);
	check_int((int)cpp.send_total, (int)rust.send_total, what);
	check_int(cpp.num_send, rust.num_send, what);
	check_int(cpp.num_receive, rust.num_receive, what);
}

void check_bridge(Snapshot const &cpp, Snapshot const &rust, char const *what) {
	for (int i = 0; i < 4; i++) {
		check_int(cpp.bridge_net[i], rust.bridge_net[i], what);
	}
	for (int i = 0; i < 6; i++) {
		check_int(cpp.bridge_node[i], rust.bridge_node[i], what);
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
	int send_bytes[32], bc_bytes[32], write_bytes[32];
};

Recs read_recs() {
	Recs r;
	r.open_calls = (int)cnc_ipxgconn_open_socket_calls();
	r.open_last = cnc_ipxgconn_open_socket_last();
	r.close_calls = (int)cnc_ipxgconn_close_socket_calls();
	r.close_last = cnc_ipxgconn_close_socket_last();
	r.target_calls = (int)cnc_ipxgconn_local_target_calls();
	r.target_socket = cnc_ipxgconn_local_target_socket();
	r.send_calls = (int)cnc_ipxgconn_send_calls();
	r.send_len = cnc_ipxgconn_send_len();
	r.bc_calls = (int)cnc_ipxgconn_broadcast_calls();
	r.bc_len = cnc_ipxgconn_broadcast_len();
	r.writes = (int)cnc_ipxgconn_winsock_writes();
	r.write_len = cnc_ipxgconn_winsock_write_len();
	r.shut_downs = (int)cnc_ipxgconn_shut_down_calls();
	for (int i = 0; i < 6; i++) {
		r.send_dest[i] = cnc_ipxgconn_send_dest_byte(i);
		r.send_node[i] = cnc_ipxgconn_send_node_byte(i);
	}
	for (int i = 0; i < 4; i++) {
		r.send_net[i] = cnc_ipxgconn_send_net_byte(i);
	}
	for (int i = 0; i < 32; i++) {
		r.send_bytes[i] = cnc_ipxgconn_send_byte(i);
		r.bc_bytes[i] = cnc_ipxgconn_broadcast_byte(i);
		r.write_bytes[i] = cnc_ipxgconn_winsock_write_byte(i);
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
	for (int i = 0; i < 32; i++) {
		check_int(cpp.send_bytes[i], rust.send_bytes[i], what);
		check_int(cpp.bc_bytes[i], rust.bc_bytes[i], what);
		check_int(cpp.write_bytes[i], rust.write_bytes[i], what);
	}
}

void reset_cpp_class_state() {
	IPXConnClass::Socket = 0;
	IPXConnClass::ConnectionNum = 0;
	IPXConnClass::PacketLen = 0;
	IPXConnClass::ListenECB = NULL;
	IPXConnClass::ListenHeader = NULL;
	IPXConnClass::ListenBuf = NULL;
	IPXConnClass::SendECB = NULL;
	IPXConnClass::SendHeader = NULL;
	IPXConnClass::SendBuf = NULL;
	IPXConnClass::Handler = 0;
	IPXConnClass::Configured = 0;
	IPXConnClass::SocketOpen = 0;
	IPXConnClass::Listening = 0;
}

void configure_both(unsigned short socket, int conn_num, int handler, int maxlen) {
	cnc_ipxgconn_configure(socket, conn_num, handler, maxlen);
	IPXConnClass::Configure(socket, conn_num, NULL, NULL, NULL, NULL, NULL, NULL,
	                        handler, maxlen);
}

GlobalHeaderType make_header(unsigned short magic, unsigned char code,
                             uint32_t id, unsigned short product) {
	GlobalHeaderType packet;
	std::memset(&packet, 0, sizeof(packet));
	packet.Header.MagicNumber = magic;
	packet.Header.Code = code;
	packet.Header.PacketID = id;
	packet.ProductID = product;
	return packet;
}

void set_address(IPXAddressClass &address, unsigned char const *net,
                 unsigned char const *node) {
	std::memcpy(address.NetworkNumber, net, 4);
	std::memcpy(address.NodeAddress, node, 6);
}

void compare_send_entry(IPXGlobalConnClass &cpp, void *rust, char const *what) {
	for (int i = 0; i < HEADER_LEN; i++) {
		if (is_padding(i)) {
			continue;
		}
		check_int((unsigned char)cpp.Queue->Get_Send(0)->Buffer[i],
		          cnc_ipxgconn_send_entry_byte(rust, 0, i), what);
	}
	for (int i = 0; i < 10; i++) {
		check_int((unsigned char)cpp.Queue->Get_Send(0)->ExtraBuffer[i],
		          cnc_ipxgconn_send_entry_extra_byte(rust, 0, i), what);
	}
}

void compare_receive_entry(IPXGlobalConnClass &cpp, void *rust, char const *what) {
	for (int i = 0; i < HEADER_LEN; i++) {
		if (is_padding(i)) {
			continue;
		}
		check_int((unsigned char)cpp.Queue->Get_Receive(0)->Buffer[i],
		          cnc_ipxgconn_receive_entry_byte(rust, 0, i), what);
	}
	for (int i = 0; i < 10; i++) {
		check_int((unsigned char)cpp.Queue->Get_Receive(0)->ExtraBuffer[i],
		          cnc_ipxgconn_receive_entry_extra_byte(rust, 0, i), what);
	}
}

void case_constructor() {
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, IPXGlobalConnClass::COMMAND_AND_CONQUER);
		void *rust = cnc_ipxgconn_create(4, 4, 64,
		                                 IPXGlobalConnClass::COMMAND_AND_CONQUER);
		check_snapshot(read_cpp(cpp), read_rust(rust), "ctor");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_send_packet() {
	unsigned char net[4] = {1, 2, 3, 4};
	unsigned char node[6] = {5, 6, 7, 8, 9, 10};
	unsigned char body[5] = {'h', 'e', 'l', 'l', 'o'};
	IPXAddressClass target;
	set_address(target, net, node);

	// Addressed, ACK-requested.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Send_Packet(body, 5, &target, 1);
		Snapshot cpp_state = read_cpp(cpp);

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_send_packet_public(rust, body, 5, net, node, 1);
		check_int(cpp_ret, rust_ret, "send packet return");
		check_snapshot(cpp_state, read_rust(rust), "send packet state");
		compare_send_entry(cpp, rust, "send packet bytes");
		cnc_ipxgconn_destroy(rust);
	}

	// No address: the shipped broadcast default in the extra buffer, and no
	// ACK even when asked.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Send_Packet(body, 5, NULL, 1);
		Snapshot cpp_state = read_cpp(cpp);

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_send_packet_public(rust, body, 5, NULL, NULL, 1);
		check_int(cpp_ret, rust_ret, "send packet null return");
		check_snapshot(cpp_state, read_rust(rust), "send packet null state");
		compare_send_entry(cpp, rust, "send packet null bytes");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_receive_packet() {
	unsigned char sender_net[4] = {9, 8, 7, 6};
	unsigned char sender_node[6] = {1, 2, 3, 4, 5, 6};
	IPXAddressClass sender;
	set_address(sender, sender_net, sender_node);

	// DATA_NOACK queues; no ACK is sent.
	{
		GlobalHeaderType packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM,
		                                      1, 7, 0xaa01);
		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Receive_Packet(&packet, sizeof(packet), &sender);
		Snapshot cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&packet, sizeof(packet), sender_net, sender_node);
		check_int(cpp_ret, rust_ret, "receive noack return");
		check_snapshot(cpp_state, read_rust(rust), "receive noack state");
		check_recs(cpp_recs, read_recs(), "receive noack recs");
		compare_receive_entry(cpp, rust, "receive noack bytes");
		cnc_ipxgconn_destroy(rust);
	}

	// DATA_ACK queues and immediately sends the ACK; a duplicate is not
	// queued again but is acknowledged again.
	{
		GlobalHeaderType packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM,
		                                      0, 0x11223344, 0xaa01);
		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Receive_Packet(&packet, sizeof(packet), &sender);
		int cpp_ret2 = cpp.Receive_Packet(&packet, sizeof(packet), &sender);
		Snapshot cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&packet, sizeof(packet), sender_net, sender_node);
		int rust_ret2 = cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&packet, sizeof(packet), sender_net, sender_node);
		check_int(cpp_ret, rust_ret, "receive ack return");
		check_int(cpp_ret2, rust_ret2, "receive ack duplicate return");
		check_snapshot(cpp_state, read_rust(rust), "receive ack state");
		check_recs(cpp_recs, read_recs(), "receive ack recs");
		compare_receive_entry(cpp, rust, "receive ack bytes");
		cnc_ipxgconn_destroy(rust);
	}

	// A foreign magic number is rejected.
	{
		GlobalHeaderType packet = make_header(0x9999, 0, 7, 0xaa01);
		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Receive_Packet(&packet, sizeof(packet), &sender);
		Snapshot cpp_state = read_cpp(cpp);

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&packet, sizeof(packet), sender_net, sender_node);
		check_int(cpp_ret, rust_ret, "bad magic return");
		check_snapshot(cpp_state, read_rust(rust), "bad magic state");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_ack() {
	unsigned char net[4] = {1, 2, 3, 4};
	unsigned char node[6] = {5, 6, 7, 8, 9, 10};
	unsigned char body[4] = {'d', 'a', 't', 'a'};
	IPXAddressClass target;
	set_address(target, net, node);
	unsigned char sender_net[4] = {9, 9, 9, 9};
	unsigned char sender_node[6] = {8, 8, 8, 8, 8, 8};
	IPXAddressClass sender;
	set_address(sender, sender_net, sender_node);
	GlobalHeaderType ack = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM, 2, 0,
	                                   0xaa01);

	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Send_Packet(body, 4, &target, 1);
		int cpp_ret = cpp.Receive_Packet(&ack, sizeof(ack), &sender);
		Snapshot cpp_state = read_cpp(cpp);
		int cpp_ack = cpp.Queue->Get_Send(0)->IsACK;

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_send_packet_public(rust, body, 4, net, node, 1);
		int rust_ret = cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&ack, sizeof(ack), sender_net, sender_node);
		check_int(cpp_ret, rust_ret, "ack return");
		check_snapshot(cpp_state, read_rust(rust), "ack state");
		check_int(cpp_ack, cnc_ipxgconn_send_entry_is_ack(rust, 0), "ack flag");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_get_packet() {
	unsigned char sender_net[4] = {1, 2, 3, 4};
	unsigned char sender_node[6] = {5, 6, 7, 8, 9, 10};
	IPXAddressClass sender;
	set_address(sender, sender_net, sender_node);
	GlobalHeaderType packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM, 1,
	                                      3, 0xaa01);

	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Receive_Packet(&packet, sizeof(packet), &sender);
		char buf[64];
		int len = -1;
		IPXAddressClass address;
		unsigned short product = 0;
		int cpp_ret = cpp.Get_Packet(buf, &len, &address, &product);
		Snapshot cpp_state = read_cpp(cpp);

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&packet, sizeof(packet), sender_net, sender_node);
		unsigned char out[64];
		int rust_len = -1;
		unsigned char out_net[4] = {0};
		unsigned char out_node[6] = {0};
		unsigned short rust_product = 0;
		int rust_ret = cnc_ipxgconn_get_packet(
		    rust, out, 64, &rust_len, out_net, out_node, &rust_product);
		check_int(cpp_ret, rust_ret, "get packet return");
		check_int(len, rust_len, "get packet len");
		check_int((int)product, (int)rust_product, "get packet product");
		for (int i = 0; i < 4; i++) {
			check_int((unsigned char)address.NetworkNumber[i], out_net[i],
			          "get packet net");
		}
		for (int i = 0; i < 6; i++) {
			check_int((unsigned char)address.NodeAddress[i], out_node[i],
			          "get packet node");
		}
		check_snapshot(cpp_state, read_rust(rust), "get packet state");
		check_int(cpp.Queue->Get_Receive(0)->IsRead,
		          cnc_ipxgconn_receive_entry_is_read(rust, 0), "get packet read");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_send() {
	unsigned char net[4] = {1, 2, 3, 4};
	unsigned char node[6] = {5, 6, 7, 8, 9, 10};
	IPXAddressClass target;
	set_address(target, net, node);
	IPXAddressClass broadcast;
	GlobalHeaderType packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM, 0,
	                                      0, 0xaa01);
	GlobalHeaderType bc_packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM,
	                                         1, 0, 0xaa01);

	// Unicast.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	cnc_ipxgconn_set_send_result(1);
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Send((char *)&packet, sizeof(packet), &target,
		                       sizeof(IPXAddressClass));
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		cnc_ipxgconn_set_send_result(1);
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_send(rust, (unsigned char *)&packet,
		                                 sizeof(packet), net, node);
		check_int(cpp_ret, rust_ret, "send return");
		check_recs(cpp_recs, read_recs(), "send recs");
		cnc_ipxgconn_destroy(rust);
	}

	// Broadcast.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	cnc_ipxgconn_set_broadcast_result(1);
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Send((char *)&bc_packet, sizeof(bc_packet), &broadcast,
		                       sizeof(IPXAddressClass));
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		cnc_ipxgconn_set_broadcast_result(1);
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_send(rust, (unsigned char *)&bc_packet,
		                                 sizeof(bc_packet),
		                                 (unsigned char const *)"\xff\xff\xff\xff",
		                                 (unsigned char const *)"\xff\xff\xff\xff\xff\xff");
		check_int(cpp_ret, rust_ret, "broadcast send return");
		check_recs(cpp_recs, read_recs(), "broadcast send recs");
		cnc_ipxgconn_destroy(rust);
	}

	// Connected: Winsock's Write.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	cnc_ipxgconn_set_winsock_connected(1);
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Send((char *)&packet, sizeof(packet), &target,
		                       sizeof(IPXAddressClass));
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		cnc_ipxgconn_set_winsock_connected(1);
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_send(rust, (unsigned char *)&packet,
		                                 sizeof(packet), net, node);
		check_int(cpp_ret, rust_ret, "connected send return");
		check_recs(cpp_recs, read_recs(), "connected send recs");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_bridge() {
	unsigned char net[4] = {1, 2, 3, 4};
	unsigned char node[6] = {5, 6, 7, 8, 9, 10};
	unsigned char bridge_bytes[6] = {0xde, 0xad, 0xbe, 0xef, 0x00, 0x01};
	IPXAddressClass target;
	set_address(target, net, node);
	GlobalHeaderType packet = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM, 0,
	                                      0, 0xaa01);

	// Configured, lookup succeeds: the bridge node is the destination.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	configure_both(0x4321, 0, 0, 64);
	cnc_ipxgconn_set_local_target(0, bridge_bytes);
	cnc_ipxgconn_set_send_result(1);
	{
		NetNumType bridge = {1, 2, 3, 4};
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Set_Bridge(bridge);
		Snapshot cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();
		int cpp_ret = cpp.Send((char *)&packet, sizeof(packet), &target,
		                       sizeof(IPXAddressClass));
		Recs cpp_send = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		configure_both(0x4321, 0, 0, 64);
		cnc_ipxgconn_set_local_target(0, bridge_bytes);
		cnc_ipxgconn_set_send_result(1);
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_set_bridge(rust, bridge);
		Snapshot rust_state = read_rust(rust);
		check_snapshot(cpp_state, rust_state, "bridge state");
		check_bridge(cpp_state, rust_state, "bridge state");
		check_recs(cpp_recs, read_recs(), "bridge recs");
		int rust_ret = cnc_ipxgconn_send(rust, (unsigned char *)&packet,
		                                 sizeof(packet), net, node);
		check_int(cpp_ret, rust_ret, "bridge send return");
		check_recs(cpp_send, read_recs(), "bridge send recs");
		cnc_ipxgconn_destroy(rust);
	}

	// Configured, lookup fails: the bridge flag clears.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	configure_both(0x4321, 0, 0, 64);
	{
		unsigned char none[6] = {0, 0, 0, 0, 0, 0};
		cnc_ipxgconn_set_local_target(1, none);
		NetNumType bridge = {1, 2, 3, 4};
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Set_Bridge(bridge);
		Snapshot cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		configure_both(0x4321, 0, 0, 64);
		cnc_ipxgconn_set_local_target(1, none);
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_set_bridge(rust, bridge);
		Snapshot rust_state = read_rust(rust);
		check_snapshot(cpp_state, rust_state, "failed bridge state");
		check_bridge(cpp_state, rust_state, "failed bridge state");
		check_recs(cpp_recs, read_recs(), "failed bridge recs");
		cnc_ipxgconn_destroy(rust);
	}

	// Unconfigured: no copy and no IPX call.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		NetNumType bridge = {1, 2, 3, 4};
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Set_Bridge(bridge);
		Snapshot cpp_state = read_cpp(cpp);
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_set_bridge(rust, bridge);
		check_snapshot(cpp_state, read_rust(rust), "unconfigured bridge state");
		check_recs(cpp_recs, read_recs(), "unconfigured bridge recs");
		cnc_ipxgconn_destroy(rust);
	}
}

void case_service() {
	unsigned char sender_net[4] = {1, 2, 3, 4};
	unsigned char sender_node[6] = {5, 6, 7, 8, 9, 10};
	IPXAddressClass sender;
	set_address(sender, sender_net, sender_node);
	GlobalHeaderType data = make_header(IPXGlobalConnClass::GLOBAL_MAGICNUM, 1,
	                                    0x11223344, 0xaa01);

	// Empty.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		int cpp_ret = cpp.Service_Receive_Queue();
		Recs cpp_recs = read_recs();

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		int rust_ret = cnc_ipxgconn_service_receive_queue(rust);
		check_int(cpp_ret, rust_ret, "service empty return");
		check_recs(cpp_recs, read_recs(), "service empty recs");
		cnc_ipxgconn_destroy(rust);
	}

	// Read + another packet behind: the head is removed.
	cnc_ipxgconn_stub_reset();
	cnc_ipxgconn_reset_class_state();
	reset_cpp_class_state();
	{
		IPXGlobalConnClass cpp(4, 4, 64, 0xaa01);
		cpp.Receive_Packet(&data, sizeof(data), &sender);
		cpp.Receive_Packet(&data, sizeof(data), &sender);
		char out[32];
		int len = 0;
		IPXAddressClass address;
		unsigned short product = 0;
		cpp.Get_Packet(out, &len, &address, &product);
		int cpp_ret = cpp.Service_Receive_Queue();
		Snapshot cpp_state = read_cpp(cpp);

		cnc_ipxgconn_stub_reset();
		cnc_ipxgconn_reset_class_state();
		reset_cpp_class_state();
		void *rust = cnc_ipxgconn_create(4, 4, 64, 0xaa01);
		cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&data, sizeof(data), sender_net, sender_node);
		cnc_ipxgconn_receive_packet(
		    rust, (unsigned char *)&data, sizeof(data), sender_net, sender_node);
		unsigned char out2[32];
		int rust_len = 0;
		unsigned char out_net[4];
		unsigned char out_node[6];
		unsigned short rust_product = 0;
		cnc_ipxgconn_get_packet(rust, out2, 32, &rust_len, out_net, out_node,
		                        &rust_product);
		int rust_ret = cnc_ipxgconn_service_receive_queue(rust);
		check_int(cpp_ret, rust_ret, "service unqueue return");
		check_snapshot(cpp_state, read_rust(rust), "service unqueue state");
		cnc_ipxgconn_destroy(rust);
	}
}

} // namespace

int main() {
	case_constructor();
	case_send_packet();
	case_receive_packet();
	case_ack();
	case_get_packet();
	case_send();
	case_bridge();
	case_service();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
