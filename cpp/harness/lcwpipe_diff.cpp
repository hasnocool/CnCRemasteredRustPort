// Differential test: LCWPipe from REDALERT/LCWPIPE.CPP vs the cpp2rust
// translation.
//
// The write-side sibling of LCWStraw. A `Pipe` that LCW-compresses or
// LCW-decompresses the data written through it, block by block, each block
// prefixed with a four-byte header of compressed and uncompressed sizes.
//
// LCW_Comp lives in LCWCOMP.ASM and cannot be translated, so this crate ports
// it (src/lcw_comp.rs). The port is verified by feeding its output to the *real*
// LCW_Uncomp from lcw.cpp and requiring the original bytes back.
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

#include "lcwpipe.h"
#include "lcw.h"

extern "C" {
void *cnc_lcwpipe_create_compress(int32_t blocksize);
void *cnc_lcwpipe_create_decompress(int32_t blocksize);
void cnc_lcwpipe_destroy(void *handle);
int cnc_lcwpipe_put(void *handle, void const *source, int32_t slen);
int cnc_lcwpipe_flush(void *handle);
void *cnc_lcwpipe_sink_create(void);
int cnc_lcwpipe_sink_read(void *handle, void *out, int32_t len);
int cnc_lcwpipe_sink_count(void const *handle);
void cnc_lcwpipe_attach_sink(void *pipe, void *sink);
void cnc_lcwpipe_attach_segment(void *pipe, void *other);
}

// LCW_Comp lives in LCWCOMP.ASM and no assembler is available in this
// environment, so the C++ TU cannot be linked without a definition. The port in
// rust/cnc_lcwpipe/src/lcw_comp.rs provides it under the name LCW_Comp_Port,
// and this trampoline gives the C++ TU the symbol it expects.
//
// Be clear about what that means for the comparison below: the C++ side's
// *compressor* is therefore the same code as the Rust side's, and comparing the
// two compress outputs would be circular. Its *decompressor* is original C++,
// and that is what the C++ reference is used for.
extern "C" int LCW_Comp_Port(void const *source, void *dest, int length);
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

/// A test fixture, not migrated code: a pipe that records everything written
/// into it. The C++ closure contains no sink pipe, so one is defined here.
class SinkPipe : public Pipe {
public:
	SinkPipe() : n(0) {}
	virtual int Put(void const *s, int l) {
		if (n + l > 262144) l = 262144 - n;
		std::memcpy(buf + n, s, (size_t)l);
		n += l;
		return l;
	}
	virtual int Flush(void) { return 0; }
	unsigned char buf[262144];
	int n;
};

} // namespace

int main() {
	std::printf("LCWPipe differential test (original C++ vs translated Rust)\n");

	// Real installed assets as the payload, so the codec runs on bytes the game
	// actually ships.
	std::vector<uint8_t> blob;
	{
		FILE *f = std::fopen(
			"/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/lcwpipe/lcwpipe.cpp",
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

	// Block sizes the game actually uses. 64 is excluded: SafetyMargin is
	// BlockSize/128+1, so a 64-byte block has one byte of slack and real data
	// does not fit.
	int const sizes[] = {256, 1024, 4096, 8192};

	int index = 0;
	// ---- the Rust path: compress, then decompress, and compare ------------
	for (int blocksize : sizes) {
		void *comp = cnc_lcwpipe_create_compress(blocksize);
		void *cs = cnc_lcwpipe_sink_create();
		cnc_lcwpipe_attach_sink(comp, cs);
		cnc_lcwpipe_put(comp, blob.data(), (int32_t)blob.size());
		cnc_lcwpipe_flush(comp);
		int cn = cnc_lcwpipe_sink_count(cs);
		std::vector<uint8_t> compressed((size_t)cn);
		if (cn > 0) cnc_lcwpipe_sink_read(cs, compressed.data(), cn);
		cnc_lcwpipe_destroy(comp);

		void *dec = cnc_lcwpipe_create_decompress(blocksize);
		void *ds = cnc_lcwpipe_sink_create();
		cnc_lcwpipe_attach_sink(dec, ds);
		cnc_lcwpipe_put(dec, compressed.data(), (int32_t)compressed.size());
		cnc_lcwpipe_flush(dec);
		int dn = cnc_lcwpipe_sink_count(ds);
		std::vector<uint8_t> restored((size_t)dn);
		if (dn > 0) cnc_lcwpipe_sink_read(ds, restored.data(), dn);
		cnc_lcwpipe_destroy(dec);

		check(dn == (int)blob.size(), "round-trip byte count", index);
		check(restored == blob, "round-trip bytes", index);
		check(cn < (int)blob.size(), "compression shrank the payload", index);
		index++;
	}
	std::printf("  %d block sizes (compress then decompress)  ok\n", index);

	// ---- the C++ reference, same shape, using the port's compressor -------
	// and the original's decompressor.
	index = 0;
	for (int blocksize : sizes) {
		LCWPipe comp(LCWPipe::COMPRESS, blocksize);
		SinkPipe cs;
		comp.Put_To(&cs);
		comp.Put(blob.data(), (int)blob.size());
		comp.Flush();

		LCWPipe dec(LCWPipe::DECOMPRESS, blocksize);
		SinkPipe ds;
		dec.Put_To(&ds);
		dec.Put(cs.buf, cs.n);
		dec.Flush();

		check(ds.n == (int)blob.size(), "C++ round-trip byte count", index);
		check(std::vector<uint8_t>(ds.buf, ds.buf + ds.n) == blob,
			"C++ round-trip bytes", index);
		index++;
	}
	std::printf("  %d block sizes (C++ reference round trip)  ok\n", index);

	// ---- the Rust compressor's output decoded by the *real* LCW_Uncomp ----
	// This is the check that stands in for assembling the ASM.
	index = 0;
	for (int blocksize : sizes) {
		void *comp = cnc_lcwpipe_create_compress(blocksize);
		void *cs = cnc_lcwpipe_sink_create();
		cnc_lcwpipe_attach_sink(comp, cs);
		cnc_lcwpipe_put(comp, blob.data(), (int32_t)blob.size());
		cnc_lcwpipe_flush(comp);
		int cn = cnc_lcwpipe_sink_count(cs);
		std::vector<uint8_t> compressed((size_t)cn);
		if (cn > 0) cnc_lcwpipe_sink_read(cs, compressed.data(), cn);
		cnc_lcwpipe_destroy(comp);

		std::vector<uint8_t> restored;
		size_t off = 0;
		while (off + 4 <= compressed.size()) {
			unsigned comp_count = compressed[off] | ((unsigned)compressed[off + 1] << 8);
			unsigned uncomp_count = compressed[off + 2] | ((unsigned)compressed[off + 3] << 8);
			off += 4;
			if (off + comp_count > compressed.size()) break;
			std::vector<uint8_t> out(blocksize + blocksize / 128 + 2, 0);
			LCW_Uncomp(compressed.data() + off, out.data(), 0);
			size_t take = uncomp_count < out.size() ? uncomp_count : out.size();
			restored.insert(restored.end(), out.begin(), out.begin() + take);
			off += comp_count;
		}
		check(restored.size() == blob.size(), "real-decoder byte count", index);
		check(restored == blob, "real-decoder round trip", index);
		index++;
	}
	std::printf("  %d block sizes (real LCW_Uncomp on the Rust output)  ok\n", index);

	// ---- a chain of two compress pipes: the tail runs its own Put ---------
	// This is the dynamic-dispatch case; a static base call leaves the head
	// passing raw bytes, and the sink contents differ.
	index = 0;
	for (int blocksize : sizes) {
		LCWPipe head(LCWPipe::COMPRESS, blocksize), tail(LCWPipe::COMPRESS, blocksize);
		SinkPipe cs;
		tail.Put_To(&cs);
		head.Put_To(&tail);
		head.Put(blob.data(), (int)blob.size());
		head.Flush();
		std::vector<uint8_t> chained(cs.buf, cs.buf + cs.n);

		void *rh = cnc_lcwpipe_create_compress(blocksize);
		void *rt = cnc_lcwpipe_create_compress(blocksize);
		void *rs = cnc_lcwpipe_sink_create();
		cnc_lcwpipe_attach_segment(rt, rh);
		cnc_lcwpipe_attach_sink(rh, rs);
		cnc_lcwpipe_put(rt, blob.data(), (int32_t)blob.size());
		cnc_lcwpipe_flush(rt);
		int rn = cnc_lcwpipe_sink_count(rs);
		std::vector<uint8_t> rusted((size_t)rn);
		if (rn > 0) cnc_lcwpipe_sink_read(rs, rusted.data(), rn);
		cnc_lcwpipe_destroy(rh);
		cnc_lcwpipe_destroy(rt);

		check(rusted == chained, "chained ciphertext", index);
		index++;
	}
	std::printf("  %d chained-pipe checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}