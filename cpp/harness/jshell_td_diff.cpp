// Differential test: the graphics/file shell from TIBERIANDAWN/JSHELL.CPP vs
// the cpp2rust translation.
//
// The shipped arithmetic this harness pins:
//
// * `Small_Icon` reads nine fixed byte offsets inside a 24x24 icon: 4+4*24
//   through 20+20*24, in row-major order. The icon number is first remapped
//   through the set's `Map` byte, then scaled by 24*24. A first reading that
//   treats `Map` as identity or forgets the 576-byte stride answers the wrong
//   nine bytes and never fails to compile.
// * `Set_Window` truncates X and width with `>> 3` but stores Y and height
//   untouched.
// * `Translucent_Table_Size` is `256 + 256*count`, the remap table plus one
//   fade table per control.
// * `Build_Translucent_Table` fills the first 256 bytes with 0xFF, stamps each
//   control's `SourceColor` with its index, then writes one 256-byte fade
//   table per control at stride 256.
// * `Conquer_Build_Translucent_Table` keeps index 0 black, sweeps 1..239 into
//   the 16-entry exception range 240..255, then fills 240..255 with
//   themselves. With `Fading == 0` the sweep answers 240 for a low index, not
//   the index itself.
// * `Load_Uncompress` reads a `u16` size, a `CompHeaderType`, the reserved
//   `Skip` bytes, and then `size - sizeof(header) - skip` body bytes; the
//   decompressed answer is the header's `Size`. NOCOMPRESS copies, LCW decodes
//   through the already-migrated `cnc_lcwuncmp`.
//
// The closure's file/buffer seams are the de-virtualised stub classes in
// `cpp/extracted/jshell_td/jshellstub.h`, shared by both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "jshell.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_jshell_td_small_icon(void const *iconptr, int iconnum);
void cnc_jshell_td_set_window(int window, int x, int y, int w, int h);
int cnc_jshell_td_window_entry(int window, int index);
void cnc_jshell_td_reset_window_list(void);
int cnc_jshell_td_translucent_table_size(int count);
int cnc_jshell_td_build_translucent_table(void const *palette,
                                          TLucentType const *control,
                                          int count, void *buffer);
int cnc_jshell_td_conquer_build_translucent_table(void const *palette,
                                                  TLucentType const *control,
                                                  int count, void *buffer);
int cnc_jshell_td_load_uncompress(unsigned char const *file_data, int file_len,
                                  unsigned char *uncomp, int uncomp_len,
                                  unsigned char *dest, int dest_len,
                                  unsigned char *reserved, int reserved_len);
int cnc_jshell_td_load_uncompress_same_buffer(unsigned char const *file_data,
                                              int file_len, unsigned char *buffer,
                                              int buffer_len,
                                              unsigned char *reserved,
                                              int reserved_len);
unsigned char *cnc_jshell_td_load_alloc_data(unsigned char const *file_data,
                                             int file_len, int *out_len);
void cnc_jshell_td_free(unsigned char *ptr, int len);
int cnc_jshell_td_running_as_dll(void);
void cnc_jshell_td_set_running_as_dll(int value);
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

// The nine shipped source offsets, row-major. Hard-coded here as well as in
// the translation: if either moves, the harness disagrees with itself.
size_t icon_offset(int index) {
	static const size_t offsets[9] = {
		4 + 4 * 24, 12 + 4 * 24, 20 + 4 * 24,
		4 + 12 * 24, 12 + 12 * 24, 20 + 12 * 24,
		4 + 20 * 24, 12 + 20 * 24, 20 + 20 * 24,
	};
	return offsets[index];
}

// --- Small_Icon -----------------------------------------------------------

void case_small_icon() {
	std::printf("==> Small_Icon: the nine fixed offsets and the 576-byte stride\n");
	unsigned char map[4] = {2, 0, 1, 3};
	const size_t icon_bytes = 24 * 24;
	Bytes icons(4 * icon_bytes);
	for (size_t i = 0; i < icons.size(); i++) {
		icons[i] = (unsigned char)((i * 7 + 3) & 0xFF);
	}

	IControl_Type control;
	std::memset(&control, 0, sizeof(control));
	control.Icons = icons.data();
	control.Map = map;

	int index = 0;
	for (int iconnum = 0; iconnum < 4; iconnum++) {
		unsigned char const *c = (unsigned char const *)Small_Icon(&control, iconnum);
		unsigned char const *r =
			(unsigned char const *)cnc_jshell_td_small_icon(&control, iconnum);
		check(std::memcmp(c, r, 9) == 0, "the two 3x3 answers agree", index++);

		int mapped = map[iconnum];
		for (int k = 0; k < 9; k++) {
			check_eq(c[k], icons[(size_t)mapped * icon_bytes + icon_offset(k)],
			         "the C++ byte is the shipped source offset", index++);
			check_eq(r[k], icons[(size_t)mapped * icon_bytes + icon_offset(k)],
			         "the Rust byte is the shipped source offset", index++);
		}
	}

	// A null set answers the unchanged static buffer on both sides.
	unsigned char const *c0 = (unsigned char const *)Small_Icon(0, 0);
	unsigned char const *r0 = (unsigned char const *)cnc_jshell_td_small_icon(0, 0);
	check(std::memcmp(c0, r0, 9) == 0, "a null set answers the static buffer",
	      index++);
}

// --- Set_Window / WindowList ---------------------------------------------

void case_set_window() {
	std::printf("==> Set_Window: X and width truncate, Y and height do not\n");
	cnc_jshell_td_reset_window_list();
	std::memset(WindowList, 0, sizeof(WindowList));

	struct Row { int window, x, y, w, h; };
	Row rows[] = {
		{0, 0, 0, 0, 0},
		{1, 17, 9, 23, 11},
		{3, -1, -2, 255, 65535},
		{7, 8, 8, 8, 8},
	};
	int index = 0;
	for (Row const &row : rows) {
		Set_Window(row.window, row.x, row.y, row.w, row.h);
		cnc_jshell_td_set_window(row.window, row.x, row.y, row.w, row.h);
		for (int i = 0; i < 8; i++) {
			check_eq(WindowList[row.window][i],
			         cnc_jshell_td_window_entry(row.window, i),
			         "the stored window element agrees", index++);
		}
		check_eq(WindowList[row.window][WINDOWX], row.x >> 3,
		         "X is truncated", index++);
		check_eq(WindowList[row.window][WINDOWWIDTH], row.w >> 3,
		         "width is truncated", index++);
		check_eq(WindowList[row.window][WINDOWY], row.y,
		         "Y is stored whole", index++);
		check_eq(WindowList[row.window][WINDOWHEIGHT], row.h,
		         "height is stored whole", index++);
	}
}

// --- translucent tables ---------------------------------------------------

Bytes identity_palette() {
	Bytes palette(768);
	for (int i = 0; i < 768; i++) palette[i] = (unsigned char)((i * 5 + 1) & 0xFF);
	return palette;
}

void case_table_size() {
	std::printf("==> Translucent_Table_Size: 256 + 256*count\n");
	int index = 0;
	int counts[] = {0, 1, 3, 10, -1};
	for (int count : counts) {
		long c = Translucent_Table_Size(count);
		long r = cnc_jshell_td_translucent_table_size(count);
		check_eq(c, 256 + 256 * (long)count, "the C++ size is 256+256*count",
		         index++);
		check_eq(c, r, "the two sizes agree", index++);
	}
}

void case_build_tables() {
	std::printf("==> the two translucent table builders\n");
	Bytes palette = identity_palette();
	TLucentType control[3];
	std::memset(control, 0, sizeof(control));
	control[0].SourceColor = 0;
	control[0].DestColor = 1;
	control[0].Fading = 0;
	control[1].SourceColor = 5;
	control[1].DestColor = 17;
	control[1].Fading = 255;
	control[2].SourceColor = 255;
	control[2].DestColor = 3;
	control[2].Fading = 128;

	int count = 3;
	int size = Translucent_Table_Size(count);
	int index = 0;

	{
		Bytes c(size, 0x5A);
		Bytes r(size, 0x5A);
		void *cp = Build_Translucent_Table(palette.data(), control, count, c.data());
		int rsize = cnc_jshell_td_build_translucent_table(
			palette.data(), control, count, r.data());
		check_eq(rsize, size, "the Rust builder answers the table size", index++);
		check(cp == c.data(), "the C++ builder answers the buffer", index++);
		check(std::memcmp(c.data(), r.data(), (size_t)size) == 0,
		      "the two translucent tables agree", index++);
		// The remap table: 0xFF except each control's SourceColor stamped with
		// its index. Pinned, because a first reading expects a memset of zero.
		check_eq(c[0], 0, "SourceColor 0 is stamped with its index", index++);
		check_eq(c[5], 1, "SourceColor 5 is stamped with its index", index++);
		check_eq(c[255], 2, "SourceColor 255 is stamped with its index", index++);
		check_eq(c[1], 0xFF, "an unstamped remap byte is 0xFF", index++);
	}

	{
		Bytes c(size, 0x5A);
		Bytes r(size, 0x5A);
		void *cp =
			Conquer_Build_Translucent_Table(palette.data(), control, count, c.data());
		int rsize = cnc_jshell_td_conquer_build_translucent_table(
			palette.data(), control, count, r.data());
		check_eq(rsize, size, "the Rust Conquer builder answers the table size",
		         index++);
		check(cp == c.data(), "the C++ Conquer builder answers the buffer", index++);
		check(std::memcmp(c.data(), r.data(), (size_t)size) == 0,
		      "the two Conquer tables agree", index++);
		// The fading table for the first control entry lives at 256: black
		// never remaps, the exception range is filled with itself.
		check_eq(c[256], 0, "the Conquer table keeps black at 0", index++);
		check_eq(c[256 + 240], 240, "the Conquer filler starts at 240", index++);
		check_eq(c[256 + 255], 255, "the Conquer filler ends at 255", index++);
		// With Fading 0 the sweep is a nearest-match over 240..255, so a low
		// source index answers 240, not itself. This is the measured value a
		// "identity table" reading gets wrong.
		check_eq(c[256 + 1], 240, "a low index in the Conquer sweep answers 240", index++);
	}

	// count == 0 leaves the buffer untouched on both sides.
	{
		Bytes c(16, 0x77);
		Bytes r(16, 0x77);
		Build_Translucent_Table(palette.data(), control, 0, c.data());
		cnc_jshell_td_build_translucent_table(palette.data(), control, 0, r.data());
		check(c == r, "count 0 agrees", index++);
		check(c[0] == 0x77 && c[15] == 0x77, "count 0 leaves the buffer", index++);
	}
}

// --- Load_Uncompress ------------------------------------------------------

// The shipped file shape: u16 total body size, then the comp header, then the
// reserved bytes, then the body.
Bytes make_file(int method, int datalen, int skip, Bytes const &body) {
	CompHeaderType header;
	std::memset(&header, 0, sizeof(header));
	header.Method = (char)method;
	header.Size = datalen;
	header.Skip = (short)skip;

	Bytes file;
	unsigned short total =
		(unsigned short)(sizeof(CompHeaderType) + skip + body.size());
	file.push_back((unsigned char)(total & 0xFF));
	file.push_back((unsigned char)(total >> 8));
	unsigned char const *h = (unsigned char const *)&header;
	file.insert(file.end(), h, h + sizeof(header));
	for (int i = 0; i < skip; i++) file.push_back((unsigned char)(0xA0 + i));
	file.insert(file.end(), body.begin(), body.end());
	return file;
}

void case_load_uncompress() {
	std::printf("==> Load_Uncompress: the header, the reserved bytes, NOCOMPRESS\n");
	Bytes body = {0x11, 0x22, 0x33, 0x44, 0x55};
	Bytes file = make_file(0 /*NOCOMPRESS*/, (int)body.size(), 2, body);

	Bytes uncomp(sizeof(CompHeaderType) + body.size(), 0xCC);
	Bytes c_dest(body.size(), 0xEE);
	Bytes r_dest(body.size(), 0xEE);
	Bytes c_reserved(2, 0);
	Bytes r_reserved(2, 0);

	FileClass c_file;
	c_file.Data = file.data();
	c_file.DataSize = (int)file.size();
	c_file.Position = 0;
	c_file.OpenFlag = 0;
	c_file.Rights = 0;

	BufferClass c_uncomp;
	c_uncomp.Buffer = uncomp.data();
	c_uncomp.Size = (int)uncomp.size();
	BufferClass c_dest_buff;
	c_dest_buff.Buffer = c_dest.data();
	c_dest_buff.Size = (int)c_dest.size();

	long c_ret = Load_Uncompress(c_file, c_uncomp, c_dest_buff, c_reserved.data());
	int r_ret = cnc_jshell_td_load_uncompress(
		file.data(), (int)file.size(), uncomp.data(), (int)uncomp.size(),
		r_dest.data(), (int)r_dest.size(), r_reserved.data(),
		(int)r_reserved.size());

	int index = 0;
	check_eq(c_ret, (long)body.size(), "the C++ answer is the header Size",
	         index++);
	check_eq(c_ret, r_ret, "the two answers agree", index++);
	check(c_dest == r_dest, "the decompressed bytes agree", index++);
	check(c_dest == body, "NOCOMPRESS copies the body", index++);
	check(c_reserved == r_reserved, "the reserved bytes agree", index++);
	check(c_reserved[0] == 0xA0 && c_reserved[1] == 0xA1,
	      "the Skip bytes land in the reserved buffer", index++);

	// Same-buffer path: the header is staged at the end and the data lands at
	// the start.
	int buffer_len = (int)(sizeof(CompHeaderType) + body.size() + 8);
	Bytes c_same(buffer_len, 0x99);
	Bytes r_same(buffer_len, 0x99);
	Bytes c_res2(2, 0), r_res2(2, 0);

	FileClass c_file2;
	c_file2.Data = file.data();
	c_file2.DataSize = (int)file.size();
	c_file2.Position = 0;
	c_file2.OpenFlag = 0;
	c_file2.Rights = 0;
	BufferClass c_uncomp2;
	c_uncomp2.Buffer = c_same.data();
	c_uncomp2.Size = buffer_len;
	BufferClass c_dest2;
	c_dest2.Buffer = c_same.data();
	c_dest2.Size = buffer_len;

	long c_same_ret =
		Load_Uncompress(c_file2, c_uncomp2, c_dest2, c_res2.data());
	int r_same_ret = cnc_jshell_td_load_uncompress_same_buffer(
		file.data(), (int)file.size(), r_same.data(), buffer_len,
		r_res2.data(), (int)r_res2.size());

	check_eq(c_same_ret, (long)body.size(), "the same-buffer answer", index++);
	check_eq(c_same_ret, r_same_ret, "the two same-buffer answers agree",
	         index++);
	check(std::memcmp(c_same.data(), body.data(), body.size()) == 0,
	      "the same-buffer path lands the body at the start", index++);
	check(std::memcmp(c_same.data(), r_same.data(), (size_t)buffer_len) == 0,
	      "the whole same buffer agrees", index++);

	// Truncated file: the shipped code returns the header answer even when the
	// body is short (NOCOMPRESS copies Size bytes regardless). The buffers
	// must still agree.
	Bytes short_file = make_file(0, (int)body.size(), 0, Bytes(body.begin(),
	                                                           body.begin() + 2));
	Bytes c_short(body.size(), 0xEE), r_short(body.size(), 0xEE);
	FileClass c_file3;
	c_file3.Data = short_file.data();
	c_file3.DataSize = (int)short_file.size();
	FileClass c_file4;
	c_file4.Data = short_file.data();
	c_file4.DataSize = (int)short_file.size();
	BufferClass c_u3, c_d3;
	Bytes u3(sizeof(CompHeaderType) + body.size(), 0xCC);
	c_u3.Buffer = u3.data();
	c_u3.Size = (int)u3.size();
	c_d3.Buffer = c_short.data();
	c_d3.Size = (int)c_short.size();
	long c_short_ret = Load_Uncompress(c_file3, c_u3, c_d3, 0);
	int r_short_ret = cnc_jshell_td_load_uncompress(
		short_file.data(), (int)short_file.size(), u3.data(), (int)u3.size(),
		r_short.data(), (int)r_short.size(), 0, 0);
	(void)c_file4;
	check_eq(c_short_ret, r_short_ret, "the short-body answers agree", index++);
	check(c_short == r_short, "the short-body buffers agree", index++);
}

// --- Load_Alloc_Data ------------------------------------------------------

void case_load_alloc() {
	std::printf("==> Load_Alloc_Data: allocate the whole file\n");
	Bytes data = {1, 2, 3, 4, 5, 6, 7};
	FileClass c_file;
	c_file.Data = data.data();
	c_file.DataSize = (int)data.size();
	c_file.Position = 0;
	c_file.OpenFlag = 0;
	c_file.Rights = 0;

	unsigned char *c_ptr = (unsigned char *)Load_Alloc_Data(c_file);
	int out_len = 0;
	unsigned char *r_ptr =
		cnc_jshell_td_load_alloc_data(data.data(), (int)data.size(), &out_len);

	int index = 0;
	check(c_ptr != 0, "the C++ block is allocated", index++);
	check(r_ptr != 0, "the Rust block is allocated", index++);
	check_eq((long)data.size(), out_len, "the Rust answer length", index++);
	check(std::memcmp(c_ptr, data.data(), data.size()) == 0,
	      "the C++ block is the file", index++);
	check(std::memcmp(r_ptr, data.data(), data.size()) == 0,
	      "the Rust block is the file", index++);
	check(std::memcmp(c_ptr, r_ptr, data.size()) == 0, "the two blocks agree",
	      index++);

	// A zero-length file answers a non-null zero-length block on both sides
	// (the shipped `new char[0]`).
	FileClass c_empty;
	c_empty.Data = 0;
	c_empty.DataSize = 0;
	unsigned char *c_empty_ptr = (unsigned char *)Load_Alloc_Data(c_empty);
	int r_empty_len = -1;
	unsigned char *r_empty_ptr = cnc_jshell_td_load_alloc_data(0, 0, &r_empty_len);
	check(c_empty_ptr != 0, "the C++ empty block is allocated", index++);
	check_eq(0, r_empty_len, "the Rust empty length is 0", index++);

	delete[] c_ptr;
	delete[] c_empty_ptr;
	cnc_jshell_td_free(r_ptr, (int)data.size());
	cnc_jshell_td_free(r_empty_ptr, 0);
}

// --- the fatal seam -------------------------------------------------------

void case_running_as_dll() {
	std::printf("==> RunningAsDLL: the fatal path's one branch\n");
	int index = 0;
	check(!RunningAsDLL, "the C++ default is false", index++);
	check_eq(0, cnc_jshell_td_running_as_dll(), "the Rust default is false",
	         index++);
	RunningAsDLL = true;
	cnc_jshell_td_set_running_as_dll(1);
	check_eq(RunningAsDLL ? 1 : 0, cnc_jshell_td_running_as_dll(),
	         "the two flags agree after a set", index++);
	RunningAsDLL = false;
	cnc_jshell_td_set_running_as_dll(0);
	check_eq(0, cnc_jshell_td_running_as_dll(), "the flag clears", index++);
}

}  // namespace

int main() {
	case_small_icon();
	case_set_window();
	case_table_size();
	case_build_tables();
	case_load_uncompress();
	case_load_alloc();
	case_running_as_dll();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
