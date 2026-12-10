// Differential test: LZO1X-1 compressor from REDALERT/LZO1X_C.CPP vs the
// cpp2rust translation in rust/cnc_lzo1x_c.
//
// REFERENCE is the original goto-based vendor source (prepared shadow tree
// at /tmp/opencode/cnc/ra/lzo1x_c.cpp, symbol renamed), because the
// extraction restructured do_compress into a state machine before
// translation -- this harness proves that rewrite byte for byte.
//
// Build/run manually (mirrors cpp/harness/run.sh lzo conventions):
//   cargo build --release -p cnc_lzo1x_c
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
//     -I/tmp/opencode/cnc/ra \
//     -Dlzo1x_1_compress=lzo1x_1_compress_orig \
//     cpp/harness/lzo1x_c_diff.cpp /tmp/opencode/cnc/ra/lzo1x_c.cpp \
//     rust/target/release/libcnc_lzo1x_c.a \
//     -lpthread -ldl -lm -o /tmp/cnc_lzo1x_c_diff
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <vector>

int lzo1x_1_compress_orig(const unsigned char*, unsigned int, unsigned char*,
                          unsigned int*, void*);
extern "C" int cnc_lzo1x_c_compress(const uint8_t*, uint32_t, uint8_t*,
                                    uint32_t*, void*);

namespace {
int failures = 0;
int checks = 0;
void check(bool ok, const char* what, int index) {
    checks++;
    if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}
void* new_dict() { return std::calloc(16384, sizeof(void*)); }

void run_case(const std::vector<uint8_t>& data, int index) {
    std::vector<uint8_t> comp_c(data.size() + data.size() / 16 + 1024, 0);
    std::vector<uint8_t> comp_r(comp_c.size(), 0);
    void* dict_c = new_dict();
    void* dict_r = new_dict();
    uint32_t len_c = 0, len_r = 0;
    int rc_c = lzo1x_1_compress_orig(data.data(), (unsigned int)data.size(),
                                     comp_c.data(), &len_c, dict_c);
    int rc_r = cnc_lzo1x_c_compress(data.data(), (uint32_t)data.size(),
                                    comp_r.data(), &len_r, dict_r);
    check(rc_c == rc_r, "rc", index);
    check(len_c == len_r, "out_len", index);
    check(std::memcmp(comp_c.data(), comp_r.data(), len_c) == 0, "bytes", index);
    std::free(dict_c);
    std::free(dict_r);
}
void fill_pattern(std::vector<uint8_t>& data, uint32_t seed, int iterations) {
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

int main() {
    int idx = 0;
    run_case(std::vector<uint8_t>{}, idx++);
    run_case(std::vector<uint8_t>{42}, idx++);
    for (int n = 0; n <= 40; n++) {
        std::vector<uint8_t> d;
        for (int i = 0; i < n; i++) d.push_back((uint8_t)(i * 37 + 11));
        run_case(d, idx++);
    }
    run_case(std::vector<uint8_t>(1000, 7), idx++);
    run_case(std::vector<uint8_t>(5000, 0), idx++);
    for (uint32_t seed = 1; seed <= 20; seed++) {
        std::vector<uint8_t> d;
        fill_pattern(d, seed * 99991u, 400);
        run_case(d, idx++);
    }
    std::printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
