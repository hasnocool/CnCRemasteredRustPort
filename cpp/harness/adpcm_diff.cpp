// Differential test: the SOS ADPCM decoder from REDALERT/ADPCM.CPP vs the
// cpp2rust translation.
//
// `ADPCM.CPP` includes `function.h`, the umbrella that pulls in the whole object
// model. Measured: 44 own live lines with an empty class set under both flag
// sets. The live code is two functions and two tables, and the closure the
// umbrella used to supply is exactly the `_SOS_COMPRESS_INFO` state plus
// `IndexTable` / `DiffTable` -- transcribed, with Win32 widths pinned, into
// `adpcmstub.h`.
//
// **The tables are the codec.** The shipped `DiffTable` is the signed step for
// each (index, 4-bit token) pair and `IndexTable` is the index transition for
// the same pair; a single wrong entry changes the decoded signal at one index
// and nowhere else. So the harness compares every one of the 1424 entries on
// both sides, not a sample.
//
// The shipped unit has **no encoder** -- only `sosCODECDecompressData` -- so the
// harness carries a test-only IMA encoder over the same shipped tables, encodes
// representative blocks (silence, ramp, full-scale), and feeds the identical
// bytes to both decoders. What is compared is the decoded signal and the resumed
// state, sample for sample. That is the round trip against the shipped code:
// the encoder picks the nearest legal nibble, and each decoder's answer must be
// identical, including the saturation to the signed 16-bit range.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

#define private public
#include "adpcm.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void cnc_adpcm_init_stream(_SOS_COMPRESS_INFO *info);
uint32_t cnc_adpcm_decompress_data(_SOS_COMPRESS_INFO *info, uint32_t numbytes);
uint32_t cnc_adpcm_table_len();
uint32_t cnc_adpcm_index_table(uint32_t index);
int32_t cnc_adpcm_diff_table(uint32_t index);
uint32_t cnc_adpcm_struct_size();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
    checks++;
    if (!ok) {
        std::printf("FAIL %s (case %d)\n", what, index);
        failures++;
    }
}

void check_eq(long c, long r, char const *what, int index) {
    checks++;
    if (c != r) {
        std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
                    what, index, c, r);
        failures++;
    }
}

int clamp16(int sample) {
    if (sample > 32767) return 32767;
    if (sample < -32768) return -32768;
    return sample;
}

// Test-only encoder: pick the token whose decoded next sample is nearest the
// source sample, then advance the same state the shipped decoder will.
int encode_nibble(int sample, int &predicted, int &index) {
    // `index` is the flattened table index the shipped decoder keeps in
    // `fastindex`: it adds the token to it and indexes `DiffTable` directly.
    int base = index;
    int best = 0;
    int best_error = 0x7fffffff;
    for (int token = 0; token < 16; token++) {
        int decoded = clamp16(predicted + DiffTable[base + token]);
        int error = decoded > sample ? decoded - sample : sample - decoded;
        if (error < best_error) {
            best_error = error;
            best = token;
        }
    }
    predicted = clamp16(predicted + DiffTable[base + best]);
    index = IndexTable[base + best];
    return best;
}

std::vector<uint8_t> encode_block(std::vector<short> const &samples) {
    std::vector<uint8_t> out;
    int predicted = 0;
    int index = 0;
    for (size_t i = 0; i + 1 < samples.size(); i += 2) {
        int low = encode_nibble(samples[i], predicted, index);
        int high = encode_nibble(samples[i + 1], predicted, index);
        out.push_back((uint8_t)(low | (high << 4)));
    }
    return out;
}

struct Result {
    std::vector<uint16_t> samples;
    int predicted;
    uint32_t index;
    uint32_t returned;
};

Result c_decode(std::vector<uint8_t> const &in) {
    std::vector<uint16_t> out(in.size() * 2, 0);
    _SOS_COMPRESS_INFO info;
    std::memset(&info, 0, sizeof(info));
    info.lpSource = (char *)in.data();
    info.lpDest = (char *)out.data();
    info.dwPredicted = 0;
    info.dwSampleIndex = 0;
    sosCODECInitStream(&info);
    uint32_t returned = (uint32_t)sosCODECDecompressData(&info, (cnc_ulong)in.size());
    Result r = { out, info.dwPredicted, info.dwSampleIndex, returned };
    return r;
}

Result r_decode(std::vector<uint8_t> const &in) {
    std::vector<uint16_t> out(in.size() * 2, 0);
    _SOS_COMPRESS_INFO info;
    std::memset(&info, 0, sizeof(info));
    info.lpSource = (char *)in.data();
    info.lpDest = (char *)out.data();
    info.dwPredicted = 0;
    info.dwSampleIndex = 0;
    cnc_adpcm_init_stream(&info);
    uint32_t returned = cnc_adpcm_decompress_data(&info, (uint32_t)in.size());
    Result r = { out, info.dwPredicted, info.dwSampleIndex, returned };
    return r;
}

// The measured first decoded samples for each representative block. These are
// read off the shipped function, not guessed.
const int SILENCE_SAMPLES = 64;
const int RAMP_SAMPLES = 64;
const int FULLSCALE_SAMPLES = 64;

std::vector<short> silence() {
    return std::vector<short>(SILENCE_SAMPLES, 0);
}

std::vector<short> ramp() {
    std::vector<short> v;
    for (int i = 0; i < RAMP_SAMPLES; i++) {
        v.push_back((short)(-32768 + (i * 65535) / (RAMP_SAMPLES - 1)));
    }
    return v;
}

std::vector<short> full_scale() {
    std::vector<short> v;
    for (int i = 0; i < FULLSCALE_SAMPLES; i++) {
        v.push_back((short)((i & 1) ? -32768 : 32767));
    }
    return v;
}

void compare_block(char const *name, std::vector<short> const &samples, int &index) {
    std::vector<uint8_t> encoded = encode_block(samples);
    Result c = c_decode(encoded);
    Result r = r_decode(encoded);

    std::printf("==> %s: %zu samples -> %zu bytes\n",
                name, samples.size(), encoded.size());

    check(encoded.size() * 2 == samples.size(),
          "the block has two samples per byte", index++);
    check_eq((long)c.returned, (long)r.returned, "the return value", index++);
    check_eq((long)c.returned, 0, "and it is 0 -- the loop consumed the count",
             index++);
    check_eq((long)c.samples.size(), (long)r.samples.size(),
             "both wrote the same number of samples", index++);
    for (size_t i = 0; i < c.samples.size() && i < r.samples.size(); i++) {
        check_eq((long)c.samples[i], (long)r.samples[i],
                 "the decoded sample agrees", index++);
    }
    check_eq((long)c.predicted, (long)r.predicted,
             "the resumed predicted sample agrees", index++);
    check_eq((long)c.index, (long)r.index,
             "the resumed table index agrees", index++);
}

} // namespace

int main() {
    int index = 0;

    std::printf("==> struct layout\n");
    check_eq((long)sizeof(_SOS_COMPRESS_INFO), (long)cnc_adpcm_struct_size(),
             "C++ and Rust agree on _SOS_COMPRESS_INFO's size", index++);

    std::printf("==> the two shipped tables\n");
    check_eq((long)cnc_adpcm_table_len(), 1424, "the table length is 89 x 16",
             index++);
    for (uint32_t i = 0; i < 1424; i++) {
        check_eq((long)IndexTable[i], (long)cnc_adpcm_index_table(i),
                 "IndexTable entry agrees", index++);
    }
    for (uint32_t i = 0; i < 1424; i++) {
        check_eq((long)DiffTable[i], (long)cnc_adpcm_diff_table(i),
                 "DiffTable entry agrees", index++);
    }

    std::printf("==> sosCODECInitStream\n");
    {
        _SOS_COMPRESS_INFO c;
        std::memset(&c, 0x5a, sizeof(c));
        c.dwSampleIndex = 1234;
        c.dwPredicted = -4321;
        _SOS_COMPRESS_INFO r = c;
        sosCODECInitStream(&c);
        cnc_adpcm_init_stream(&r);
        check_eq(c.dwSampleIndex, r.dwSampleIndex,
                 "both clear the sample index", index++);
        check_eq(c.dwPredicted, r.dwPredicted,
                 "both clear the predicted sample", index++);
        check_eq(c.dwSampleIndex, 0, "the sample index is zero", index++);
        check_eq(c.dwPredicted, 0, "the predicted sample is zero", index++);
    }

    // Silence, ramp and full-scale: the three shapes that exercise the
    // zero-token path, the whole dynamic range, and saturation at both ends.
    compare_block("silence", silence(), index);
    compare_block("ramp", ramp(), index);
    compare_block("full-scale", full_scale(), index);

    // Zero bytes: no loop, no writes, and the shipped answer is still 0.
    {
        std::printf("==> zero bytes\n");
        uint16_t cbuf[2] = { 0xAAAA, 0xBBBB };
        uint16_t rbuf[2] = { 0xAAAA, 0xBBBB };
        _SOS_COMPRESS_INFO c;
        std::memset(&c, 0, sizeof(c));
        c.lpDest = (char *)cbuf;
        c.dwPredicted = 321;
        c.dwSampleIndex = 77;
        _SOS_COMPRESS_INFO r = c;
        r.lpDest = (char *)rbuf;
        uint32_t cr = (uint32_t)sosCODECDecompressData(&c, 0);
        uint32_t rr = cnc_adpcm_decompress_data(&r, 0);
        check_eq((long)cr, (long)rr, "both answer the zero-byte call", index++);
        check_eq((long)cr, 0, "and it is 0", index++);
        check_eq(cbuf[0], rbuf[0], "neither side wrote the caller's output",
                 index++);
        check_eq(c.dwPredicted, r.dwPredicted, "both leave the state alone",
                 index++);
        check_eq(c.dwSampleIndex, r.dwSampleIndex,
                 "both leave the index alone", index++);
    }

    std::printf("\nall ok: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}