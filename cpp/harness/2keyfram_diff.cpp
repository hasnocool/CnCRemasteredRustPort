// Differential test: keyframe interpolation from REDALERT/2KEYFRAM.CPP vs the
// cpp2rust translation.
//
// The unit is the frame builder behind every keyframe-compressed shape. The
// shipped arithmetic that this harness pins:
//
// * `unsigned long` is four bytes. Read as this host's eight-byte
//   `unsigned long`, the offsets array is `[u64; 7]` and every offset entry is
//   8 bytes, so the frame table is misread. The extraction pins it to
//   `uint32_t`; the first section below proves the translated offsets are
//   four-byte entries by checking a frame at an offset only a 4-byte table can
//   reach.
// * `buffsize` is `unsigned short`: `width * height` truncates to 16 bits.
// * `framenumber >= keyfr->frames` answers 0, and so do null `dataptr` /
//   `buffptr`.
// * a `KF_KEYFRAME` frame is LCW-compressed; a `KF_KEYDELTA` frame is a key
//   frame plus one XOR delta; a `KF_DELTA` frame starts from its base key
//   frame and applies the target's delta plus the deltas the replay loop
//   reaches. Measured: a two-delta target answers `key ^ d2 ^ d1`, one
//   application of each, not a double application of the target delta.
//
// The closure's LCW decoder is the shipped `REDALERT/LCWUNCMP.CPP`, compiled
// beside the extraction. `Apply_XOR_Delta` is the portable spelling of the
// shipped MASM state machine (`2keyframstub.cpp`). The Rust side routes LCW to
// the already-migrated `cnc_lcwuncmp` and carries its own spelling of the
// delta machine.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "2keyfram.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_2keyfram_set_use_big_shape_buffer(int enabled);
int cnc_2keyfram_use_big_shape_buffer(void);
uint32_t cnc_2keyfram_build_frame(uint32_t const *dataptr, unsigned short framenumber,
                                  void *buffptr);
int cnc_2keyfram_last_frame_length(void);
unsigned cnc_2keyfram_frame_count(void const *data);
unsigned cnc_2keyfram_frame_x(void const *data);
unsigned cnc_2keyfram_frame_y(void const *data);
unsigned cnc_2keyfram_frame_width(void const *data);
unsigned cnc_2keyfram_frame_height(void const *data);
int cnc_2keyfram_frame_palette(void const *data, void *palette);
void cnc_2keyfram_reset_theater_shapes(void);
void cnc_2keyfram_disable_uncompressed_shapes(void);
void cnc_2keyfram_enable_uncompressed_shapes(void);
void cnc_2keyfram_check_use_compressed_shapes(void);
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

using Bytes = std::vector<unsigned char>;

void put_u16(Bytes &b, size_t at, unsigned v) {
	b[at] = (unsigned char)v;
	b[at + 1] = (unsigned char)(v >> 8);
}

void put_u24(Bytes &b, size_t at, unsigned v) {
	b[at] = (unsigned char)v;
	b[at + 1] = (unsigned char)(v >> 8);
	b[at + 2] = (unsigned char)(v >> 16);
}

// A keyframe block's frame table: one entry is 8 bytes and starts at
// 14 + 8*frame.
size_t entry_at(size_t frame) { return 14 + 8 * frame; }

void frame_header(Bytes &b, unsigned frames, unsigned width, unsigned height,
                  unsigned flags) {
	b.assign(14 + 8 * frames, 0);
	put_u16(b, 0, frames);
	put_u16(b, 6, width);
	put_u16(b, 8, height);
	put_u16(b, 12, flags);
}

// Append a stream and answer its offset.
size_t append(Bytes &b, Bytes const &stream) {
	size_t at = b.size();
	b.insert(b.end(), stream.begin(), stream.end());
	return at;
}

// LCW's "copy n literal bytes" command, split into 63-byte pieces, then the
// end marker. The decoder this unit reaches has no other requirement.
Bytes lcw_literals(Bytes const &raw) {
	Bytes out;
	size_t i = 0;
	while (i < raw.size()) {
		size_t n = raw.size() - i;
		if (n > 63) n = 63;
		out.push_back((unsigned char)(0x80 | n));
		out.insert(out.end(), raw.begin() + i, raw.begin() + i + n);
		i += n;
	}
	out.push_back(0x80);
	return out;
}

// A short dump: opcode = count, then one XOR byte per count.
Bytes xor_dump(unsigned count, unsigned char value) {
	Bytes out;
	out.push_back((unsigned char)count);
	out.resize(1 + count, value);
	out.push_back((unsigned char)0x80);   // stop: escape, word 0
	out.push_back(0);
	out.push_back(0);
	return out;
}

// A short run: 0x00, count, value.
Bytes xor_run(unsigned count, unsigned char value) {
	Bytes out;
	out.push_back(0);
	out.push_back((unsigned char)count);
	out.push_back(value);
	out.push_back((unsigned char)0x80);   // stop: escape, word 0
	out.push_back(0);
	out.push_back(0);
	return out;
}

struct Snapshot {
	uint32_t ret_c;
	uint32_t ret_r;
	int length_c;
	int length_r;
	Bytes out_c;
	Bytes out_r;
};

// Run a frame on both sides with the same input and a distinct output buffer.
Snapshot build_both(Bytes &block, unsigned short frame, size_t out_size) {
	Snapshot s;
	s.out_c.assign(out_size, 0xAA);
	s.out_r.assign(out_size, 0xAA);
	UseBigShapeBuffer = false;
	cnc_2keyfram_set_use_big_shape_buffer(0);
	s.ret_c = Build_Frame(block.data(), frame, s.out_c.data());
	s.ret_r = cnc_2keyfram_build_frame((uint32_t const *)block.data(), frame,
	                                   s.out_r.data());
	s.length_c = Get_Last_Frame_Length();
	s.length_r = cnc_2keyfram_last_frame_length();
	return s;
}

void check_snapshot(Snapshot const &s, char const *what, int &index) {
	check_eq((long)s.length_c, (long)s.length_r, what, index++);
	check(s.out_c == s.out_r, what, index++);
}

void case_keyframes() {
	std::printf("==> key frames, frame indexing, and the four-byte offset table\n");
	Bytes raw0 = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11};
	Bytes raw1 = {11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0};
	Bytes block;
	frame_header(block, 2, 4, 3, 0);
	Bytes key0 = lcw_literals(raw0);
	Bytes key1 = lcw_literals(raw1);
	// Fill the header and frame table first, then append both streams.
	block.resize(entry_at(2), 0);
	size_t off0 = append(block, key0);
	size_t off1 = append(block, key1);
	put_u24(block, entry_at(0), off0);
	block[entry_at(0) + 3] = 0x80;
	put_u24(block, entry_at(1), off1);
	block[entry_at(1) + 3] = 0x80;

	int index = 0;
	Snapshot a = build_both(block, 0, 12);
	check_snapshot(a, "frame 0 is the first key frame", index);
	check(a.out_c == raw0, "frame 0 pixels", index++);
	check_eq(0, (long)a.length_c, "the cache is off, so no cached length", index++);

	Snapshot b = build_both(block, 1, 12);
	check_snapshot(b, "frame 1 is the second key frame", index);
	check(b.out_c == raw1, "frame 1 pixels", index++);
	check_eq(0, (long)b.length_c, "second key frame length", index++);

	// The first invalid frame number is the frame count itself.
	Snapshot c = build_both(block, 2, 12);
	check_eq(0, (long)c.ret_c, "frame == count answers 0 (C++)", index++);
	check_eq(0, (long)c.ret_r, "frame == count answers 0 (Rust)", index++);
	check(c.out_c == c.out_r, "out-of-range frame leaves the buffer alone", index++);

	// The four-byte table: entry 1 begins at byte 22. An eight-byte table would
	// read entry 1 at byte 30, which is inside key0's stream and not a valid
	// offset. The frame-1 answer above is the proof.
	check_eq(22, (long)entry_at(1), "a frame entry is eight bytes at byte 22", index++);

	// Getters read the same header.
	check_eq(2, (long)cnc_2keyfram_frame_count(block.data()), "frame count", index++);
	check_eq(4, (long)cnc_2keyfram_frame_width(block.data()), "frame width", index++);
	check_eq(3, (long)cnc_2keyfram_frame_height(block.data()), "frame height", index++);
	check_eq(2, (long)Get_Build_Frame_Count(block.data()), "frame count (C++)", index++);
	check_eq(4, (long)Get_Build_Frame_Width(block.data()), "frame width (C++)", index++);
}

void case_keydelta() {
	std::printf("==> key delta: one LCW key frame and one XOR delta\n");
	Bytes raw = {0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80,
	             0x90, 0xA0, 0xB0, 0xC0};
	Bytes block;
	frame_header(block, 1, 4, 3, 0);
	block.resize(entry_at(1), 0);
	size_t key_off = append(block, lcw_literals(raw));
	size_t delta_off = append(block, xor_dump(4, 0xFF));
	put_u24(block, entry_at(0), delta_off);
	block[entry_at(0) + 3] = 0x40;                 // KF_KEYDELTA
	put_u24(block, entry_at(0) + 4, key_off);      // key data offset

	int index = 20;
	Snapshot s = build_both(block, 0, 12);
	check_snapshot(s, "key delta output", index);
	Bytes want = raw;
	for (int i = 0; i < 4; i++) want[i] ^= 0xFF;
	check(s.out_c == want, "the short dump touches the first four bytes", index++);
	check_eq(0, (long)s.length_c, "a key delta leaves Length at zero", index++);
}

void case_delta_replay() {
	std::printf("==> delta replay: each delta is applied once\n");
	Bytes raw = {0x80, 0, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12};
	Bytes block;
	frame_header(block, 3, 4, 3, 0);
	block.resize(entry_at(3), 0);
	size_t key_off = append(block, lcw_literals(raw));
	size_t d1_off = append(block, xor_run(4, 0x55));
	size_t d2_off = append(block, xor_dump(2, 0x0F));

	// Base frame 0: the key stream and the key data offset. Its entry's
	// offsets[2] is frame 1's first word; offsets[4] is frame 2's.
	put_u24(block, entry_at(0), key_off);
	block[entry_at(0) + 3] = 0x80;
	put_u24(block, entry_at(0) + 4, key_off);

	// Frame 1: a delta of the base. Its first word is base offsets[2].
	put_u24(block, entry_at(1), d1_off);
	block[entry_at(1) + 3] = 0x20;
	put_u24(block, entry_at(1) + 4, 0);

	// Frame 2: a delta of frame 0. Its first word is base offsets[4].
	put_u24(block, entry_at(2), d2_off);
	block[entry_at(2) + 3] = 0x20;
	put_u24(block, entry_at(2) + 4, 0);

	int index = 40;
	Snapshot s = build_both(block, 2, 12);
	check_snapshot(s, "delta replay output", index);

	// Measured off the shipped function: d2 (the target's own delta) is applied
	// once, and the replay loop applies d1 once. The first two bytes therefore
	// carry both XOR values and the next two only d1's run.
	Bytes want = raw;
	for (int i = 0; i < 2; i++) want[i] ^= 0x0F;
	for (int i = 0; i < 4; i++) want[i] ^= 0x55;
	check(s.out_c == want, "the target delta applies once, then the replay delta", index++);
	check_eq(0, (long)s.length_c, "a delta frame leaves Length at zero", index++);
}

void case_edges_and_palette() {
	std::printf("==> null inputs, empty blocks, palette, widths, and the cache flag\n");
	int index = 60;
	Bytes empty(32, 0);
	UseBigShapeBuffer = false;
	cnc_2keyfram_set_use_big_shape_buffer(0);
	check_eq(0, (long)Build_Frame(NULL, 0, empty.data()), "null data (C++)", index++);
	check_eq(0, (long)cnc_2keyfram_build_frame(NULL, 0, empty.data()), "null data (Rust)", index++);
	check_eq(0, (long)Build_Frame(empty.data(), 0, NULL), "null buffer (C++)", index++);
	check_eq(0, (long)cnc_2keyfram_build_frame((uint32_t const *)empty.data(), 0, NULL),
	         "null buffer (Rust)", index++);
	check_eq(0, (long)Build_Frame(empty.data(), 1, empty.data()), "zero frames (C++)", index++);
	check_eq(0, (long)cnc_2keyfram_build_frame((uint32_t const *)empty.data(), 1, empty.data()),
	         "zero frames (Rust)", index++);
	check_eq(0, (long)Get_Build_Frame_Count(NULL), "null count (C++)", index++);
	check_eq(0, (long)cnc_2keyfram_frame_count(NULL), "null count (Rust)", index++);

	// The palette lives after the offset table: (4 << 1) * frames + 16 + 14.
	Bytes pal_block(14 + 8 + 16 + 768, 0);
	put_u16(pal_block, 0, 1);
	put_u16(pal_block, 12, 1);            // flags & 1: the palette follows
	for (int i = 0; i < 768; i++) pal_block[14 + 8 + 16 + i] = (unsigned char)(i * 7);
	Bytes pal_c(768, 0), pal_r(768, 0);
	bool pc = Get_Build_Frame_Palette(pal_block.data(), pal_c.data());
	int pr = cnc_2keyfram_frame_palette(pal_block.data(), pal_r.data());
	check(pc && pr != 0, "both sides answer a palette", index++);
	check(pal_c == pal_r, "the palette bytes match", index++);
	check_eq(0, (long)pal_c[0], "palette starts at zero", index++);
	check_eq(5 * 7, (long)pal_c[5], "palette byte 5", index++);
	check_eq(767 * 7 & 0xFF, (long)pal_c[767], "palette last byte", index++);

	// The cache flag is settable through the same entry points.
	Check_Use_Compressed_Shapes();
	cnc_2keyfram_check_use_compressed_shapes();
	check(UseBigShapeBuffer == true, "C++ cache enabled", index++);
	check(cnc_2keyfram_use_big_shape_buffer() != 0, "Rust cache enabled", index++);
	Disable_Uncompressed_Shapes();
	cnc_2keyfram_disable_uncompressed_shapes();
	check(UseBigShapeBuffer == false, "C++ cache disabled", index++);
	check(cnc_2keyfram_use_big_shape_buffer() == 0, "Rust cache disabled", index++);
	Enable_Uncompressed_Shapes();
	cnc_2keyfram_enable_uncompressed_shapes();
	check(UseBigShapeBuffer == true, "C++ cache restored", index++);
	check(cnc_2keyfram_use_big_shape_buffer() != 0, "Rust cache restored", index++);
	Disable_Uncompressed_Shapes();
	cnc_2keyfram_disable_uncompressed_shapes();
}

} // namespace

int main() {
	int index = 0;
	std::printf("==> keyframe header accessors\n");
	{
		// A header whose fields differ from each other, so a swapped read is
		// caught.
		Bytes h(14, 0);
		put_u16(h, 0, 7);
		put_u16(h, 2, 0x1234);
		put_u16(h, 4, 0x5678);
		put_u16(h, 6, 40);
		put_u16(h, 8, 30);
		put_u16(h, 10, 1199);
		put_u16(h, 12, 1);
		check_eq(7, (long)cnc_2keyfram_frame_count(h.data()), "count", index++);
		check_eq(0x1234, (long)cnc_2keyfram_frame_x(h.data()), "x", index++);
		check_eq(0x5678, (long)cnc_2keyfram_frame_y(h.data()), "y", index++);
		check_eq(40, (long)cnc_2keyfram_frame_width(h.data()), "width", index++);
		check_eq(30, (long)cnc_2keyfram_frame_height(h.data()), "height", index++);
		check_eq(7, (long)Get_Build_Frame_Count(h.data()), "count (C++)", index++);
		check_eq(0x1234, (long)Get_Build_Frame_X(h.data()), "x (C++)", index++);
		check_eq(0x5678, (long)Get_Build_Frame_Y(h.data()), "y (C++)", index++);
		check_eq(40, (long)Get_Build_Frame_Width(h.data()), "width (C++)", index++);
		check_eq(30, (long)Get_Build_Frame_Height(h.data()), "height (C++)", index++);
	}

	case_keyframes();
	case_keydelta();
	case_delta_replay();
	case_edges_and_palette();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}