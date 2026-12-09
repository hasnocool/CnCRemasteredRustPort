// Differential test: `BooleanVectorClass` from TIBERIANDAWN/VECTOR.CPP vs the
// cpp2rust translation.
//
// The extraction in `cpp/extracted/vector/` is the shipped class over the
// de-templated `ByteVector`, with `JSHELL.H`'s bit primitives spelled in C.
// The Rust side is the same class translated, over the same `ByteVector`
// semantics and the same bit primitives (spelled in Rust), so both halves
// compile the same bodies; what is compared is the shipped bit-vector logic.
//
// Both sides are driven through identical scenarios and recorded in two
// structurally identical `Snapshot`s: the class's own fields plus the first
// eight packed bytes. Every recorded field is checked between the two sides
// and, where it is a shipped constant, against that constant too.
//
// Sizes are multiples of 32 bits because the shipped bit primitives read and
// write 32-bit words: a smaller packed array is the shipped code's own
// out-of-bounds case, not a behaviour to reproduce.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#define private public
#define protected public
#include "vector.h"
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

struct RustVector;

extern "C" {
RustVector *cnc_vector_td_new(uint32_t size);
void cnc_vector_td_destroy(RustVector *object);
RustVector *cnc_vector_td_new_with_buffer(uint32_t size, uint8_t *buffer);
RustVector *cnc_vector_td_copy(RustVector *source);
void cnc_vector_td_assign(RustVector *object, RustVector *source);
int cnc_vector_td_length(RustVector *object);
int cnc_vector_td_resize(RustVector *object, uint32_t size);
void cnc_vector_td_clear(RustVector *object);
void cnc_vector_td_reset(RustVector *object);
void cnc_vector_td_set_all(RustVector *object);
int cnc_vector_td_is_true(RustVector *object, int index);
int cnc_vector_td_first_false(RustVector *object);
int cnc_vector_td_first_true(RustVector *object);
int cnc_vector_td_get(RustVector *object, int index);
void cnc_vector_td_set(RustVector *object, int index, int value);
int cnc_vector_td_eq(RustVector *object, RustVector *other);
int cnc_vector_td_bit_count(RustVector *object);
int cnc_vector_td_last_index(RustVector *object);
int cnc_vector_td_copy_value(RustVector *object);
uint32_t cnc_vector_td_array_len(RustVector *object);
uint8_t cnc_vector_td_byte(RustVector *object, uint32_t index);
}

struct Snapshot {
	int length;
	int bit_count;
	int last_index;
	int copy_value;
	uint32_t array_len;
	uint8_t bytes[8];
	int first_true;
	int first_false;
	int eq;
};

Snapshot snapshot_c(BooleanVectorClass *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.length = object->Length();
	s.bit_count = object->BitCount;
	s.last_index = object->LastIndex;
	s.copy_value = object->Copy ? 1 : 0;
	s.array_len = object->BitArray.Length();
	for (uint32_t i = 0; i < 8 && i < s.array_len; i++) {
		s.bytes[i] = object->BitArray[i];
	}
	/* `Copy` is a cache of the last fetched bit; the shipped constructor
	** leaves it indeterminate and it is only meaningful when `LastIndex` is
	** valid. */
	if (s.last_index == -1) s.copy_value = 0;
	return s;
}

Snapshot snapshot_rust(RustVector *object) {
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.length = cnc_vector_td_length(object);
	s.bit_count = cnc_vector_td_bit_count(object);
	s.last_index = cnc_vector_td_last_index(object);
	s.copy_value = cnc_vector_td_copy_value(object);
	s.array_len = cnc_vector_td_array_len(object);
	for (uint32_t i = 0; i < 8 && i < s.array_len; i++) {
		s.bytes[i] = cnc_vector_td_byte(object, i);
	}
	if (s.last_index == -1) s.copy_value = 0;
	return s;
}

#define CHECK(field) check_eq(c.field, r.field, #field, step)

void compare(const char *step, const Snapshot &c, const Snapshot &r) {
	CHECK(length);
	CHECK(bit_count);
	CHECK(last_index);
	CHECK(copy_value);
	CHECK(array_len);
	for (int i = 0; i < 8; i++) {
		check_eq(c.bytes[i], r.bytes[i], "bytes[i]", step);
	}
	CHECK(first_true);
	CHECK(first_false);
	CHECK(eq);
}

} // namespace

int main() {
	// --- constructor --------------------------------------------------------
	{
		const char *step = "constructor 32";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.length, 32, "length", step);
		check_eq(c.array_len, 4, "array_len", step);
		check_eq(c.last_index, -1, "last_index", step);
		cnc_vector_td_destroy(rust);
	}
	{
		const char *step = "constructor 9";
		BooleanVectorClass cpp(9);
		RustVector *rust = cnc_vector_td_new(9);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.array_len, 2, "array_len", step);
		cnc_vector_td_destroy(rust);
	}

	// --- set/get, including the pending-bit Fixup --------------------------
	{
		const char *step = "set and get";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[3] = true;
		cnc_vector_td_set(rust, 3, 1);
		bool cpp_get3 = cpp[3];
		int rust_get3 = cnc_vector_td_get(rust, 3);
		check_eq(cpp_get3 ? 1 : 0, rust_get3, "get 3", step);
		bool cpp_get4 = cpp[4];
		int rust_get4 = cnc_vector_td_get(rust, 4);
		check_eq(cpp_get4 ? 1 : 0, rust_get4, "get 4", step);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.bytes[0], 0b00001000, "byte 0", step);
		cnc_vector_td_destroy(rust);
	}

	// --- reset / set all ---------------------------------------------------
	{
		const char *step = "reset";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[0] = true;
		cnc_vector_td_set(rust, 0, 1);
		cpp[1];
		cnc_vector_td_get(rust, 1);
		cpp.Reset();
		cnc_vector_td_reset(rust);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		cnc_vector_td_destroy(rust);
	}
	{
		const char *step = "set all";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp.Set();
		cnc_vector_td_set_all(rust);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.bytes[0], 0xFF, "byte 0", step);
		cnc_vector_td_destroy(rust);
	}

	// --- first true / first false -----------------------------------------
	{
		const char *step = "first bits";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[7] = true;
		cnc_vector_td_set(rust, 7, 1);
		cpp[8];
		cnc_vector_td_get(rust, 8);
		int cpp_true = cpp.First_True();
		int rust_true = cnc_vector_td_first_true(rust);
		int cpp_false = cpp.First_False();
		int rust_false = cnc_vector_td_first_false(rust);
		check_eq(cpp_true, rust_true, "first_true", step);
		check_eq(cpp_false, rust_false, "first_false", step);
		check_eq(cpp_true, 7, "first_true constant", step);
		check_eq(cpp_false, 0, "first_false constant", step);
		cnc_vector_td_destroy(rust);
	}

	// --- resize ------------------------------------------------------------
	{
		const char *step = "resize grow";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[0] = true;
		cpp[31] = true;
		cnc_vector_td_set(rust, 0, 1);
		cnc_vector_td_set(rust, 31, 1);
		cpp[32 - 1];
		cnc_vector_td_get(rust, 31);
		bool cpp_ok = cpp.Resize(64) != 0;
		int rust_ok = cnc_vector_td_resize(rust, 64);
		check_eq(cpp_ok ? 1 : 0, rust_ok, "resize result", step);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.array_len, 8, "array_len", step);
		check_eq(c.bytes[0] & 1, 1, "bit 0 kept", step);
		cnc_vector_td_destroy(rust);
	}
	{
		const char *step = "resize shrink";
		BooleanVectorClass cpp(64);
		RustVector *rust = cnc_vector_td_new(64);
		cpp[63] = true;
		cnc_vector_td_set(rust, 63, 1);
		cpp[62];
		cnc_vector_td_get(rust, 62);
		cpp.Resize(32);
		cnc_vector_td_resize(rust, 32);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.array_len, 4, "array_len", step);
		cnc_vector_td_destroy(rust);
	}
	{
		const char *step = "resize zero";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp.Resize(0);
		cnc_vector_td_resize(rust, 0);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(c.length, 0, "length", step);
		cnc_vector_td_destroy(rust);
	}

	// --- clear -------------------------------------------------------------
	{
		const char *step = "clear";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[1] = true;
		cnc_vector_td_set(rust, 1, 1);
		cpp[2];
		cnc_vector_td_get(rust, 2);
		cpp.Clear();
		cnc_vector_td_clear(rust);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		cnc_vector_td_destroy(rust);
	}

	// --- copy constructor / assignment ------------------------------------
	{
		const char *step = "copy";
		BooleanVectorClass cpp(32);
		RustVector *rust = cnc_vector_td_new(32);
		cpp[2] = true;
		cpp[9] = true;
		cnc_vector_td_set(rust, 2, 1);
		cnc_vector_td_set(rust, 9, 1);
		cpp[10];
		cnc_vector_td_get(rust, 10);
		BooleanVectorClass cpp_copy(cpp);
		RustVector *rust_copy = cnc_vector_td_copy(rust);
		Snapshot c = snapshot_c(&cpp_copy);
		Snapshot r = snapshot_rust(rust_copy);
		compare(step, c, r);
		check_eq(c.bytes[0], 0b00000100, "byte 0", step);
		check_eq(c.bytes[1], 0b00000010, "byte 1", step);
		cnc_vector_td_destroy(rust_copy);
		cnc_vector_td_destroy(rust);
	}
	{
		const char *step = "assignment";
		BooleanVectorClass cpp(32);
		BooleanVectorClass cpp_assigned(32);
		RustVector *rust = cnc_vector_td_new(32);
		RustVector *rust_assigned = cnc_vector_td_new(32);
		cpp[5] = true;
		cnc_vector_td_set(rust, 5, 1);
		cpp[6];
		cnc_vector_td_get(rust, 6);
		cpp_assigned = cpp;
		cnc_vector_td_assign(rust_assigned, rust);
		Snapshot c = snapshot_c(&cpp_assigned);
		Snapshot r = snapshot_rust(rust_assigned);
		compare(step, c, r);
		check_eq(c.bytes[0], 0b00100000, "byte 0", step);
		cnc_vector_td_destroy(rust_assigned);
		cnc_vector_td_destroy(rust);
	}

	// --- equality ----------------------------------------------------------
	{
		const char *step = "equality";
		BooleanVectorClass cpp_a(32);
		BooleanVectorClass cpp_b(32);
		RustVector *rust_a = cnc_vector_td_new(32);
		RustVector *rust_b = cnc_vector_td_new(32);
		cpp_a[4] = true;
		cnc_vector_td_set(rust_a, 4, 1);
		cpp_a[5];
		cnc_vector_td_get(rust_a, 5);
		int cpp_eq = cpp_a == cpp_b;
		int rust_eq = cnc_vector_td_eq(rust_a, rust_b);
		check_eq(cpp_eq, rust_eq, "different", step);
		check_eq(cpp_eq, 0, "different constant", step);

		cpp_b[4] = true;
		cnc_vector_td_set(rust_b, 4, 1);
		cpp_b[5];
		cnc_vector_td_get(rust_b, 5);
		cpp_eq = cpp_a == cpp_b;
		rust_eq = cnc_vector_td_eq(rust_a, rust_b);
		check_eq(cpp_eq, rust_eq, "equal", step);
		check_eq(cpp_eq, 1, "equal constant", step);
		cnc_vector_td_destroy(rust_b);
		cnc_vector_td_destroy(rust_a);
	}

	// --- caller-supplied buffer -------------------------------------------
	{
		const char *step = "caller buffer";
		uint8_t cpp_buffer[8];
		uint8_t rust_buffer[8];
		std::memset(cpp_buffer, 0, sizeof(cpp_buffer));
		std::memset(rust_buffer, 0, sizeof(rust_buffer));
		BooleanVectorClass cpp(64, cpp_buffer);
		RustVector *rust = cnc_vector_td_new_with_buffer(64, rust_buffer);
		cpp[5] = true;
		cnc_vector_td_set(rust, 5, 1);
		cpp[6];
		cnc_vector_td_get(rust, 6);
		Snapshot c = snapshot_c(&cpp);
		Snapshot r = snapshot_rust(rust);
		compare(step, c, r);
		check_eq(cpp_buffer[0], rust_buffer[0], "caller byte 0", step);
		check_eq(cpp_buffer[0], 0b00100000, "caller byte constant", step);
		cnc_vector_td_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
		failures == 0 ? "all ok" : "FAILED", checks, failures);
	return failures == 0 ? 0 : 1;
}
