// Differential test: PacketClass from TIBERIANDAWN/PACKET.CPP vs the cpp2rust
// translation.
//
// `PacketClass` is the COMMS wire packet: a linked list of `FieldClass` entries
// with a four-byte header (`PACKET.CPP:103-108` read, `202-205` written),
// serialised to (and parsed back from) the network order the game's comms API
// speaks. Both halves of that round trip are here,
// because each has its own way of being wrong:
//
//   * `Create_Comms_Packet` (`PACKET.CPP:173-250`) walks the field list and
//     writes the header, each field's eight-byte record (`221`, the
//     `FIELD_HEADER_SIZE` image of `FIELD.H:40`), the value (`227`), and the
//     dword-alignment pad (`233-241`) -- so wrong pad arithmetic, or a field
//     written in host order instead of network order (the `Host_To_Net` at
//     `216`, undone at `244`), changes the bytes without changing the field
//     count;
//   * the parse constructor (`PACKET.CPP:97-160`) reads that stream back,
//     allocating a field and its value for each entry (`127`, `136`, the pad
//     at `142-143`) -- so a header offset or a pad miscount shifts every
//     following field.
//
// The same packet is built on both sides, and then the two wire forms are
// compared byte for byte. That is the strongest form of the test: the shipped
// list surgery (`Add_Field` *prepends*, `PACKET.CPP:79-83`) means the wire
// order is the reverse of the order the fields were added in, and a side that
// appends would produce the same field count with different bytes.
//
// The parse is then driven from the C++ side's wire form on the Rust side, so
// one implementation writes and the other reads over the same bytes.
//
// This is the Tiberian Dawn copy -- the only live PACKET.CPP (the Red Alert
// one compiles itself out with `#if (0)`); the RA twin harness is
// `packet_diff.cpp`.
//
// Build (from the repository root):
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/packet_td \
//     -Icpp/win32shim -Icpp/harness \
//     cpp/harness/packet_td_diff.cpp cpp/extracted/packet_td/packet.cpp \
//     cpp/extracted/packet_td/field.cpp rust/target/release/libcnc_packet_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_packet_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>

// The count, the id and the field list are private in the shipped class, and
// they are exactly what the Rust side exposes -- so this translation unit
// compiles the closure with the access specifier lifted. It changes neither the
// layout nor the mangling, and only this unit sees it.
#define private public
#include "packet.h"
#include "field.h"
#undef private

#include "mixsample.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_packet_td_create(short id);
void *cnc_packet_td_parse(void const *bytes, int len);
void cnc_packet_td_destroy(void *handle);
short cnc_packet_td_id(void const *handle);
int cnc_packet_td_field_count(void const *handle);
int cnc_packet_td_field_id(void const *handle, int index, unsigned char *out);
int cnc_packet_td_field_header(void const *handle, int index,
                            unsigned short *data_type, unsigned short *size);
int cnc_packet_td_field_data(void const *handle, int index, unsigned char *out,
                          int capacity);
int cnc_packet_td_to_comms(void const *handle, unsigned char *out, int capacity,
                        int *size);
int cnc_packet_td_wire_size(void const *handle);
int cnc_packet_td_find(void const *handle, unsigned char const *id);
void cnc_packet_td_add_i8(void *h, unsigned char const *id, char data);
void cnc_packet_td_add_u8(void *h, unsigned char const *id, unsigned char data);
void cnc_packet_td_add_i16(void *h, unsigned char const *id, short data);
void cnc_packet_td_add_u16(void *h, unsigned char const *id, unsigned short data);
void cnc_packet_td_add_i32(void *h, unsigned char const *id, int data);
void cnc_packet_td_add_u32(void *h, unsigned char const *id, unsigned int data);
void cnc_packet_td_add_string(void *h, unsigned char const *id, char const *data);
void cnc_packet_td_add_chunk(void *h, unsigned char const *id,
                          unsigned char const *data, int len);
int cnc_packet_td_get_i8(void const *h, unsigned char const *id, char *out);
int cnc_packet_td_get_u8(void const *h, unsigned char const *id, unsigned char *out);
int cnc_packet_td_get_i16(void const *h, unsigned char const *id, short *out);
int cnc_packet_td_get_u16(void const *h, unsigned char const *id, unsigned short *out);
int cnc_packet_td_get_i32(void const *h, unsigned char const *id, int *out);
int cnc_packet_td_get_u32(void const *h, unsigned char const *id, unsigned int *out);
int cnc_packet_td_get_chunk(void const *h, unsigned char const *id,
                         unsigned char *out, int capacity, int *len);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// One field, as the harness adds it: a four-character id, its data type and
/// its value bytes.
struct Spec {
	unsigned char id[4];
	int type;
	std::vector<uint8_t> value;
};

Spec spec(char const *id, int type, std::vector<uint8_t> value) {
	Spec s;
	std::memcpy(s.id, id, 4);
	s.type = type;
	s.value = value;
	return s;
}

/// Add one field to the C++ side.
void cpp_add(PacketClass &p, Spec const &s) {
	switch (s.type) {
		case 1: p.Add_Field((char *)s.id, *(char const *)s.value.data()); break;
		case 2: p.Add_Field((char *)s.id, *(unsigned char const *)s.value.data()); break;
		case 3: {
			short v;
			std::memcpy(&v, s.value.data(), 2);
			p.Add_Field((char *)s.id, v);
			break;
		}
		case 4: {
			unsigned short v;
			std::memcpy(&v, s.value.data(), 2);
			p.Add_Field((char *)s.id, v);
			break;
		}
		case 5: {
			int32_t v;
			std::memcpy(&v, s.value.data(), 4);
			p.Add_Field((char *)s.id, v);
			break;
		}
		case 6: {
			uint32_t v;
			std::memcpy(&v, s.value.data(), 4);
			p.Add_Field((char *)s.id, v);
			break;
		}
		case 7: {
			// A string field: the value is the bytes the constructor measures.
			p.Add_Field((char *)s.id, (char *)s.value.data());
			break;
		}
		default: {
			p.Add_Field((char *)s.id, (void *)s.value.data(), (int)s.value.size());
			break;
		}
	}
}

/// Add the same field to the Rust side.
void rust_add(void *h, Spec const &s) {
	switch (s.type) {
		case 1: cnc_packet_td_add_i8(h, s.id, *(char const *)s.value.data()); break;
		case 2: cnc_packet_td_add_u8(h, s.id, *(unsigned char const *)s.value.data()); break;
		case 3: {
			short v;
			std::memcpy(&v, s.value.data(), 2);
			cnc_packet_td_add_i16(h, s.id, v);
			break;
		}
		case 4: {
			unsigned short v;
			std::memcpy(&v, s.value.data(), 2);
			cnc_packet_td_add_u16(h, s.id, v);
			break;
		}
		case 5: {
			int v;
			std::memcpy(&v, s.value.data(), 4);
			cnc_packet_td_add_i32(h, s.id, v);
			break;
		}
		case 6: {
			unsigned int v;
			std::memcpy(&v, s.value.data(), 4);
			cnc_packet_td_add_u32(h, s.id, v);
			break;
		}
		case 7: {
			char text[64] = {0};
			std::memcpy(text, s.value.data(),
			            std::min(sizeof(text) - 1, s.value.size()));
			cnc_packet_td_add_string(h, s.id, text);
			break;
		}
		default: {
			cnc_packet_td_add_chunk(h, s.id, s.value.data(), (int)s.value.size());
			break;
		}
	}
}

/// Both sides over one packet: the same fields, the same wire form, and the
/// parse of the C++ side's wire form on the Rust side.
void compare_packet(std::vector<Spec> const &specs, short id, int &index) {
	// --- Build both sides.
	PacketClass cpp(id);
	void *rust = cnc_packet_td_create(id);
	for (Spec const & s : specs) {
		cpp_add(cpp, s);
		rust_add(rust, s);
	}

	check(cnc_packet_td_id(rust) == cpp.ID, "the packet id agrees", index);
	index++;

	// The C++ field list, in the order the destructor walks it.
	std::vector<FieldClass *> cfields;
	for (FieldClass *f = cpp.Head; f; f = f->Next) cfields.push_back(f);
	check((int)cfields.size() == cnc_packet_td_field_count(rust),
	      "the field count agrees", index);
	index++;

	// --- The wire form, byte for byte.
	int csize = 0;
	char *cwire = cpp.Create_Comms_Packet(csize);
	int rsize = 0;
	std::vector<uint8_t> rbuf(csize > 0 ? csize + 64 : 512, 0);
	int rlen = cnc_packet_td_to_comms(rust, rbuf.data(), (int)rbuf.size(), &rsize);
	check(rlen == csize && std::memcmp(rbuf.data(), cwire, csize) == 0,
	      "the wire form is byte for byte identical", index);
	check(cnc_packet_td_wire_size(rust) == csize,
	      "the Rust size walk matches the bytes", index);
	index++;

	// --- The parse of the C++ side's wire form, on the Rust side.
	void *rparsed = cnc_packet_td_parse(cwire, csize);
	check(cnc_packet_td_id(rparsed) == id, "the parse reads the packet id", index);
	check(cnc_packet_td_field_count(rparsed) == (int)cfields.size(),
	      "the parse reads every field", index);
	index++;

	// The shipped `Add_Field` prepends, so the parse (which prepends too)
	// yields the reverse of the C++ list order -- the comparison is by id.
	for (size_t i = 0; i < cfields.size(); i++) {
		FieldClass *cf = cfields[cfields.size() - 1 - i];
		unsigned char rid[4] = {0, 0, 0, 0};
		bool ok = cnc_packet_td_field_id(rparsed, (int)i, rid) != 0;
		check(ok && std::memcmp(rid, cf->ID, 4) == 0,
		      "the parsed id matches", (int)i);
		unsigned short rtype = 0, rsz = 0;
		ok = cnc_packet_td_field_header(rparsed, (int)i, &rtype, &rsz) != 0;
		check(ok && rtype == cf->DataType && rsz == cf->Size,
		      "the parsed header matches", (int)i);
		std::vector<uint8_t> rdata(std::max<int>(1, rsz), 0);
		cnc_packet_td_field_data(rparsed, (int)i, rdata.data(), rsz);
		check(rsz == 0 || std::memcmp(rdata.data(), cf->Data, rsz) == 0,
		      "the parsed value matches", (int)i);
	}

	// The getters, over the parsed packet: the C++ side reads its own fields,
	// the Rust side reads the same wire form.
	for (Spec const & s : specs) {
		FieldClass *cf = nullptr;
		for (FieldClass *f = cpp.Head; f; f = f->Next) {
			if (std::memcmp(f->ID, s.id, 4) == 0) { cf = f; break; }
		}
		check(cf != nullptr, "the field is in the packet", index);
		if (!cf) continue;
		switch (s.type) {
			case 1: {
				char cv = *(char *)cf->Data, rv = 0;
				bool cok = cpp.Get_Field((char *)s.id, cv);
				bool rok = cnc_packet_td_get_i8(rparsed, s.id, &rv) != 0;
				check(cok == rok && cv == rv, "get char agrees", index);
				break;
			}
			case 4: {
				uint16_t cv = 0, rv = 0;
				bool cok = cpp.Get_Field((char *)s.id, cv);
				bool rok = cnc_packet_td_get_u16(rparsed, s.id, &rv) != 0;
				check(cok == rok && cv == rv, "get ushort agrees", index);
				break;
			}
			case 5: {
				int32_t cv = 0;
				int rv = 0;
				bool cok = cpp.Get_Field((char *)s.id, cv);
				bool rok = cnc_packet_td_get_i32(rparsed, s.id, &rv) != 0;
				check(cok == rok && (int)cv == rv, "get long agrees", index);
				break;
			}
			case 7: {
				char cbuf[64] = {0}, rbuf2[64] = {0};
				bool cok = cpp.Get_Field((char *)s.id, cbuf);
				int rlen2 = 0;
				bool rok = cnc_packet_td_get_chunk(rparsed, s.id,
				                                (unsigned char *)rbuf2,
				                                sizeof(rbuf2), &rlen2) != 0;
				check(cok == rok && std::strcmp(cbuf, rbuf2) == 0,
				      "get string agrees", index);
				break;
			}
			default: break;
		}
		index++;
	}

	// A second round trip on the Rust side keeps the field set.
	int second = 0;
	std::vector<uint8_t> again(csize + 64, 0);
	cnc_packet_td_to_comms(rparsed, again.data(), (int)again.size(), &second);
	void *twice = cnc_packet_td_parse(again.data(), second);
	check(cnc_packet_td_field_count(twice) == (int)cfields.size(),
	      "the second round trip keeps the field count", index);
	cnc_packet_td_destroy(twice);
	index++;

	if (cwire) std::free(cwire);
	cnc_packet_td_destroy(rparsed);
	cnc_packet_td_destroy(rust);
}

/// A packet of every data type the wire carries.
std::vector<Spec> specs_every_type() {
	std::vector<Spec> out;
	out.push_back(spec("byt1", 1, {0x7f}));
	out.push_back(spec("ubt1", 2, {0xfa}));
	int16_t sh = -300;
	out.push_back(spec("sh01", 3,
	                  std::vector<uint8_t>((uint8_t *)&sh, (uint8_t *)&sh + 2)));
	uint16_t us = 60000;
	out.push_back(spec("us01", 4,
	                  std::vector<uint8_t>((uint8_t *)&us, (uint8_t *)&us + 2)));
	int32_t ln = -123456;
	out.push_back(spec("ln01", 5,
	                  std::vector<uint8_t>((uint8_t *)&ln, (uint8_t *)&ln + 4)));
	uint32_t ul = 4000000000u;
	out.push_back(spec("ul01", 6,
	                  std::vector<uint8_t>((uint8_t *)&ul, (uint8_t *)&ul + 4)));
	out.push_back(spec("str1", 7, {'h', 'e', 'l', 'l', 'o', '\0'}));
	out.push_back(spec("chk1", 20, {'t', 'w', 'e', 'l', 'v', 'e', ' ', 'b', 'y', 't'}));
	return out;
}

/// Asset bytes from the install, for a chunk field that is not a repeated byte.
std::vector<uint8_t> asset_bytes(std::string &path_out) {
	std::string dir = cnc_assets::SteamDataDir() + "/TIBERIAN_DAWN/CD1";
	path_out = dir + "/GENERAL.MIX";
	std::vector<uint8_t> file;
	if (!cnc_assets::ReadFile(path_out.c_str(), file)) return file;
	if (file.size() < 6) return file;
	uint16_t count = (uint16_t)(file[0] | (file[1] << 8));
	size_t header = 6 + (size_t)count * 12;
	if (header >= file.size()) return file;
	size_t end = std::min(header + 4096, file.size());
	return std::vector<uint8_t>(file.begin() + header, file.begin() + end);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> a packet of every data type\n");
	compare_packet(specs_every_type(), 0x1234, index);

	std::printf("==> the installed game's bytes, as a chunk field\n");
	{
		std::string path;
		std::vector<uint8_t> blob = asset_bytes(path);
		if (blob.empty()) {
			std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n",
			            path.c_str());
		} else {
			std::vector<Spec> one;
			one.push_back(spec("blb1", 20, blob));
			compare_packet(one, 0x0abc, index);
			std::printf("  %zu asset bytes  ok\n", blob.size());
		}
	}

	std::printf("==> a single field, and a dozen\n");
	{
		int32_t v = 0x01020304;
		std::vector<Spec> one;
		one.push_back(spec("num1", 5,
		                  std::vector<uint8_t>((uint8_t *)&v, (uint8_t *)&v + 4)));
		compare_packet(one, 1, index);

		std::vector<Spec> many;
		for (int i = 0; i < 12; i++) {
			char id[5];
			std::snprintf(id, sizeof(id), "f%03d", i);
			many.push_back(spec(id, 5, {(uint8_t)i, 0, 0, 0}));
		}
		compare_packet(many, 7, index);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}