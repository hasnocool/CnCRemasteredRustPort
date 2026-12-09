// Differential test: LZWStraw from REDALERT/LZWOTRAW.CPP vs the cpp2rust
// translation.
//
// Each side pulls a compressed stream through an LZWStraw(DECOMPRESS) served
// by a source fixture, and the decompressed bytes must match the original
// input. This exercises the `Straw::Get` dispatch through the chain, the
// two-`unsigned short` block header and the LZO1X decompressor.
//
// The C++ reference is the fixed extraction (`cpp/extracted/lzwotraw/`), which
// carries the same shipped-defect corrections the Rust side does. The streams
// are built with the raw LZO1X compressor from that same extraction, so both
// sides decode identical bytes.
//
// The compression half of the shipped `Get` is not swept here: the shipped
// `Buffer2` is only `blocksize + sizeof(BlockHeader)` and a poorly compressible
// block overruns it, which is a pre-existing defect of the shipped buffer
// arithmetic rather than of the decode path this unit was queued for.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <algorithm>
#include <vector>

#include "straw.h"

typedef unsigned char lzo_byte;
typedef unsigned int lzo_uint;

int lzo1x_1_compress(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);

// C ABI of the Rust translation.
extern "C" {
void *cnc_lzwotraw_create_decompress(int32_t blocksize);
void cnc_lzwotraw_destroy(void *handle);
void *cnc_lzwotraw_source_create(const uint8_t *data, int32_t len);
void cnc_lzwotraw_source_destroy(void *handle);
void cnc_lzwotraw_get_from(void *handle, void *source);
int32_t cnc_lzwotraw_get(void *handle, void *out, int32_t len);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
    checks++;
    if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// The collecting source: serves `data` in order, then reports end-of-stream.
class TestSource : public Straw {
public:
    std::vector<uint8_t> Data;
    size_t Served = 0;
    int Get(void *target, int len) override {
        if (target == nullptr || len < 0) return 0;
        size_t take = std::min((size_t)len, Data.size() - Served);
        std::memcpy(target, Data.data() + Served, take);
        Served += take;
        return (int)take;
    }
};

// The synthetic corpus, shared with the other lzo harnesses.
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

} // namespace

#include "lzwotraw.h"

namespace {

// Compress `data` with the raw LZO1X compressor in LZWStraw's block format, so
// the decode direction has a real stream to pull.
std::vector<uint8_t> compress_blocks(std::vector<uint8_t> const &data, int blocksize) {
    std::vector<uint8_t> out;
    void *dict = std::calloc(16384, sizeof(void *));
    for (size_t off = 0; off < data.size(); off += (size_t)blocksize) {
        size_t chunk = std::min(data.size() - off, (size_t)blocksize);
        uint8_t head[4];
        lzo_uint clen = 0;
        std::vector<uint8_t> comp(chunk + chunk / 16 + 1024);
        lzo1x_1_compress(data.data() + off, (lzo_uint)chunk,
            comp.data(), &clen, dict);
        unsigned short cc = (unsigned short)clen;
        unsigned short uc = (unsigned short)chunk;
        std::memcpy(head, &cc, 2);
        std::memcpy(head + 2, &uc, 2);
        out.insert(out.end(), head, head + 4);
        out.insert(out.end(), comp.begin(), comp.begin() + clen);
    }
    std::free(dict);
    return out;
}

std::vector<uint8_t> decompress_side_cpp(std::vector<uint8_t> const &stream, int blocksize) {
    TestSource src;
    src.Data = stream;
    LZWStraw straw(LZWStraw::DECOMPRESS, blocksize);
    straw.Get_From(&src);

    std::vector<uint8_t> out;
    uint8_t buf[4096];
    for (;;) {
        int got = straw.Get(buf, (int)sizeof(buf));
        if (got <= 0) break;
        out.insert(out.end(), buf, buf + got);
    }
    return out;
}

std::vector<uint8_t> decompress_side_rust(std::vector<uint8_t> const &stream, int blocksize) {
    void *src = cnc_lzwotraw_source_create(stream.data(), (int32_t)stream.size());
    void *straw = cnc_lzwotraw_create_decompress(blocksize);
    cnc_lzwotraw_get_from(straw, src);

    std::vector<uint8_t> out;
    uint8_t buf[4096];
    for (;;) {
        int got = cnc_lzwotraw_get(straw, buf, (int32_t)sizeof(buf));
        if (got <= 0) break;
        out.insert(out.end(), buf, buf + got);
    }
    cnc_lzwotraw_destroy(straw);
    cnc_lzwotraw_source_destroy(src);
    return out;
}

} // namespace

int main() {
    std::printf("LZWStraw differential test (original C++ vs translated Rust)\n");

    int index = 0;
    for (uint32_t seed : {7u, 42u, 999u}) {
        for (int blocksize : {1024, 8192}) {
            std::vector<uint8_t> data;
            fill_pattern(data, seed, 600);
            std::vector<uint8_t> stream = compress_blocks(data, blocksize);

            std::vector<uint8_t> back_c = decompress_side_cpp(stream, blocksize);
            std::vector<uint8_t> back_r = decompress_side_rust(stream, blocksize);

            check(back_c.size() == data.size()
                    && std::memcmp(back_c.data(), data.data(), back_c.size()) == 0,
                "c++ decompress", index);
            check(back_r.size() == data.size()
                    && std::memcmp(back_r.data(), data.data(), back_r.size()) == 0,
                "rust decompress", index);
            check(back_c.size() == back_r.size()
                    && std::memcmp(back_c.data(), back_r.data(), back_c.size()) == 0,
                "sides identical", index);
            index++;
        }
    }
    std::printf("  %d straw chain cases  ok\n", index);

    std::printf("%s: %d checks, %d failures\n",
        failures ? "FAILURES" : "all ok", checks, failures);
    return failures ? 1 : 0;
}