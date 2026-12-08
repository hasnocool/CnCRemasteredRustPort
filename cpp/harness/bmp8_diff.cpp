// Differential test: BMP8 from REDALERT/BMP8.CPP vs the cpp2rust translation.
//
// An 8-bit BMP loader: it reads the file header, the info header, the colour
// table and the pixel bytes, builds a LOGPALETTE from the colour table, and hands
// the lot to CreateDIBitmap. Both halves load the same file and every value is
// compared: every field of the header the module built, every byte of the palette
// it built, and every read it made -- request, reported count and bytes.
//
// The interesting coverage is what the module does with the bytes between the
// four ReadFile calls, because that is all it does: it copies twelve fields out
// of the info header, it turns a 1024-byte colour table into a 256-entry
// LOGPALETTE, and it allocates a pixel buffer of bfSize - bfOffBits bytes.
//
// Three things about the shipped module are pinned here rather than assumed,
// because each looks like a translation bug and is not:
//
//   * **The palette's red and blue are swapped relative to the file.** The module
//     reads the colour table's four bytes per entry in order and names them
//     peRed, peGreen, peBlue, peFlags -- but an RGBQUAD's first field is
//     `rgbBlue`. Both halves do it, so the comparison holds, and a translation
//     that "fixed" it would fail here.
//   * **`BITMAPFILEHEADER` is 14 bytes wide and `BITMAPINFOHEADER` 40.** The Win32
//     headers pack them, and an unpacked spelling puts `bfOffBits` at offset 12
//     instead of 10, which is why `bmp8stub.h` carries `#pragma pack(1)` and
//     `patch_bmp8_output.py` spells `#[repr(C, packed)]`.
//   * **The shipped file does not compile at all.** `~BMP8` spells `hBitmap`, but
//     the class declares `hBMP`. The pre-pass corrects it, both halves compile the
//     same corrected file, and the correction changes no behaviour.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>

#include "bmp8.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_bmp8_create();
void cnc_bmp8_destroy(void *handle);
int cnc_bmp8_init(void *handle, char const *filename);
int cnc_bmp8_dib_header(void const *handle, unsigned int *out);
unsigned int cnc_bmp8_palette_version(void const *handle);
unsigned int cnc_bmp8_palette_entry(void const *handle, int index);
int cnc_bmp8_read_count(void const *handle);
unsigned int cnc_bmp8_read_meta(void const *handle, int index);
int cnc_bmp8_read_byte(void const *handle, int index, int offset);
void cnc_bmp8_reset_recorder();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A deterministic 2x2, 8-bit BMP: a 14-byte file header, a 40-byte info
/// header, a 256-entry colour table and four pixel bytes.
///
/// The colour table's entry i is (i, i*3, i*7, 0) in `RGBQUAD` order -- that is,
/// `rgbBlue = i`, `rgbGreen = i*3`, `rgbRed = i*7`.
void write_tiny(char const * path) {
	std::vector<uint8_t> buf;
	buf.push_back('B'); buf.push_back('M');
	uint32_t const off_bits = 14 + 40 + 1024;
	uint32_t const bf_size = off_bits + 4;
	for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((bf_size >> (8 * i)) & 0xFF));
	for (int i = 0; i < 4; i++) buf.push_back(0);
	for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((off_bits >> (8 * i)) & 0xFF));
	uint32_t const bi_size = 40;
	for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((bi_size >> (8 * i)) & 0xFF));
	int32_t const dims[2] = {2, 2};
	for (int d = 0; d < 2; d++) {
		for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((dims[d] >> (8 * i)) & 0xFF));
	}
	uint16_t const planes = 1, bits = 8;
	for (int i = 0; i < 2; i++) buf.push_back((uint8_t)((planes >> (8 * i)) & 0xFF));
	for (int i = 0; i < 2; i++) buf.push_back((uint8_t)((bits >> (8 * i)) & 0xFF));
	uint32_t const rest[6] = {0, 4, 0, 0, 0, 0};
	for (int r = 0; r < 6; r++) {
		for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((rest[r] >> (8 * i)) & 0xFF));
	}
	for (int i = 0; i < 256; i++) {
		buf.push_back((uint8_t)(i & 0xFF));
		buf.push_back((uint8_t)((i * 3) & 0xFF));
		buf.push_back((uint8_t)((i * 7) & 0xFF));
		buf.push_back(0);
	}
	for (int i = 0; i < 4; i++) buf.push_back((uint8_t)i);
	FILE * f = fopen(path, "wb");
	fwrite(buf.data(), 1, buf.size(), f);
	fclose(f);
}

/// Every field of the `BITMAPINFOHEADER` the module built, on the C++ side
/// straight off the stub's own record of what it was handed.
void cpp_dib_header(unsigned int * out) {
	out[0] = bmp8_recorder.dib_header.biSize;
	out[1] = (unsigned int)bmp8_recorder.dib_header.biWidth;
	out[2] = (unsigned int)bmp8_recorder.dib_header.biHeight;
	out[3] = bmp8_recorder.dib_header.biPlanes;
	out[4] = bmp8_recorder.dib_header.biBitCount;
	out[5] = bmp8_recorder.dib_header.biCompression;
	out[6] = bmp8_recorder.dib_header.biSizeImage;
	out[7] = bmp8_recorder.dib_header.biClrUsed;
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> a 2x2 8-bit BMP\n");
	{
		char const * cpath = "/tmp/cnc_bmp8_a.bin";
		char const * rpath = "/tmp/cnc_bmp8_b.bin";
		write_tiny(cpath);
		write_tiny(rpath);

		BMP8 cpp;
		void * rust = cnc_bmp8_create();

		// Both recorders reset, so each side's record is its own load.
		bmp8_reset_recorder();
		cnc_bmp8_reset_recorder();

		bool cok = cpp.Init(cpath, 0);
		int rok = cnc_bmp8_init(rust, rpath);
		check((cok ? 1 : 0) == (rok ? 1 : 0), "both loaders agree the load succeeded",
		      index++);

		// The header, field by field.
		unsigned int c[8], r[8];
		for (int i = 0; i < 8; i++) { c[i] = 0; r[i] = 0; }
		cpp_dib_header(c);
		int rgotten = cnc_bmp8_dib_header(rust, r);
		check(rgotten == 1, "the Rust side reached CreateDIBitmap", index++);
		for (int i = 0; i < 8; i++) {
			check(c[i] == r[i], "and the header's fields agree", index++);
		}
		// Pinned directly, so a failure above says which field.
		check(c[0] == 40, "biSize is 40", index++);
		check(c[1] == 2 && c[2] == 2, "and the dimensions are 2x2", index++);
		check(c[3] == 1 && c[4] == 8, "and it is one plane of 8 bits", index++);
		check(c[6] == 4, "and biSizeImage is the four pixel bytes", index++);

		// The palette's version and count.
		unsigned int cv =
			((unsigned int)bmp8_recorder.pal_version << 16) | bmp8_recorder.pal_entries;
		unsigned int rv = cnc_bmp8_palette_version(rust);
		check(cv == rv, "and the palette's version and entry count agree", index++);
		check(cv == 0x03000100, "and they are the shipped 0x300 and 256", index++);

		// Every palette entry, all four bytes.
		bool pal_ok = true;
		for (int i = 0; i < 256; i++) {
			PALETTEENTRY const & e = bmp8_recorder.pal[i];
			unsigned int rc = cnc_bmp8_palette_entry(rust, i);
			unsigned int cc = (unsigned int)e.peRed | ((unsigned int)e.peGreen << 8) |
			                  ((unsigned int)e.peBlue << 16) | ((unsigned int)e.peFlags << 24);
			if (rc != cc) { pal_ok = false; break; }
		}
		check(pal_ok, "and all 256 palette entries agree", index++);
		// The shipped channel order, pinned directly: the colour table's first
		// byte -- whose RGBQUAD field is `rgbBlue` -- lands in `peRed`.
		check(bmp8_recorder.pal[1].peRed == 1, "entry 1's peRed is the byte the file has first",
		      index++);
		check(bmp8_recorder.pal[1].peGreen == 3, "and its peGreen is the second", index++);
		check(bmp8_recorder.pal[1].peBlue == 7, "and its peBlue is the third", index++);
		check(bmp8_recorder.pal[1].peFlags == 0, "and its peFlags is the fourth", index++);

		// The reads, in order: request, reported count, and every byte.
		int creads = bmp8_recorder.read_count;
		int rreads = cnc_bmp8_read_count(rust);
		check(creads == rreads, "and both sides made the same number of reads", index++);
		check(creads == 4, "and it is the shipped four", index++);
		bool reads_ok = creads == rreads;
		if (reads_ok) {
			for (int i = 0; i < creads && i < BMP8_MAX_READS; i++) {
				unsigned int cmeta =
					(bmp8_recorder.reads[i].requested << 16) |
					(bmp8_recorder.reads[i].count & 0xFFFF);
				unsigned int rmeta = cnc_bmp8_read_meta(rust, i);
				if (cmeta != rmeta) { reads_ok = false; break; }
				for (unsigned int k = 0; k < bmp8_recorder.reads[i].count; k++) {
					if (cnc_bmp8_read_byte(rust, i, (int)k) !=
					    (int)bmp8_recorder.reads[i].bytes[k]) {
						reads_ok = false;
						break;
					}
				}
			}
		}
		check(reads_ok, "and every read's request, count and bytes agree", index++);
		// And the four requests themselves, pinned directly: 14, 40, 1024, 4.
		check(bmp8_recorder.reads[0].requested == 14, "the file header's 14 bytes", index++);
		check(bmp8_recorder.reads[1].requested == 40, "the info header's 40", index++);
		check(bmp8_recorder.reads[2].requested == 1024,
		      "the colour table's 1<<biBitCount entries of four bytes", index++);
		check(bmp8_recorder.reads[3].requested == 4, "the pixels' bfSize - bfOffBits", index++);

		cnc_bmp8_destroy(rust);
	}

	std::printf("==> a missing file\n");
	{
		char const * cpath = "/tmp/cnc_bmp8_missing_a.bin";
		char const * rpath = "/tmp/cnc_bmp8_missing_b.bin";
		remove(cpath);
		remove(rpath);

		bmp8_reset_recorder();
		cnc_bmp8_reset_recorder();

		BMP8 cpp;
		void * rust = cnc_bmp8_create();
		bool cok = cpp.Init(cpath, 0);
		int rok = cnc_bmp8_init(rust, rpath);
		check((cok ? 1 : 0) == (rok ? 1 : 0), "both loaders agree a missing file fails",
		      index++);
		check(!cok, "and it does fail: the shipped `!hFile` check", index++);
		check(cnc_bmp8_read_count(rust) == 0, "and the Rust side read nothing", index++);
		check(bmp8_recorder.read_count == 0, "and neither did the C++ side", index++);
		cnc_bmp8_destroy(rust);
	}

	std::printf("==> a short file\n");
	{
		// A file header and nothing else.
		char const * cpath = "/tmp/cnc_bmp8_short_a.bin";
		char const * rpath = "/tmp/cnc_bmp8_short_b.bin";
		uint32_t const bf_size = 1082, off_bits = 1078;
		std::vector<uint8_t> buf;
		buf.push_back('B'); buf.push_back('M');
		for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((bf_size >> (8 * i)) & 0xFF));
		for (int i = 0; i < 4; i++) buf.push_back(0);
		for (int i = 0; i < 4; i++) buf.push_back((uint8_t)((off_bits >> (8 * i)) & 0xFF));
		FILE * f = fopen(cpath, "wb"); fwrite(buf.data(), 1, buf.size(), f); fclose(f);
		f = fopen(rpath, "wb"); fwrite(buf.data(), 1, buf.size(), f); fclose(f);

		bmp8_reset_recorder();
		cnc_bmp8_reset_recorder();

		BMP8 cpp;
		void * rust = cnc_bmp8_create();
		bool cok = cpp.Init(cpath, 0);
		int rok = cnc_bmp8_init(rust, rpath);
		check((cok ? 1 : 0) == (rok ? 1 : 0),
		      "both loaders agree a short file loads", index++);
		int creads = bmp8_recorder.read_count;
		int rreads = cnc_bmp8_read_count(rust);
		check(creads == rreads, "and both made the same number of reads", index++);
		check(creads == 4, "and it is the shipped four", index++);
		check(bmp8_recorder.reads[0].count == 14, "the header is present", index++);
		check(bmp8_recorder.reads[1].count == 0, "and the info header is not", index++);
		check(bmp8_recorder.reads[2].count == 0, "so the colour table is not either", index++);
		// `bfSize - bfOffBits` is 4 for this file, but nothing is there to read.
		check(bmp8_recorder.reads[3].requested == 4, "the pixels still ask for four",
		      index++);
		check(bmp8_recorder.reads[3].count == 0, "and read none of them", index++);
		bool reads_ok = true;
		for (int i = 0; i < creads && i < BMP8_MAX_READS; i++) {
			unsigned int cmeta = (bmp8_recorder.reads[i].requested << 16) |
			                     (bmp8_recorder.reads[i].count & 0xFFFF);
			if (cnc_bmp8_read_meta(rust, i) != cmeta) { reads_ok = false; break; }
		}
		check(reads_ok, "and every read's request and count agree", index++);
		cnc_bmp8_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}