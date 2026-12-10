// Differential test: the six //PG network stubs from REDALERT/NETDLG.CPP
// vs the cpp2rust translation.
//
// `NETDLG.CPP` (7843 lines) includes `function.h`, the umbrella that pulls
// in the whole object model. Measured with `tools/measure_units.py
// --defines shipped`: 6 own live lines -- the `//PG` stub definitions at
// the top of the shipped file. `Destroy_Connection(int, int)` is empty and
// the other five -- `Process_Global_Packet`, `Client_Remote_Connect`,
// `Server_Remote_Connect`, `Init_Network`, `Remote_Connect` -- each
// `return false`. Everything from line 116 (`#if (0) //PG`) to EOF is
// compiled out of every build; the extraction keeps that body verbatim and
// neither half translates it, so what is compared is exactly the six stubs.
//
// `tools/prepare_netdlg.py` routes the umbrella at `netdlg.h` plus
// `netdlgstub.h`, whose forward declarations of `GlobalPacketType`
// (SESSION.H) and `IPXAddressClass` (IPXADDR.H) are the whole closure:
// both types reach the unit only as pointers that are never dereferenced.
//
// What is swept: all five predicates (C++ vs Rust, and pinned against the
// shipped `false`), `Process_Global_Packet` over null and non-null
// packet/address pointers (the stub ignores both arguments), and
// `Destroy_Connection` over a spread of (id, error) pairs on both sides
// (empty body both ways -- the parity surface is that both calls simply
// return).
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/netdlg -isystem cpp/win32shim \
//     cpp/harness/netdlg_diff.cpp cpp/extracted/netdlg/netdlg.cpp \
//     rust/target/release/libcnc_netdlg.a -lpthread -ldl -lm \
//     -o /tmp/cnc_netdlg_diff
#include <cstdio>

#include "netdlg.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_netdlg_process_global_packet(GlobalPacketType *packet,
                                     IPXAddressClass *address);
int cnc_netdlg_client_remote_connect(void);
int cnc_netdlg_server_remote_connect(void);
int cnc_netdlg_init_network(void);
int cnc_netdlg_remote_connect(void);
void cnc_netdlg_destroy_connection(int id, int error);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the five predicates answer false on both sides\n");
	{
		check_eq((long)Client_Remote_Connect(),
		         (long)cnc_netdlg_client_remote_connect(),
		         "Client_Remote_Connect agrees", index++);
		check_eq((long)Server_Remote_Connect(),
		         (long)cnc_netdlg_server_remote_connect(),
		         "Server_Remote_Connect agrees", index++);
		check_eq((long)Init_Network(), (long)cnc_netdlg_init_network(),
		         "Init_Network agrees", index++);
		check_eq((long)Remote_Connect(), (long)cnc_netdlg_remote_connect(),
		         "Remote_Connect agrees", index++);
		// Pinned directly, so a stub that grew a real connect attempt
		// shows up here rather than as a silent agreement.
		check(!Client_Remote_Connect(), "Client_Remote_Connect is false", index++);
		check(!Server_Remote_Connect(), "Server_Remote_Connect is false", index++);
		check(!Init_Network(), "Init_Network is false", index++);
		check(!Remote_Connect(), "Remote_Connect is false", index++);
		check_eq(0, cnc_netdlg_client_remote_connect(),
		         "and the Rust Client_Remote_Connect is 0", index++);
		check_eq(0, cnc_netdlg_server_remote_connect(),
		         "and the Rust Server_Remote_Connect is 0", index++);
		check_eq(0, cnc_netdlg_init_network(),
		         "and the Rust Init_Network is 0", index++);
		check_eq(0, cnc_netdlg_remote_connect(),
		         "and the Rust Remote_Connect is 0", index++);
	}

	std::printf("==> Process_Global_Packet ignores its arguments\n");
	{
		// The stub types are incomplete in the closure, so non-null
		// arguments are stack storage reinterpreted as the pointers --
		// all the stub ever does is ignore them.
		char packet_storage[64] = {};
		char address_storage[64] = {};
		GlobalPacketType *packet = reinterpret_cast<GlobalPacketType *>(packet_storage);
		IPXAddressClass *address = reinterpret_cast<IPXAddressClass *>(address_storage);
		GlobalPacketType *null_packet = nullptr;
		IPXAddressClass *null_address = nullptr;

		check_eq((long)Process_Global_Packet(null_packet, null_address),
		         (long)cnc_netdlg_process_global_packet(null_packet, null_address),
		         "null/null agrees", index++);
		check_eq((long)Process_Global_Packet(packet, address),
		         (long)cnc_netdlg_process_global_packet(packet, address),
		         "non-null/non-null agrees", index++);
		check_eq((long)Process_Global_Packet(packet, null_address),
		         (long)cnc_netdlg_process_global_packet(packet, null_address),
		         "non-null/null agrees", index++);
		check_eq((long)Process_Global_Packet(null_packet, address),
		         (long)cnc_netdlg_process_global_packet(null_packet, address),
		         "null/non-null agrees", index++);
		check(!Process_Global_Packet(packet, address),
		      "and the shipped answer is false", index++);
		check_eq(0, cnc_netdlg_process_global_packet(packet, address),
		         "and the Rust answer is 0", index++);
	}

	std::printf("==> Destroy_Connection is empty on both sides\n");
	{
		// No observable state on either side: the parity surface is that
		// both calls return, for every (id, error) pair, including the
		// extremes a connection id/error could plausibly carry.
		int const pairs[][2] = {
			{0, 0}, {1, 0}, {0, 1}, {-1, -1}, {2147483647, -2147483648},
		};
		for (auto &p : pairs) {
			Destroy_Connection(p[0], p[1]);
			cnc_netdlg_destroy_connection(p[0], p[1]);
			check(true, "both Destroy_Connection calls returned", index++);
		}
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAIL" : "PASS", checks, failures);
	return failures ? 1 : 0;
}
