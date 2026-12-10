// Differential test: LZWEngine from REDALERT/LZW.CPP vs the cpp2rust
// translation.
//
// Each side compresses the same corpus through LZW_Compress over a
// Buffer pair and the streams must be byte-identical; each side then
// uncompresses both streams and the results must match the input (with
// the shipped empty-input quirk: the lone end-of-stream code expands to
// one NUL byte). Truncated output buffers and the C ABI guards are
// checked the same way on both sides.
//
// The C++ reference is the original source from cpp/extracted/lzw.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>
#include <algorithm>

#include "lzw.h"
#include "buff.h"

// C ABI of the Rust translation.
extern "C" {
int32_t cnc_lzw_compress(const void *in, int32_t in_len, void *out, int32_t out_len);
int32_t cnc_lzw_uncompress(const void *in, int32_t in_len, void *out, int32_t out_len);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

bool equal_bytes(std::vector<uint8_t> const &a, std::vector<uint8_t> const &b) {
	return a.size() == b.size()
		&& (a.empty() || std::memcmp(a.data(), b.data(), a.size()) == 0);
}

// The synthetic corpus, shared with the other lzo harnesses.
void fill_pattern(std::vector<uint8_t> &data, uint32_t seed, int iterations) {
	for (int i = 0; i < iterations; i++) {
		seed = seed * 1103515245u + 12345u;
		switch (seed % 5) {
		case 0: case 1:
			for (int k = 0; k < 8; k++) data.push_back((uint8_t)(seed >> 16));
			break;
		case 2:
			for (int k = 0; k < 4; k++) data.push_back((uint8_t)(seed >> 24));
			break;
		case 3:
			data.push_back((uint8_t)(seed >> 8));
			break;
		case 4: {
			if (data.empty()) { data.push_back((uint8_t)(seed >> 8)); break; }
			size_t back = (seed >> 12) % data.size();
			for (int k = 0; k < 3 + (int)((seed >> 20) % 40) && back < data.size(); k++, back++)
				data.push_back(data[back]);
			break;
		}
		}
	}
}

// Codes are shorts, one per input byte at most, plus the end-of-stream
// code: this capacity never truncates.
size_t compress_cap(size_t n) { return 2 * n + 16; }

std::vector<uint8_t> compress_cpp(std::vector<uint8_t> const &data, size_t cap) {
	Buffer in(data.empty() ? (void const *)nullptr : (void const *)data.data(), (long)data.size());
	Buffer out((long)cap);
	int n = LZW_Compress(in, out);
	std::vector<uint8_t> result;
	if (n > 0) {
		uint8_t const *p = (uint8_t const *)out.Get_Buffer();
		result.assign(p, p + n);
	}
	return result;
}

std::vector<uint8_t> compress_rust(std::vector<uint8_t> const &data, size_t cap) {
	std::vector<uint8_t> out(cap);
	int n = cnc_lzw_compress(data.empty() ? nullptr : (void const *)data.data(),
		(int32_t)data.size(), out.data(), (int32_t)cap);
	if (n < 0) return std::vector<uint8_t>(1, 0xFF);
	out.resize((size_t)n);
	return out;
}

std::vector<uint8_t> uncompress_cpp(std::vector<uint8_t> const &stream, size_t cap) {
	Buffer in(stream.empty() ? (void const *)nullptr : (void const *)stream.data(), (long)stream.size());
	Buffer out((long)cap);
	int n = LZW_Uncompress(in, out);
	std::vector<uint8_t> result;
	if (n > 0) {
		uint8_t const *p = (uint8_t const *)out.Get_Buffer();
		result.assign(p, p + n);
	}
	return result;
}

std::vector<uint8_t> uncompress_rust(std::vector<uint8_t> const &stream, size_t cap) {
	std::vector<uint8_t> out(cap);
	int n = cnc_lzw_uncompress(stream.empty() ? nullptr : (void const *)stream.data(),
		(int32_t)stream.size(), out.data(), (int32_t)cap);
	if (n < 0) return std::vector<uint8_t>(1, 0xFF);
	out.resize((size_t)n);
	return out;
}

void print_hex(char const *label, std::vector<uint8_t> const &bytes) {
	std::printf("  ref %s:", label);
	for (uint8_t b : bytes) std::printf(" %02x", b);
	std::printf("\n");
}

void run_case(std::vector<uint8_t> const &data, int index) {
	size_t cap = compress_cap(data.size());
	std::vector<uint8_t> stream_c = compress_cpp(data, cap);
	std::vector<uint8_t> stream_r = compress_rust(data, cap);
	check(equal_bytes(stream_c, stream_r), "compress sides identical", index);

	size_t back_cap = data.size() + 16;
	std::vector<uint8_t> back_c = uncompress_cpp(stream_c, back_cap);
	std::vector<uint8_t> back_r = uncompress_rust(stream_r, back_cap);
	check(equal_bytes(back_c, back_r), "uncompress sides identical", index);

	if (data.empty()) {
		// Shipped quirk: the lone end-of-stream code expands to one NUL.
		std::vector<uint8_t> const want(1, 0);
		check(equal_bytes(back_c, want), "empty expands to one NUL (c++)", index);
		check(equal_bytes(back_r, want), "empty expands to one NUL (rust)", index);
	} else {
		check(equal_bytes(back_c, data), "c++ roundtrip", index);
		check(equal_bytes(back_r, data), "rust roundtrip", index);
	}
}

} // namespace

int main() {
	std::printf("LZW differential test (original C++ vs translated Rust)\n");

	int index = 0;

	run_case(std::vector<uint8_t>(), index++);
	run_case(std::vector<uint8_t>{'A'}, index++);
	run_case(std::vector<uint8_t>{'A', 'A', 'A', 'A'}, index++);
	{
		char const *text = "the quick brown fox jumps over the lazy dog";
		run_case(std::vector<uint8_t>(text, text + std::strlen(text)), index++);
	}
	run_case(std::vector<uint8_t>(4096, 0x5A), index++);
	{
		std::vector<uint8_t> ramp;
		for (int r = 0; r < 4; r++)
			for (int v = 0; v < 256; v++) ramp.push_back((uint8_t)v);
		run_case(ramp, index++);
	}
	for (uint32_t seed : {7u, 42u, 999u}) {
		std::vector<uint8_t> data;
		fill_pattern(data, seed, 600);
		run_case(data, index++);
	}
	{
		// Larger corpus: the dictionary saturates past code 4095.
		std::vector<uint8_t> data;
		fill_pattern(data, 31337u, 20000);
		run_case(data, index++);
	}
	{
		// Incompressible bytes: a code per input byte.
		std::vector<uint8_t> data;
		uint32_t x = 12345u;
		for (int i = 0; i < 8192; i++) {
			x = x * 1103515245u + 12345u;
			data.push_back((uint8_t)(x >> 16));
		}
		run_case(data, index++);
	}
	std::printf("  %d corpus cases  ok\n", index);

	// Reference vectors from the C++ side, for the Rust parity tests.
	print_hex("empty", compress_cpp(std::vector<uint8_t>(), 64));
	print_hex("A", compress_cpp(std::vector<uint8_t>{'A'}, 64));
	print_hex("AAAA", compress_cpp(std::vector<uint8_t>{'A', 'A', 'A', 'A'}, 64));
	{
		char const *text = "the quick brown fox jumps over the lazy dog";
		print_hex("fox", compress_cpp(
			std::vector<uint8_t>(text, text + std::strlen(text)), 256));
	}

	// Truncated output buffers truncate identically on both sides.
	{
		std::vector<uint8_t> data;
		fill_pattern(data, 42u, 600);
		size_t full = compress_cpp(data, compress_cap(data.size())).size();
		size_t half = full / 2;
		check(equal_bytes(compress_cpp(data, half), compress_rust(data, half)),
			"truncated compress identical", index);
		std::vector<uint8_t> stream = compress_cpp(data, compress_cap(data.size()));
		check(equal_bytes(uncompress_cpp(stream, 10), uncompress_rust(stream, 10)),
			"truncated uncompress identical", index);
		index++;
	}

	// Empty stream uncompresses to nothing on both sides.
	check(uncompress_cpp(std::vector<uint8_t>(), 16).empty()
			&& uncompress_rust(std::vector<uint8_t>(), 16).empty(),
		"empty stream", index);
	index++;

	// C ABI guards (Rust side only): null with a positive length, and a
	// negative length, are refused with -1 instead of dereferenced.
	{
		uint8_t buf[16];
		uint8_t const in[4] = {1, 2, 3, 4};
		check(cnc_lzw_compress(nullptr, 3, buf, (int32_t)sizeof(buf)) == -1,
			"abi null input refused", index);
		check(cnc_lzw_compress(in, -1, buf, (int32_t)sizeof(buf)) == -1,
			"abi negative length refused", index);
		check(cnc_lzw_uncompress(in, 4, nullptr, 8) == -1,
			"abi null output refused", index);
		index++;
	}

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
