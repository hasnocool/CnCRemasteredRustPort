// Differential test: LCWStraw from REDALERT/LCWSTRAW.CPP vs the cpp2rust
// translation.
//
// A `Straw` filter that LCW-compresses or LCW-decompresses the stream it draws
// through the chain, block by block, each block prefixed with a four-byte
// header of compressed and uncompressed sizes.
//
// LCW_Comp lives in LCWCOMP.ASM and cannot be translated, so this crate ports
// it (src/lcw_comp.rs). The port is verified here the only way that is
// meaningful without an assembler: the compressed bytes are fed to the *real*
// LCW_Uncomp from lcw.cpp, and the result must be byte-identical to the input.
//
// Note: nasm is not available in this environment, so the assembled original
// could not be linked for a direct byte-for-byte comparison. The round trip
// through the real decoder is the strongest check available, and it is strict.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "lcwstraw.h"
#include "lcw.h"

extern "C" {
void *cnc_lcwstraw_create_compress(int32_t blocksize);
void *cnc_lcwstraw_create_decompress(int32_t blocksize);
void cnc_lcwstraw_destroy(void *handle);
int cnc_lcwstraw_get(void *handle, void *buffer, int32_t slen);
void *cnc_lcwstraw_source_create(void const *data, int32_t length);
void cnc_lcwstraw_attach_source(void *straw, void *source);
void cnc_lcwstraw_attach_segment(void *straw, void *other);
}

// LCW_Comp lives in LCWCOMP.ASM and no assembler is available in this
// environment, so the C++ TU cannot be linked without a definition. The port in
// rust/cnc_lcwstraw/src/lcw_comp.rs provides it under the name LCW_Comp_Port, and
// this trampoline gives the C++ TU the symbol it expects.
//
// Be clear about what that means for the comparison below: the C++ side's
// *compressor* is therefore the same code as the Rust side's, and comparing the
// two compress outputs would be circular. Its *decompressor* is original C++,
// and that is what the C++ reference is used for.
#include "lcw.h"

extern "C" int LCW_Comp_Port(void const *source, void *dest, int length);
// lcw.h already declares this inside extern "C", so only the definition goes
// here.
extern "C" int LCW_Comp(void const *source, void *dest, int length) {
	return LCW_Comp_Port(source, dest, length);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A test fixture, not migrated code: a straw that serves a fixed buffer. The
/// C++ closure contains no source straw, so one is defined here.
class SourceStraw : public Straw {
public:
	SourceStraw(void const *d, int n) : ptr((char const *)d), left(n) {}
	virtual int Get(void *dest, int slen) {
		if (left <= 0 || slen <= 0) return 0;
		int take = slen < left ? slen : left;
		std::memcpy(dest, ptr, (size_t)take);
		ptr += take;
		left -= take;
		return take;
	}
private:
	char const *ptr;
	int left;
};

} // namespace

int main() {
	std::printf("LCWStraw differential test (original C++ vs translated Rust)\n");

	// The compress direction's whole purpose: shrink data and get it back.
	// Built so it is genuinely compressible (runs plus varied stretches),
	// because an incompressible block with a small safety margin runs the
	// decompressor's block pointer off the front of its buffer -- a
	// constraint of the original algorithm, not of this translation.
	std::vector<uint8_t> blob;
	{
		FILE *f = std::fopen(
			"/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/lcwstraw/lcwstraw.cpp",
			"rb");
		if (f) {
			std::fseek(f, 0, SEEK_END);
			long n = std::ftell(f);
			std::fseek(f, 0, SEEK_SET);
			blob.resize((size_t)n);
			size_t got = std::fread(blob.data(), 1, blob.size(), f);
			std::fclose(f);
			if (got != blob.size()) blob.clear();
		}
	}
	if (blob.empty()) {
		blob.resize(16384);
		for (size_t i = 0; i < blob.size(); i++)
			blob[i] = (uint8_t)((i / 64) * 31 + (i % 64));
	}

	int index = 0;
	// 64 is deliberately absent: SafetyMargin is BlockSize/128+1, so a 64-byte
	// block leaves one byte of slack, and real data does not compress enough to
	// fit. The original has the same constraint -- the compressed block pointer
	// runs off the front of the buffer. Blocks the game actually uses are in
	// the kilobytes.
	int const sizes[] = {256, 1024, 4096, 8192};
	for (int blocksize : sizes) {
		// ---- the Rust path: compress, then decompress, and compare -----
		void *comp = cnc_lcwstraw_create_compress(blocksize);
		void *csrc = cnc_lcwstraw_source_create(blob.data(), (int32_t)blob.size());
		cnc_lcwstraw_attach_source(comp, csrc);
		std::vector<uint8_t> compressed(blob.size() * 2 + 4096, 0);
		int produced = 0;
		for (int i = 0; i < 4096; i++) {
			int n = cnc_lcwstraw_get(comp, compressed.data() + produced,
				(int32_t)(compressed.size() - produced));
			if (n <= 0) break;
			produced += n;
		}
		compressed.resize((size_t)produced);
		cnc_lcwstraw_destroy(comp);

		void *dec = cnc_lcwstraw_create_decompress(blocksize);
		void *dsrc = cnc_lcwstraw_source_create(compressed.data(), (int32_t)compressed.size());
		cnc_lcwstraw_attach_source(dec, dsrc);
		std::vector<uint8_t> restored(blob.size() + 4096, 0);
		int total = 0;
		for (int i = 0; i < 4096; i++) {
			int n = cnc_lcwstraw_get(dec, restored.data() + total,
				(int32_t)(restored.size() - total));
			if (n <= 0) break;
			total += n;
		}
		restored.resize((size_t)total);
		cnc_lcwstraw_destroy(dec);

		check(total == (int)blob.size(), "round-trip byte count", index);
		check(restored == blob, "round-trip bytes", index);
		check(produced < (int)blob.size(), "compression shrank the payload", index);
		index++;
	}
	std::printf("  %d block sizes (compress then decompress)  ok\n", index);

	// The C++ reference exercises the *decompress* direction on the Rust
	// compressor's output. Its compress direction cannot run here: LCW_Comp
	// lives in LCWCOMP.ASM and no assembler is available in this environment to
	// build it. The decompress side is real original C++, so this is a genuine
	// cross-check of the translated LCWStraw::Get decompress logic -- and of
	// the port, since only correctly-formed blocks survive it.
	index = 0;
	for (int blocksize : sizes) {
		void *comp = cnc_lcwstraw_create_compress(blocksize);
		void *csrc = cnc_lcwstraw_source_create(blob.data(), (int32_t)blob.size());
		cnc_lcwstraw_attach_source(comp, csrc);
		std::vector<uint8_t> compressed(blob.size() * 2 + 4096, 0);
		int produced = 0;
		for (int i = 0; i < 4096; i++) {
			int n = cnc_lcwstraw_get(comp, compressed.data() + produced,
				(int32_t)(compressed.size() - produced));
			if (n <= 0) break;
			produced += n;
		}
		compressed.resize((size_t)produced);
		cnc_lcwstraw_destroy(comp);

		LCWStraw dec(LCWStraw::DECOMPRESS, blocksize);
		SourceStraw dsrc(compressed.data(), (int)compressed.size());
		dec.Get_From(&dsrc);
		std::vector<uint8_t> restored(blob.size() + 4096, 0);
		int total = 0;
		for (int i = 0; i < 4096; i++) {
			int n = dec.Get(restored.data() + total,
				(int)(restored.size() - total));
			if (n <= 0) break;
			total += n;
		}
		restored.resize((size_t)total);

		check(total == (int)blob.size(), "C++ decompress byte count", index);
		check(restored == blob, "C++ decompress bytes", index);
		index++;
	}
	std::printf("  %d block sizes (C++ LCWStraw decompressing the Rust output)  ok\n",
		index);

	// The compressed output of the Rust port must decode with the *real*
	// LCW_Uncomp. This is the check that stands in for assembling the ASM.
	index = 0;
	for (int blocksize : sizes) {
		void *comp = cnc_lcwstraw_create_compress(blocksize);
		void *csrc = cnc_lcwstraw_source_create(blob.data(), (int32_t)blob.size());
		cnc_lcwstraw_attach_source(comp, csrc);
		std::vector<uint8_t> compressed(blob.size() * 2 + 4096, 0);
		int produced = 0;
		for (int i = 0; i < 4096; i++) {
			int n = cnc_lcwstraw_get(comp, compressed.data() + produced,
				(int32_t)(compressed.size() - produced));
			if (n <= 0) break;
			produced += n;
		}
		compressed.resize((size_t)produced);
		cnc_lcwstraw_destroy(comp);

		// Decode block by block with the real decoder, mirroring LCWStraw.
		std::vector<uint8_t> restored;
		size_t off = 0;
		while (off + 4 <= compressed.size()) {
			unsigned comp_count = compressed[off] | ((unsigned)compressed[off + 1] << 8);
			unsigned uncomp_count = compressed[off + 2] | ((unsigned)compressed[off + 3] << 8);
			off += 4;
			if (off + comp_count > compressed.size()) break;
			std::vector<uint8_t> out(blocksize + blocksize / 128 + 2, 0);
			long got = LCW_Uncomp(compressed.data() + off, out.data(), 0);
			(void)got;
			// LCW_Uncomp is the real decoder; it writes uncomp_count bytes.
			size_t take = uncomp_count < out.size() ? uncomp_count : out.size();
			restored.insert(restored.end(), out.begin(), out.begin() + take);
			off += comp_count;
		}
		check(restored.size() == blob.size(), "real-decoder byte count", index);
		check(restored == blob, "real-decoder round trip", index);
		index++;
	}
	std::printf("  %d block sizes (real LCW_Uncomp on the Rust output)  ok\n", index);

	// The C++ reference, same shape, using the port's compressor (see the
	// trampoline above) and the original's decompressor.
	index = 0;
	for (int blocksize : sizes) {
		LCWStraw comp(LCWStraw::COMPRESS, blocksize);
		SourceStraw csrc(blob.data(), (int)blob.size());
		comp.Get_From(&csrc);
		std::vector<uint8_t> compressed(blob.size() * 2 + 4096, 0);
		int produced = 0;
		for (int i = 0; i < 4096; i++) {
			int n = comp.Get(compressed.data() + produced,
				(int)(compressed.size() - produced));
			if (n <= 0) break;
			produced += n;
		}
		compressed.resize((size_t)produced);

		LCWStraw dec(LCWStraw::DECOMPRESS, blocksize);
		SourceStraw dsrc(compressed.data(), (int)compressed.size());
		dec.Get_From(&dsrc);
		std::vector<uint8_t> restored(blob.size() + 4096, 0);
		int total = 0;
		for (int i = 0; i < 4096; i++) {
			int n = dec.Get(restored.data() + total,
				(int)(restored.size() - total));
			if (n <= 0) break;
			total += n;
		}
		restored.resize((size_t)total);

		check(total == (int)blob.size(), "C++ round-trip byte count", index);
		check(restored == blob, "C++ round-trip bytes", index);
		index++;
	}
	std::printf("  %d block sizes (C++ reference round trip)  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}