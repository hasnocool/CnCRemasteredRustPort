// Differential test: Smart_Printf / Hex_Dump_Data / itoh from
// TIBERIANDAWN/NULLDLG.CPP vs the cpp2rust translation.
//
// Measured with `tools/measure_units.py --defines shipped`: the unit
// is 98 own live lines -- the three debug printers after the big
// `#if (0)` block (lines 54-8169, compiled out of every build;
// `tools/prepare_nulldlg_td.py` asserts no dead entry point reaches
// the translation).
//
// Both sides run the same calls under the same debug flags
// (`Debug_Smart_Print`, `Debug_Heap_Dump`, `Special.IsMonoEnabled`
// -- one storage, owned by the Rust root and exported under the
// plain symbol names, so setting the C++ global is setting the
// Rust one; the harness checks that first). The mono route is
// compared through the recorder log both `Mono_Printf` spellings
// append to; the printf routes through captured stdout, byte for
// byte. Swept: itoh over zero/edge/negative values, every
// Smart_Printf route (mono, printf, heap-only, silent), and
// Hex_Dump_Data at lengths 0/1/15/16/17/32/33/64 over byte patterns
// including 0x00, control bytes and >= 0x80 -- with 32 bytes of
// slack past the logical end, because the shipped tail copy reads
// a full 16 bytes there (`NULLDLG.CPP:8296`).
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/nulldlg_td -isystem cpp/win32shim \
//     cpp/harness/nulldlg_td_diff.cpp \
//     cpp/extracted/nulldlg_td/nulldlg_td.cpp \
//     cpp/extracted/nulldlg_td/nulldlgtdstub.cpp \
//     rust/target/release/libcnc_nulldlg_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_nulldlg_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include <unistd.h>

#include "nulldlgtdstub.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_nulldlg_td_smart_printf(char const *fmt, int const *kinds,
                                 int64_t const *ints,
                                 char const *const *strs, int n);
void cnc_nulldlg_td_hex_dump_data(char *buffer, int length);
void cnc_nulldlg_td_itoh(int i, char *s);
void cnc_nulldlg_td_set_debug_smart_print(int value);
int cnc_nulldlg_td_get_debug_smart_print();
void cnc_nulldlg_td_set_debug_heap_dump(int value);
int cnc_nulldlg_td_get_debug_heap_dump();
void cnc_nulldlg_td_set_special_mono_enabled(unsigned value);
unsigned cnc_nulldlg_td_get_special_mono_enabled();
void cnc_nulldlg_td_mono_log_reset();
int cnc_nulldlg_td_mono_log_copy(char *out, int cap);
}

namespace {

int failures = 0;
int checks = 0;
int case_id = 0;

void check(bool ok, char const *what) {
	checks++;
	if (!ok) {
		failures++;
		std::printf("FAIL %s (case %d)\n", what, case_id);
	}
}

void check_bytes(std::string const &cpp, std::string const &rust,
                 char const *what) {
	checks++;
	if (cpp != rust) {
		failures++;
		std::printf("FAIL %s (case %d): C++ %zu bytes vs Rust %zu bytes\n",
		            what, case_id, cpp.size(), rust.size());
		size_t n = cpp.size() < rust.size() ? cpp.size() : rust.size();
		for (size_t i = 0; i < n; i++) {
			if (cpp[i] != rust[i]) {
				std::printf("  first diff at %zu: C++ 0x%02x Rust 0x%02x\n",
				            i, (unsigned char)cpp[i], (unsigned char)rust[i]);
				break;
			}
		}
	}
}

void set_flags(bool smart, bool heap, unsigned mono) {
	Debug_Smart_Print = smart;
	Debug_Heap_Dump = heap;
	Special.IsMonoEnabled = mono;
}

std::string mono_log() {
	std::vector<char> buf(65536, 0);
	int n = cnc_nulldlg_td_mono_log_copy(buf.data(), (int)buf.size());
	if (n < 0) n = 0;
	if (n >= (int)buf.size()) n = (int)buf.size() - 1;
	return std::string(buf.data(), (size_t)n);
}

template <typename F>
std::string capture_stdout(F fn) {
	std::fflush(stdout);
	int saved = ::dup(1);
	int pipefd[2];
	if (::pipe(pipefd) != 0) { check(false, "pipe"); return std::string(); }
	::dup2(pipefd[1], 1);
	fn();
	std::fflush(stdout);
	::dup2(saved, 1);
	::close(saved);
	::close(pipefd[1]);
	std::string out;
	char chunk[4096];
	ssize_t r;
	while ((r = ::read(pipefd[0], chunk, sizeof(chunk))) > 0) {
		out.append(chunk, (size_t)r);
	}
	::close(pipefd[0]);
	return out;
}

// One Smart_Printf call shape, driven on both sides. Kinds mirror
// the C ABI: 0 = i64, 1 = u64, 2 = string.
void smart_cpp(int which) {
	switch (which) {
	case 0: Smart_Printf("hello"); break;
	case 1: Smart_Printf("%s-%d-%c", "world", -42, 'Z'); break;
	case 2: Smart_Printf("%05lX", 0xAB); break;
	case 3: Smart_Printf("%x %u %%", 255, 3000000000u, 0); break;
	default: Smart_Printf("%c%c", 1, 0xB3); break;
	}
}

void smart_rust(int which) {
	static char const *const fmts[] = {
		"hello", "%s-%d-%c", "%05lX", "%x %u %%", "%c%c",
	};
	static char const world[] = "world";
	switch (which) {
	case 0: {
		int const kinds[] = {0};
		int64_t const ints[] = {0};
		char const *const strs[] = {nullptr};
		cnc_nulldlg_td_smart_printf(fmts[which], kinds, ints, strs, 0);
		break;
	}
	case 1: {
		int const kinds[] = {2, 0, 0};
		int64_t const ints[] = {0, -42, 'Z'};
		char const *const strs[] = {world};
		cnc_nulldlg_td_smart_printf(fmts[which], kinds, ints, strs, 3);
		break;
	}
	case 2: {
		int const kinds[] = {0};
		int64_t const ints[] = {0xAB};
		char const *const strs[] = {nullptr};
		cnc_nulldlg_td_smart_printf(fmts[which], kinds, ints, strs, 1);
		break;
	}
	case 3: {
		int const kinds[] = {1, 1};
		int64_t const ints[] = {255, (int64_t)3000000000u};
		char const *const strs[] = {nullptr};
		cnc_nulldlg_td_smart_printf(fmts[which], kinds, ints, strs, 2);
		break;
	}
	default: {
		int const kinds[] = {0, 0};
		int64_t const ints[] = {1, 0xB3};
		char const *const strs[] = {nullptr};
		cnc_nulldlg_td_smart_printf(fmts[which], kinds, ints, strs, 2);
		break;
	}
	}
}

std::string expected_smart(int which) {
	switch (which) {
	case 0: return "hello";
	case 1: return "world--42-Z";
	case 2: return "000AB";
	case 3: return "ff 3000000000 %";
	default: return std::string("\x01\xb3", 2);
	}
}

std::vector<char> make_buf(int length, int pattern) {
	std::vector<char> buf((size_t)length + 32, 0);
	for (int i = 0; i < length; i++) {
		switch (pattern) {
		case 0: buf[(size_t)i] = (char)i; break;
		case 1: buf[(size_t)i] = 'A'; break;
		case 2: buf[(size_t)i] = (char)(i * 7 + 3); break;
		default: buf[(size_t)i] = (char)(255 - i); break;
		}
	}
	return buf;
}

} // namespace

int main() {
	std::printf("==> the debug globals are one storage on both sides\n");
	{
		case_id++;
		set_flags(true, false, 1);
		check(cnc_nulldlg_td_get_debug_smart_print() == 1,
		      "C++ Debug_Smart_Print=true reads back in Rust");
		check(cnc_nulldlg_td_get_debug_heap_dump() == 0,
		      "C++ Debug_Heap_Dump=false reads back in Rust");
		check(cnc_nulldlg_td_get_special_mono_enabled() == 1,
		      "C++ Special.IsMonoEnabled=1 reads back in Rust");
		cnc_nulldlg_td_set_debug_smart_print(0);
		cnc_nulldlg_td_set_debug_heap_dump(1);
		cnc_nulldlg_td_set_special_mono_enabled(0);
		check(!Debug_Smart_Print && Debug_Heap_Dump &&
		          Special.IsMonoEnabled == 0,
		      "Rust setters write the C++ globals");
	}

	std::printf("==> itoh\n");
	{
		int const values[] = {0, 1, 9, 10, 15, 16, 0xAB, 0xFF, 0x100,
		                      0x1234, -1, -16, 0x7fffffff, -2147483647 - 1};
		for (int v : values) {
			case_id++;
			char cbuf[8] = {0};
			char rbuf[8] = {0};
			itoh(v, cbuf);
			cnc_nulldlg_td_itoh(v, rbuf);
			check(std::memcmp(cbuf, rbuf, 3) == 0, "itoh bytes agree");
		}
		case_id++;
		char cbuf[8] = {0};
		itoh(0xAB, cbuf);
		check(std::memcmp(cbuf, "AB", 3) == 0, "itoh(0xAB) is \"AB\"");
		itoh(0, cbuf);
		check(std::memcmp(cbuf, "00", 3) == 0, "itoh(0) is \"00\"");
		itoh(-1, cbuf);
		check(std::memcmp(cbuf, "FF", 3) == 0, "itoh(-1) is \"FF\"");
	}

	std::printf("==> Smart_Printf routes\n");
	for (int which = 0; which < 5; which++) {
		// Mono route.
		case_id++;
		set_flags(true, false, 1);
		cnc_nulldlg_td_mono_log_reset();
		smart_cpp(which);
		std::string cpp_log = mono_log();
		cnc_nulldlg_td_mono_log_reset();
		smart_rust(which);
		std::string rust_log = mono_log();
		check_bytes(cpp_log, rust_log, "Smart_Printf mono route");
		check_bytes(cpp_log, expected_smart(which),
		            "Smart_Printf mono route is the shipped text");

		// printf route.
		case_id++;
		set_flags(true, false, 0);
		std::string cpp_out = capture_stdout([&] { smart_cpp(which); });
		std::string rust_out = capture_stdout([&] { smart_rust(which); });
		check_bytes(cpp_out, rust_out, "Smart_Printf printf route");
		check_bytes(cpp_out, expected_smart(which),
		            "Smart_Printf printf route is the shipped text");

		// Heap-only route (printf, mono flag on must not divert it).
		case_id++;
		set_flags(false, true, 1);
		cnc_nulldlg_td_mono_log_reset();
		std::string cpp_heap = capture_stdout([&] { smart_cpp(which); });
		std::string rust_heap = capture_stdout([&] { smart_rust(which); });
		check_bytes(cpp_heap, rust_heap, "Smart_Printf heap route");
		check_bytes(mono_log(), "", "heap route leaves mono log empty");

		// Silent route.
		case_id++;
		set_flags(false, false, 1);
		cnc_nulldlg_td_mono_log_reset();
		std::string cpp_silent = capture_stdout([&] { smart_cpp(which); });
		std::string rust_silent = capture_stdout([&] { smart_rust(which); });
		check_bytes(cpp_silent, rust_silent, "Smart_Printf silent route");
		check_bytes(cpp_silent, "", "silent route prints nothing");
		check_bytes(mono_log(), "", "silent route leaves mono log empty");
	}

	std::printf("==> Hex_Dump_Data, mono route\n");
	{
		struct Case { int length; int pattern; };
		Case const cases[] = {{0, 0}, {1, 1}, {15, 0}, {16, 0},
		                      {17, 1}, {32, 2}, {33, 2}, {64, 3}};
		for (Case c : cases) {
			case_id++;
			set_flags(true, false, 1);
			std::vector<char> buf = make_buf(c.length, c.pattern);
			cnc_nulldlg_td_mono_log_reset();
			Hex_Dump_Data(buf.data(), c.length);
			std::string cpp_log = mono_log();
			cnc_nulldlg_td_mono_log_reset();
			cnc_nulldlg_td_hex_dump_data(buf.data(), c.length);
			std::string rust_log = mono_log();
			check_bytes(cpp_log, rust_log, "Hex_Dump_Data mono route");
			if (c.length == 0) {
				check_bytes(cpp_log, "", "length 0 prints nothing");
			}
		}
	}

	std::printf("==> Hex_Dump_Data, printf and heap routes\n");
	{
		struct Case { int length; int pattern; };
		Case const cases[] = {{16, 0}, {17, 1}, {33, 2}, {64, 3}};
		for (Case c : cases) {
			case_id++;
			set_flags(true, false, 0);
			std::vector<char> buf = make_buf(c.length, c.pattern);
			std::string cpp_out = capture_stdout(
			    [&] { Hex_Dump_Data(buf.data(), c.length); });
			std::string rust_out = capture_stdout(
			    [&] { cnc_nulldlg_td_hex_dump_data(buf.data(), c.length); });
			check_bytes(cpp_out, rust_out, "Hex_Dump_Data printf route");
		}
		case_id++;
		set_flags(false, true, 0);
		std::vector<char> buf = make_buf(20, 2);
		std::string cpp_out = capture_stdout(
		    [&] { Hex_Dump_Data(buf.data(), 20); });
		std::string rust_out = capture_stdout(
		    [&] { cnc_nulldlg_td_hex_dump_data(buf.data(), 20); });
		check_bytes(cpp_out, rust_out, "Hex_Dump_Data heap route");
	}

	set_flags(false, false, 0);
	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
