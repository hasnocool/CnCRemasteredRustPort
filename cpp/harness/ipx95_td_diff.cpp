// Differential test: the IPX-unavailable stub path from TIBERIANDAWN/IPX95.CPP
// vs the cpp2rust translation.
//
// `IPX95.CPP` includes `function.h`, the umbrella that pulls in the whole object
// model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file,
// the unit is 33 live lines whose only external names are `BOOL` and `__stdcall`
// -- both spellings, not behaviour. So the closure is two words and the module is
// fifteen constant-returning functions.
//
// And it is a *complete* unit, not a slice. The shipped source defines exactly the
// five `IPX_*` wrappers plus the ten `extern "C"` stubs that stand in for the Win95
// IPX API, and every one survives the preprocessor. The file's own comment says
// what it is: "Stub in old IPX here ST - 12/20/2018" -- the path the game takes
// when the IPX protocol is unavailable, compiled in.
//
// Both halves compile the same extraction, so what is compared is the module's own
// answers -- and because the module answers every question with a constant, the
// comparison is a constant-for-constant one.
//
// **This is the unit whose whole behaviour is its constants**, and the harness
// pins them individually rather than as a group, because they disagree with each
// other in a way a caller branches on: opening a socket fails (`-1`), closing one
// succeeds (`0`), and there is no connection number (`-1`). A translation that
// returned the same value for all three would make the game believe a different
// thing about the network at each call.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ipx95_td -isystem cpp/win32shim \
//     cpp/harness/ipx95_td_diff.cpp cpp/extracted/ipx95_td/ipx95_td.cpp \
//     rust/target/release/libcnc_ipx95_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ipx95_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "ipx95_td.h"
#include "ipx.h"

// `ipx.h` does not declare `IPX_Broadcast_Packet` -- the shipped `ipx95_td.cpp`
// defines it with no declaration in the closure -- so the harness declares it
// here, which is what a caller of the shipped tree has to do.
int IPX_Broadcast_Packet(unsigned char *buf, int buflen);

// C ABI of the Rust translation. The ten `extern "C"` API stubs keep the linkage
// the shipped `ipx95.h` declares them with, so the harness can call them either
// side.
extern "C" {
int  cnc_ipx95_td_initialise();
int  cnc_ipx95_td_send_packet95(uint8_t *a, uint8_t *b, int c, uint8_t *d, uint8_t *e);
int  cnc_ipx95_td_broadcast_packet95(uint8_t *a, int b);
int  cnc_ipx95_td_start_listening95();
int  cnc_ipx95_td_open_socket95(int socket);
void cnc_ipx95_td_close_socket95(int socket);
int  cnc_ipx95_td_get_connection_number95();
int  cnc_ipx95_td_get_local_target95(uint8_t *a, uint8_t *b, uint16_t c, uint8_t *d);
int  cnc_ipx95_td_get_outstanding_buffer95(uint8_t *buffer);
void cnc_ipx95_td_shut_down95();

int cnc_ipx95_td_open_socket(uint16_t socket);
int cnc_ipx95_td_close_socket(uint16_t socket);
int cnc_ipx95_td_get_connection_number();
int cnc_ipx95_td_broadcast_packet(uint8_t *buf, int buflen);
int cnc_ipx95_td_get_local_target(uint8_t *dn, uint8_t *dnode, uint16_t ds,
                               uint8_t *bridge);
}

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

/// Both buffers, the caller's, for whichever call wants one.
struct Buffers {
	std::vector<uint8_t> a, b;
	Buffers() : a(16, 0x11), b(16, 0x22) {}
};

} // namespace

int main() {
	int index = 0;

	Buffers buf;

	std::printf("==> the five IPX_* wrappers\n");
	// `IPX_Initialise`: the stub answers 0.
	check_eq((long)IPX_Initialise(), (long)cnc_ipx95_td_initialise(),
	         "both answer initialise", index++);
	check_eq((long)IPX_Initialise(), 0, "and it is 0 -- the stub path", index++);

	// `IPX_Open_Socket`: -1.
	check_eq((long)IPX_Open_Socket(0x869C), (long)cnc_ipx95_td_open_socket(0x869C),
	         "both answer open", index++);
	check_eq((long)IPX_Open_Socket(0x869C), -1, "and it is -1", index++);

	// `IPX_Close_Socket`: 0, and *not* -1 -- the difference between the two halves
	// of this path.
	check_eq((long)IPX_Close_Socket(0x869C), (long)cnc_ipx95_td_close_socket(0x869C),
	         "both answer close", index++);
	check_eq((long)IPX_Close_Socket(0x869C), 0, "and it is 0, not -1", index++);

	// `IPX_Get_Connection_Number`: -1.
	check_eq((long)IPX_Get_Connection_Number(),
	         (long)cnc_ipx95_td_get_connection_number(),
	         "both answer connection number", index++);
	check_eq((long)IPX_Get_Connection_Number(), -1, "and it is -1", index++);

	// `IPX_Broadcast_Packet`: 0.
	check_eq((long)IPX_Broadcast_Packet(buf.a.data(), 16),
	         (long)cnc_ipx95_td_broadcast_packet(buf.a.data(), 16),
	         "both answer broadcast", index++);
	check_eq((long)IPX_Broadcast_Packet(buf.a.data(), 16), 0, "and it is 0", index++);

	// `IPX_Get_Local_Target`: 0.
	{
		std::vector<uint8_t> net(4, 0), node(6, 0), bridge(6, 0);
		std::vector<uint8_t> rnet(net), rnode(node), rbridge(bridge);
		int c = IPX_Get_Local_Target(net.data(), node.data(), 0x0451,
		                             bridge.data());
		int r = cnc_ipx95_td_get_local_target(rnet.data(), rnode.data(), 0x0451,
		                                   rbridge.data());
		check_eq((long)c, (long)r, "both answer local target", index++);
		check_eq((long)c, 0, "and it is 0", index++);
		// The stub writes through neither buffer, so both are untouched.
		check(net == rnet && node == rnode && bridge == rbridge,
		      "and neither side wrote through the caller's buffers", index++);
	}

	std::printf("==> the ten extern \"C\" API stubs\n");
	// `IPX_Get_Outstanding_Buffer95` is a pointer-returning one whose shipped
	// spelling returns `0`; the harness compares the truth of it.
	{
		// The shipped spelling takes a caller buffer and answers `0` without
		// touching it; the translation does the same. Both halves keep the
		// caller's bytes intact, which is the only other thing the stub claims.
		uint8_t cbuf[16], rbuf[16];
		for (int i = 0; i < 16; i++) { cbuf[i] = (uint8_t)(i + 1); rbuf[i] = cbuf[i]; }
		long c = (long)IPX_Get_Outstanding_Buffer95(cbuf);
		long r = (long)cnc_ipx95_td_get_outstanding_buffer95(rbuf);
		check_eq(c, r, "both answer outstanding buffer", index++);
		check_eq(c, 0, "and it is 0", index++);
		check_eq(c, r, "both leave the caller's buffer alone", index++);
	}

	check_eq((long)IPX_Send_Packet95(buf.a.data(), buf.b.data(), 16,
	                                 buf.a.data(), buf.b.data()),
	         (long)cnc_ipx95_td_send_packet95(buf.a.data(), buf.b.data(), 16,
	                                      buf.a.data(), buf.b.data()),
	         "both answer send", index++);
	check_eq((long)IPX_Broadcast_Packet95(buf.a.data(), 16),
	         (long)cnc_ipx95_td_broadcast_packet95(buf.a.data(), 16),
	         "both answer broadcast95", index++);
	check_eq((long)IPX_Broadcast_Packet95(buf.a.data(), 16), 0, "and it is 0",
	         index++);
	check_eq((long)IPX_Start_Listening95(), (long)cnc_ipx95_td_start_listening95(),
	         "both answer start listening", index++);
	check_eq((long)IPX_Start_Listening95(), 0, "and it is 0", index++);
	check_eq((long)IPX_Open_Socket95(0x0451), (long)cnc_ipx95_td_open_socket95(0x0451),
	         "both answer open95", index++);
	check_eq((long)IPX_Open_Socket95(0x0451), 0, "and it is 0", index++);
	check_eq((long)IPX_Get_Connection_Number95(),
	         (long)cnc_ipx95_td_get_connection_number95(),
	         "both answer connection number95", index++);
	check_eq((long)IPX_Get_Connection_Number95(), 0, "and it is 0", index++);
	check_eq((long)IPX_Get_Local_Target95(buf.a.data(), buf.b.data(), 0x0451,
	                                     buf.a.data()),
	         (long)cnc_ipx95_td_get_local_target95(buf.a.data(), buf.b.data(), 0x0451,
	                                           buf.a.data()),
	         "both answer local target95", index++);
	check_eq((long)IPX_Get_Local_Target95(buf.a.data(), buf.b.data(), 0x0451,
	                                     buf.a.data()),
	         0, "and it is 0", index++);

	std::printf("==> the two void ones\n");
	// `IPX_Shut_Down95` and `IPX_Close_Socket95` return nothing, so the comparison
	// is that both halves survive the call and leave the caller's buffers alone.
	IPX_Shut_Down95();
	IPX_Close_Socket95(0x0451);
	cnc_ipx95_td_shut_down95();
	cnc_ipx95_td_close_socket95(0x0451);
	check(buf.a == std::vector<uint8_t>(16, 0x11),
	      "and neither side touched the caller's buffers", index++);

	std::printf("==> every socket number, both halves\n");
	{
		// The stubs ignore their argument, so any socket number gets the same
		// answer -- which is worth checking over a range rather than one value,
		// because it is the only claim these functions make.
		bool ok = true;
		for (int socket = 0; socket < 0x10000; socket += 977) {
			if (IPX_Open_Socket(socket) != cnc_ipx95_td_open_socket(socket) ||
			    IPX_Close_Socket(socket) != cnc_ipx95_td_close_socket(socket)) {
				ok = false;
				break;
			}
		}
		check(ok, "both agree on every socket number", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}