// Differential harness for `REDALERT/CCTEN.CPP` -- the TEN connection-control
// unit, compiled out.
//
// The shipped build pins `TEN` to 0 (`REDALERT/DEFINES.H:186`), so the whole
// `#if(TEN)` unit compiles out and both sides are the nine fallbacks:
// `Init_TEN` answers 1 (`CCTEN.CPP:103-105`), `Shutdown_TEN` is empty
// (`:125-151`), `Connect_TEN` returns immediately (`:335-337`),
// `Destroy_TEN_Connection` self-assigns its two by-value parameters
// (`:423-427`), `Debug_Mono` and `Send_TEN_Win_Packet` are empty
// (`:446-462`, `:481-510`), `Send_TEN_Alliance` self-assigns its two by-value
// parameters (`:544-547`), and the last two senders are empty (`:567-571`,
// `:591-595`). The Rust side is `rust/cnc_ccten`.
//
// `-Wno-self-assign` silences the shipped fallbacks' deliberate
// `id = id; error = error;` / `whom = whom; ally = ally;` pairs.

#include "ccten.h"

#include <cstdint>
#include <cstdio>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
int cnc_ccten_init(void);
void cnc_ccten_shutdown(void);
void cnc_ccten_connect(void);
void cnc_ccten_destroy_connection(int id, int error);
void cnc_ccten_debug_mono(void);
void cnc_ccten_send_win_packet(void);
void cnc_ccten_send_alliance(char *whom, int ally);
void cnc_ccten_send_out_of_sync(void);
void cnc_ccten_send_packet_too_late(void);
int cnc_ccten_ten_macro(void);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long long expected, long long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL: %s: expected %lld, got %lld\n", what, expected,
		            actual);
	}
}

} // namespace

int main()
{
	// ==> the shipped macro
	std::printf("==> the shipped macro\n");
	check_eq(0, (int)TEN, "the C++ side compiles under the shipped TEN 0");
	check_eq(0, cnc_ccten_ten_macro(), "the Rust side pins TEN 0 too");

	// ==> Init_TEN
	//
	// `CCTEN.CPP:67-105`: the live body is the `#else` branch `return (1);`
	// (`:103-105`). 32 repetitions per side, and the two answers agree.
	std::printf("==> Init_TEN\n");
	for (int i = 0; i < 32; i++) {
		int cpp_answer = Init_TEN();
		int rust_answer = cnc_ccten_init();
		check_eq(1, cpp_answer, "Init_TEN answers 1");
		check_eq(1, rust_answer, "Init_TEN (rust) answers 1");
		check_eq(cpp_answer, rust_answer, "Init_TEN agrees");
	}

	// ==> the empty fallbacks
	std::printf("==> the empty fallbacks\n");
	for (int i = 0; i < 16; i++) {
		Shutdown_TEN();
		cnc_ccten_shutdown();
		Connect_TEN();
		cnc_ccten_connect();
		Debug_Mono();
		cnc_ccten_debug_mono();
		Send_TEN_Win_Packet();
		cnc_ccten_send_win_packet();
		Send_TEN_Out_Of_Sync();
		cnc_ccten_send_out_of_sync();
		Send_TEN_Packet_Too_Late();
		cnc_ccten_send_packet_too_late();
	}
	check_eq(1, Init_TEN(), "the empty fallbacks leave Init_TEN at 1");
	check_eq(1, cnc_ccten_init(), "the empty fallbacks leave Init_TEN (rust) at 1");

	// ==> Destroy_TEN_Connection
	//
	// `CCTEN.CPP:423-427`: `id = id; error = error;` over by-value ints, so
	// the caller's copies cannot change -- nine ids crossed with three errors.
	std::printf("==> Destroy_TEN_Connection\n");
	static const int ids[] = {
		(int)0x80000000, -2, -1, 0, 1, 2, 42, 0x7FFFFFFE, (int)0x7FFFFFFF
	};
	static const int errors[] = {0, 1, 0x7FFF};
	for (int id : ids) {
		for (int error : errors) {
			int cpp_id = id, cpp_error = error;
			Destroy_TEN_Connection(cpp_id, cpp_error);
			check_eq(id, cpp_id, "Destroy_TEN_Connection leaves the caller's id");
			check_eq(error, cpp_error,
			         "Destroy_TEN_Connection leaves the caller's error");

			int rust_id = id, rust_error = error;
			cnc_ccten_destroy_connection(rust_id, rust_error);
			check_eq(id, rust_id,
			         "Destroy_TEN_Connection (rust) leaves the caller's id");
			check_eq(error, rust_error,
			         "Destroy_TEN_Connection (rust) leaves the caller's error");
		}
	}

	// ==> Send_TEN_Alliance
	//
	// `CCTEN.CPP:544-547`: `whom = whom; ally = ally;` over a by-value pointer
	// and int, so the caller keeps both.
	std::printf("==> Send_TEN_Alliance\n");
	char name[8] = {'a', 'l', 'l', 'y', 0, 0, 0, 0};
	static const int flags[] = {0, 1, -1, 0x7FFF, (int)0x80000000};
	for (int ally : flags) {
		char *cpp_ptr = name;
		int cpp_ally = ally;
		Send_TEN_Alliance(cpp_ptr, cpp_ally);
		check_eq((long long)(uintptr_t)name, (long long)(uintptr_t)cpp_ptr,
		         "Send_TEN_Alliance leaves the caller's pointer");
		check_eq(ally, cpp_ally, "Send_TEN_Alliance leaves the caller's ally");

		char *rust_ptr = name;
		int rust_ally = ally;
		cnc_ccten_send_alliance(rust_ptr, rust_ally);
		check_eq((long long)(uintptr_t)name, (long long)(uintptr_t)rust_ptr,
		         "Send_TEN_Alliance (rust) leaves the caller's pointer");
		check_eq(ally, rust_ally, "Send_TEN_Alliance (rust) leaves the caller's ally");
	}
	check_eq('a', name[0], "the name buffer is not written");

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
