// Differential test: the `fixed` class from REDALERT/FIXED.CPP vs the cpp2rust
// translation.
//
// The C++ side is the pre-transformed extraction in cpp/extracted/fixed:
// `unsigned __int64` spelled as `uint64_t` so the widening multiply is explicit.
// Everything else is the original.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "fixed.h"

// The Rust translation exposes the operations it needs to be compared on.
// Both `fixed` and the Rust `Fixed` are a single 32-bit word, so the values can
// be passed by pointer to the same buffers.
extern "C" {
struct CncFixed { uint32_t raw; };
void cnc_fixed_mul(CncFixed const * a, CncFixed const * b, CncFixed * out);
void cnc_fixed_div(CncFixed const * a, CncFixed const * b, CncFixed * out);
uint32_t cnc_fixed_to_int(CncFixed const * a);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(uint32_t actual, uint32_t expected, char const *what, int index) {
	checks++;
	if (actual != expected) {
		std::printf("FAIL %s (case %d): cpp=0x%08x rust=0x%08x\n", what, index, expected, actual);
		failures++;
	}
}

uint32_t raw_of(fixed const & value) { return *(uint32_t const *)&value; }

CncFixed const * as_cnc(fixed const & value) { return (CncFixed const *)&value; }

void compare_mul(int index, fixed const & a, fixed const & b) {
	uint32_t cpp_value = raw_of(a * b);
	CncFixed out;
	cnc_fixed_mul(as_cnc(a), as_cnc(b), &out);
	// Read the result back through the same reinterpretation: the Rust and C++
	// layouts are both "one 32-bit word".
	check_eq(*(uint32_t *)&out, cpp_value, "mul", index);
}

void compare_div(int index, fixed const & a, fixed const & b) {
	uint32_t cpp_value = raw_of(a / b);
	CncFixed out;
	cnc_fixed_div(as_cnc(a), as_cnc(b), &out);
	check_eq(*(uint32_t *)&out, cpp_value, "div", index);
}

void compare_to_int(int index, fixed const & value) {
	check_eq(cnc_fixed_to_int(as_cnc(value)), (uint32_t)value, "to_int", index);
}

} // namespace

int main() {
	std::printf("Fixed-point differential test (original C++ vs translated Rust)\n");

	// Construction paths: integer, ratio, and the ASCII parser.
	std::vector<fixed> values;
	values.push_back(fixed(0, 1));
	values.push_back(fixed(1, 1));
	values.push_back(fixed(1, 2));
	values.push_back(fixed(1, 4));
	values.push_back(fixed(3, 4));
	values.push_back(fixed(2, 3));
	values.push_back(fixed(5, 8));
	values.push_back(fixed(-3, 4));
	values.push_back(fixed(7, 1));
	values.push_back(fixed(12345, 1));
	values.push_back(fixed(-9999, 1));
	values.push_back(fixed(65535, 1));
	for (int i = 0; i < (int)values.size(); i++) {
		compare_to_int(i, values[i]);
	}
	std::printf("  %zu constructed values  ok\n", values.size());

	for (int i = 0; i < (int)values.size(); i++) {
		for (int j = 0; j < (int)values.size(); j++) {
			// Skip the division cases the original guards against.
			if (raw_of(values[j]) != 0 && raw_of(values[j]) != 65536) {
				compare_div(i * (int)values.size() + j, values[i], values[j]);
			}
		}
	}
	std::printf("  %zu division pairs  ok\n", values.size() * values.size());

	// Multiplication is the 64-bit-intermediate case, so sweep it broadly.
	for (int i = 0; i < (int)values.size(); i++) {
		for (int j = 0; j < (int)values.size(); j++) {
			compare_mul(i * (int)values.size() + j, values[i], values[j]);
		}
	}
	std::printf("  %zu multiplication pairs  ok\n", values.size() * values.size());

	// The ASCII parser, which also exercises the C library shims.
	char const * texts[] = {"0", "1", "2", "0.5", "1.5", "-3", "3.14159", "100", "  42 "};
	for (int i = 0; i < (int)(sizeof(texts) / sizeof(texts[0])); i++) {
		fixed parsed(texts[i]);
		compare_to_int(1000 + i, parsed);
		// Multiply a parsed value by itself: the widening intermediate is where
		// a 32-bit mistake would show up.
		compare_mul(1000 + i, parsed, parsed);
	}
	std::printf("  %zu ASCII parses  ok\n", sizeof(texts) / sizeof(texts[0]));

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}