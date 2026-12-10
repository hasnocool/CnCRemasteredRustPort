// Differential test: REDALERT/LZO1X_D.CPP vs the cpp2rust translation
// (rust/cnc_lzo1x_d).
//
// The REFERENCE is the original goto-based vendor source, compiled
// unmodified with -D renames, because the extraction restructured the
// function into a state machine before translation -- this harness is
// what proves that rewrite byte-for-byte. Streams are produced by the
// original vendor compressor (also renamed), over synthetic patterns
// with runs, repeats and long matches, so every match shape (M1..M4)
// and every literal-run encoding is exercised on both decompressors.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/lzo1x_d -Icpp/extracted/lzo1x_c \
//     -Dlzo1x_1_compress=lzo1x_1_compress_orig \
//     -Dlzo1x_decompress=lzo1x_decompress_orig \
//     cpp/harness/lzo1x_d_diff.cpp \
//     CnC_Remastered_Collection/REDALERT/LZO1X_C.CPP \
//     CnC_Remastered_Collection/REDALERT/LZO1X_D.CPP \
//     rust/target/release/libcnc_lzo1x_d.a -lpthread -ldl -lm \
//     -o /tmp/cnc_lzo1x_d_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

typedef unsigned char lzo_byte;
typedef unsigned int lzo_uint;

int lzo1x_1_compress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);
int lzo1x_decompress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);

extern "C" {
int cnc_lzo1x_d_decompress(const uint8_t *in, uint32_t in_len, uint8_t *out,
	uint32_t *out_len, void *wrkmem);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

int const LZO_E_OK = 0;

void *new_dict() { return std::calloc(16384, sizeof(void *)); }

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

void run_case(std::vector<uint8_t> const &data, int index) {
	std::vector<uint8_t> comp(data.size() + data.size() / 16 + 1024, 0);
	lzo_uint clen = 0;
	void *dict = new_dict();
	int rc_c = lzo1x_1_compress_orig(data.data(), (lzo_uint)data.size(),
		comp.data(), &clen, dict);
	check(rc_c == LZO_E_OK, "compress rc", index);

	std::vector<uint8_t> out_c(data.size() + 64, 0), out_r(data.size() + 64, 0);
	lzo_uint dlen_c = 0, dlen_r = 0;
	int rd_c = lzo1x_decompress_orig(comp.data(), (lzo_uint)clen, out_c.data(), &dlen_c, nullptr);
	int rd_r = cnc_lzo1x_d_decompress(comp.data(), (uint32_t)clen, out_r.data(), (uint32_t *)&dlen_r, nullptr);
	check(rd_c == LZO_E_OK && rd_r == LZO_E_OK, "decompress rc", index);
	check(dlen_c == dlen_r, "decompress length", index);
	check(std::memcmp(out_c.data(), out_r.data(), dlen_c) == 0, "decompress bytes", index);
	check(dlen_c == data.size() && std::memcmp(out_c.data(), data.data(), dlen_c) == 0,
		"round trip", index);
	std::free(dict);
}

} // namespace

int main() {
	std::printf("LZO1X decompressor differential test (original goto C++ vs Rust)\n");
	int index = 0;
	for (uint32_t seed : {7u, 42u, 1234u, 999u, 31337u}) {
		std::vector<uint8_t> data;
		fill_pattern(data, seed, 2);
		run_case(data, index); index++;
		data.clear();
		fill_pattern(data, seed, 200);
		run_case(data, index); index++;
		data.clear();
		fill_pattern(data, seed, 3000);
		run_case(data, index); index++;
	}
	// Empty and single-byte edges (the compressor's small-input path).
	run_case({}, index); index++;
	run_case({'a'}, index); index++;

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
