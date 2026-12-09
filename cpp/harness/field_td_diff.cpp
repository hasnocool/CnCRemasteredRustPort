// Differential test: FieldClass from TIBERIANDAWN/FIELD.CPP vs the cpp2rust
// translation.
//
// `FieldClass` is one typed field of the network packet wire, so the comparison
// is over the wire record: the four-character id (`FIELD.CPP:40`, `ID[4]` at
// `FIELD.H:75`), the data-type tag and the size (`FIELD.H:76-77`), and the
// value -- converted to wire order and back (`FIELD.CPP:129-164`, `175-213`),
// byte for byte, for every data type the original accepts.
//
// The C++ members are private, so both sides are read through their object
// images: the eight header bytes are `ID[4]`, `DataType`, `Size`, and the value
// bytes live behind `Data`. Both sides allocate their own value, so what is
// compared is the bytes, not where they live.
//
// The `long` overload (`FIELD.CPP:78-86`, tagged `TYPE_LONG` at `FIELD.H:46`)
// is the reason `tools/prepare_field_td.py` pins the Win32 width: it records
// `sizeof(data)` as the field's size, and the packet format is four bytes. An
// unpinned translation would make the field eight bytes wide and each side
// would move a different number of bytes.
//
// This is the Tiberian Dawn copy; the Red Alert twin is `cpp/harness/field_diff.cpp`.
//
// Build (from the repository root):
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/field_td \
//     -Icpp/win32shim -Icpp/harness \
//     cpp/harness/field_td_diff.cpp cpp/extracted/field_td/field.cpp \
//     rust/target/release/libcnc_field_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_field_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "field.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_field_td_create_i8(uint8_t const *id, int8_t data);
void *cnc_field_td_create_u8(uint8_t const *id, uint8_t data);
void *cnc_field_td_create_i16(uint8_t const *id, int16_t data);
void *cnc_field_td_create_u16(uint8_t const *id, uint16_t data);
void *cnc_field_td_create_i32(uint8_t const *id, int32_t data);
void *cnc_field_td_create_u32(uint8_t const *id, uint32_t data);
void cnc_field_td_destroy(void *handle);
void cnc_field_td_host_to_net(void *handle);
void cnc_field_td_net_to_host(void *handle);
int32_t cnc_field_td_wire(void const *handle, uint8_t *out, int32_t capacity);
int32_t cnc_field_td_wire_raw(void const *handle, uint8_t *out, int32_t capacity);
int32_t cnc_field_td_size(void const *handle);
int32_t cnc_field_td_data_type(void const *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// The eight header bytes plus `size` value bytes of a C++ field, read through
/// the object image. The size is passed in rather than read back, because the
/// two conversions swap it in place -- which is the point of the test. Returns
/// the number of bytes written.
int image_of(FieldClass const & f, uint8_t * out, int capacity, int size) {
	uint8_t image[64];
	std::memcpy(image, &f, sizeof(image) < sizeof(FieldClass) ? sizeof(image)
	                                                         : sizeof(FieldClass));
	if (8 + size > capacity) return 0;
	std::memcpy(out, image, 8);
	void const * data = nullptr;
	std::memcpy(&data, image + 8, sizeof(data));
	if (data && size > 0) std::memcpy(out + 8, data, (size_t)size);
	return 8 + size;
}

/// The same for the Rust side, whose `wire` accessor already excludes the
/// pointer-shaped fields.
int wire_of(void * handle, uint8_t * out, int capacity) {
	return cnc_field_td_wire(handle, out, capacity);
}

} // namespace

int main() {
	std::printf("FieldClass (Tiberian Dawn) differential test (original C++ vs translated Rust)\n");

	int index = 0;
	// The C++ constructor takes `char *`, so the ids are mutable buffers.
	char ids[6][4] = {
		{ 'a', 'a', 'a', 'a' }, { 'b', 'b', 'b', 'b' }, { 'c', 'c', 'c', 'c' },
		{ 'd', 'd', 'd', 'd' }, { 'e', 'e', 'e', 'e' }, { 'f', 'f', 'f', 'f' },
	};

	int const value_size[6] = { 1, 1, 2, 2, 4, 4 };
	for (int variant = 0; variant < 6; variant++) {
		int size = value_size[variant];
		FieldClass cpp;
		void * rust = nullptr;
		int16_t v16 = 0;
		int32_t v32 = 0;
		switch (variant) {
			case 0:
				cpp = FieldClass(ids[variant], (char)0x5a);
				rust = cnc_field_td_create_i8((uint8_t const *)ids[variant], 0x5a);
				break;
			case 1:
				cpp = FieldClass(ids[variant], (unsigned char)0xa5);
				rust = cnc_field_td_create_u8((uint8_t const *)ids[variant], 0xa5);
				break;
			case 2:
				v16 = (int16_t)0x1234;
				cpp = FieldClass(ids[variant], (short)v16);
				rust = cnc_field_td_create_i16((uint8_t const *)ids[variant], v16);
				break;
			case 3:
				v16 = (int16_t)0x89ab;
				cpp = FieldClass(ids[variant], (unsigned short)(uint16_t)v16);
				rust = cnc_field_td_create_u16((uint8_t const *)ids[variant], (uint16_t)v16);
				break;
			case 4:
				v32 = (int32_t)0x01020304L;
				cpp = FieldClass(ids[variant], (int32_t)v32);
				rust = cnc_field_td_create_i32((uint8_t const *)ids[variant], v32);
				break;
			case 5:
				v32 = (int32_t)0xf0e1d2c3UL;
				cpp = FieldClass(ids[variant], (uint32_t)v32);
				rust = cnc_field_td_create_u32((uint8_t const *)ids[variant], (uint32_t)v32);
				break;
		}

		uint8_t cbuf[64], rbuf[64];
		int cn = image_of(cpp, cbuf, sizeof(cbuf), size);
		int rn = wire_of(rust, rbuf, sizeof(rbuf));
		check(cn == rn, "the host record is the same length", index);
		check(cn > 8 && std::memcmp(cbuf, rbuf, cn) == 0,
		      "the host record is identical", index);

		// Convert out on both sides: the header and the value both swap
		// (`FIELD.CPP:129-164` on the C++ side).
		cpp.Host_To_Net();
		cnc_field_td_host_to_net(rust);
		int cn2 = image_of(cpp, cbuf, sizeof(cbuf), size);
		int rn2 = cnc_field_td_wire_raw(rust, rbuf, sizeof(rbuf));
		check(cn2 == rn2, "the wire record is the same length", index);
		check(cn2 > 8 && std::memcmp(cbuf, rbuf, cn2) == 0,
		      "the wire record is identical", index);

		// And back (`FIELD.CPP:175-213`): the round trip must restore the host
		// record exactly.
		cpp.Net_To_Host();
		cnc_field_td_net_to_host(rust);
		int cn3 = image_of(cpp, cbuf, sizeof(cbuf), size);
		int rn3 = wire_of(rust, rbuf, sizeof(rbuf));
		check(cn3 == rn3, "the round-tripped record is the same length", index);
		check(cn3 > 8 && std::memcmp(cbuf, rbuf, cn3) == 0,
		      "the round-tripped record is identical", index);
		index++;
		cnc_field_td_destroy(rust);
	}

	// The `long` overload must be four bytes on the wire, both sides, which is
	// the width pin in action (`FIELD.CPP:82` records `sizeof(data)`).
	{
		FieldClass cpp("lng1", (int32_t)0x01020304);
		void * rust = cnc_field_td_create_i32((uint8_t const *)"lng1", 0x01020304);
		check(cnc_field_td_size(rust) == 4, "the Rust long field is four bytes wide", index);
		// The C++ field's size is read from its own image, at offset 6.
		uint8_t image[32];
		std::memcpy(image, &cpp, sizeof(FieldClass));
		check((image[6] | (image[7] << 8)) == 4, "the C++ long field is four bytes wide", index);
		cnc_field_td_destroy(rust);
		index++;
	}

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
