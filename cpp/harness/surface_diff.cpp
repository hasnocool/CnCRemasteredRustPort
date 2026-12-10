// Differential test: Surface from REDALERT/SURFACE.CPP vs the cpp2rust
// translation.
//
// The shipped file is compiled out (`#if (0)//PG`); the C++ side here is the
// extraction (`cpp/extracted/surface`), the same resurrect­ed body cpp2rust
// consumed, over stub Buffer/Rect classes carrying the shipped bodies.
//
// Swept: the default constructor; the owning constructor; the buffer
// constructor's shrink-to-fit (height shrink, width shrink, exact fit,
// unknown-size buffer); the sub-surface constructor (pitch remainder and
// pixel offset, zero and non-zero pitch); and both Copy_To forms -- the
// one-shot fast path, the row-by-row path, the shipped `tocopy` widening
// when the destination size is known and larger, and rectangle clipping
// against the source surface. Every answer and every destination byte is
// compared.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/surface \
//     cpp/harness/surface_diff.cpp cpp/extracted/surface/surface.cpp \
//     rust/target/release/libcnc_surface.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "surface.h"

extern "C" {
void *cnc_surface_buffer_new(char *ptr, int size);
void cnc_surface_buffer_destroy(void *buffer);
void *cnc_surface_buffer_owned(int size);
char *cnc_surface_buffer_ptr(void *buffer);
int cnc_surface_buffer_size(void *buffer);
void *cnc_surface_new(int w, int h, void *buffer, int pitch);
void *cnc_surface_new_sub(void *parent, int x, int y, int w, int h);
void cnc_surface_destroy(void *surface);
int cnc_surface_width(void *surface);
int cnc_surface_height(void *surface);
int cnc_surface_pitch(void *surface);
int cnc_surface_size(void *surface);
void *cnc_surface_buffer_data(void *surface);
void cnc_surface_copy_to(void *surface, void *buffer, int x, int y, int w, int h);
void cnc_surface_copy_to_rect(void *surface, void *buffer, int x, int y, int w, int h);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
    checks++;
    if (!ok) {
        failures++;
        std::printf("FAILURES: %s (case %d)\n", what, index);
    }
}

void check_eq(long got, long want, char const *what, int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %ld want %ld (case %d)\n", what, got,
                    want, index);
    }
}

constexpr std::size_t CAP = 256;

struct Pair {
    std::vector<char> c;
    std::vector<char> r;
};

Pair make_pair(int index) {
    Pair p;
    p.c.assign(CAP, 0);
    p.r.assign(CAP, 0);
    (void)index;
    return p;
}

void fill_pattern(std::vector<char> &v, int n, int seed) {
    for (int i = 0; i < n; i++) {
        v[i] = static_cast<char>((i * 37 + seed) & 0xFF);
    }
}

void check_surface(void *rs, Surface const &cs, char const *what, int index) {
    check_eq(cnc_surface_width(rs), cs.Get_Width(), what, index);
    check_eq(cnc_surface_height(rs), cs.Get_Height(), what, index);
    check_eq(cnc_surface_pitch(rs), cs.Get_Pitch(), what, index);
    check_eq(cnc_surface_size(rs), cs.Get_Size(), what, index);
    check((cnc_surface_buffer_data(rs) == nullptr) ==
              (cs.Get_Buffer() == nullptr),
          "buffer nullness", index);
}

void check_buffers(Pair const &p, char const *what, int index) {
    checks++;
    if (std::memcmp(p.c.data(), p.r.data(), CAP) != 0) {
        failures++;
        std::printf("FAILURES: %s buffer mismatch (case %d)\n", what, index);
        for (std::size_t i = 0; i < CAP; i++) {
            if (p.c[i] != p.r[i]) {
                std::printf("  first diff at %zu: cpp %d rust %d\n", i,
                            (unsigned char)p.c[i], (unsigned char)p.r[i]);
                break;
            }
        }
    }
}

// Constructor geometry over a caller buffer of the given size.
void case_buffer_ctor(int bufsize, int w, int h, int pitch, int index) {
    Pair p = make_pair(index);
    fill_pattern(p.c, CAP, 3);
    fill_pattern(p.r, CAP, 3);
    Buffer cb(p.c.data(), bufsize);
    void *rb = cnc_surface_buffer_new(p.r.data(), bufsize);
    Surface cs(w, h, &cb, pitch);
    void *rs = cnc_surface_new(w, h, rb, pitch);
    check_surface(rs, cs, "buffer ctor", index);
    check_eq(cnc_surface_buffer_size(rb), cb.Get_Size(), "buffer size", index);
    cnc_surface_destroy(rs);
    cnc_surface_buffer_destroy(rb);
}

void case_owned(int w, int h, int pitch, int index) {
    Surface cs(w, h, nullptr, pitch);
    void *rs = cnc_surface_new(w, h, nullptr, pitch);
    check_surface(rs, cs, "owned ctor", index);
    check(cs.Get_Buffer() != nullptr, "owned cpp buffer allocated", index);
    check(cnc_surface_buffer_data(rs) != nullptr, "owned rust buffer allocated",
          index);
    cnc_surface_destroy(rs);
}

void case_sub(int pw, int ph, int x, int y, int w, int h, int index) {
    Pair p = make_pair(index);
    fill_pattern(p.c, CAP, 5);
    fill_pattern(p.r, CAP, 5);
    Buffer cb(p.c.data(), 0);
    void *rb = cnc_surface_buffer_new(p.r.data(), 0);
    Surface cp(pw, ph, &cb, 0);
    void *rp = cnc_surface_new(pw, ph, rb, 0);
    Surface cs(cp, x, y, w, h);
    void *rs = cnc_surface_new_sub(rp, x, y, w, h);
    check_surface(rs, cs, "sub ctor", index);
    long coff = static_cast<long>(static_cast<char const *>(cs.Get_Buffer()) -
                                  p.c.data());
    long roff = static_cast<long>(static_cast<char const *>(
                                      cnc_surface_buffer_data(rs)) -
                                  p.r.data());
    check_eq(roff, coff, "sub ctor pixel offset", index);
    cnc_surface_destroy(rs);
    cnc_surface_destroy(rp);
    cnc_surface_buffer_destroy(rb);
}

// Copy_To(Buffer &, x, y, w, h) then compare the whole destination arrays.
void case_copy(int sw, int sh, int pitch, int dstsize, int x, int y, int w,
               int h, int index) {
    Pair src = make_pair(index);
    Pair dst = make_pair(index);
    fill_pattern(src.c, CAP, 7);
    fill_pattern(src.r, CAP, 7);
    Buffer sb_c(src.c.data(), 0);
    void *sb_r = cnc_surface_buffer_new(src.r.data(), 0);
    Surface cs(sw, sh, &sb_c, pitch);
    void *rs = cnc_surface_new(sw, sh, sb_r, pitch);
    Buffer db_c(dst.c.data(), dstsize);
    void *db_r = cnc_surface_buffer_new(dst.r.data(), dstsize);
    cs.Copy_To(db_c, x, y, w, h);
    cnc_surface_copy_to(rs, db_r, x, y, w, h);
    check_buffers(dst, "copy_to", index);
    cnc_surface_destroy(rs);
    cnc_surface_buffer_destroy(db_r);
    cnc_surface_buffer_destroy(sb_r);
}

// Copy_To(Rect, Buffer) with an explicit rectangle.
void case_copy_rect(int sw, int sh, int pitch, int dstsize, int x, int y,
                    int w, int h, int index) {
    Pair src = make_pair(index);
    Pair dst = make_pair(index);
    fill_pattern(src.c, CAP, 11);
    fill_pattern(src.r, CAP, 11);
    Buffer sb_c(src.c.data(), 0);
    void *sb_r = cnc_surface_buffer_new(src.r.data(), 0);
    Surface cs(sw, sh, &sb_c, pitch);
    void *rs = cnc_surface_new(sw, sh, sb_r, pitch);
    Buffer db_c(dst.c.data(), dstsize);
    void *db_r = cnc_surface_buffer_new(dst.r.data(), dstsize);
    Rect rect(x, y, w, h);
    cs.Copy_To(rect, db_c);
    cnc_surface_copy_to_rect(rs, db_r, x, y, w, h);
    check_buffers(dst, "copy_to_rect", index);
    cnc_surface_destroy(rs);
    cnc_surface_buffer_destroy(db_r);
    cnc_surface_buffer_destroy(sb_r);
}

} // namespace

int main() {
    std::printf("Surface differential test (original C++ semantics vs "
                "translated Rust)\n");
    int index = 0;

    // Buffer constructor: exact fit, height shrink, width shrink,
    // unknown-size buffer, pitch carried through.
    case_buffer_ctor(32, 8, 4, 0, index++);
    case_buffer_ctor(10, 8, 4, 0, index++);
    case_buffer_ctor(5, 8, 4, 0, index++);
    case_buffer_ctor(1, 8, 4, 0, index++);
    case_buffer_ctor(0, 8, 4, 0, index++);
    case_buffer_ctor(100, 8, 4, 3, index++);
    case_buffer_ctor(20, 8, 4, 3, index++);

    // Owning constructor.
    case_owned(8, 4, 0, index++);
    case_owned(16, 16, 0, index++);
    case_owned(1, 1, 0, index++);
    case_owned(7, 3, 5, index++);

    // Sub-surface constructor: zero and non-zero pitch remainder.
    case_sub(16, 16, 2, 3, 4, 5, index++);
    case_sub(10, 10, 1, 1, 4, 4, index++);
    case_sub(10, 10, 0, 0, 10, 10, index++);
    case_sub(9, 9, 8, 8, 1, 1, index++);

    // Copy_To convenience form: defaults (-1), explicit size, offset.
    case_copy(8, 4, 0, 0, 0, 0, -1, -1, index++);
    case_copy(8, 4, 0, 0, 2, 1, 3, 2, index++);
    case_copy(4, 3, 2, 0, 0, 0, -1, -1, index++);   // row path
    case_copy(4, 3, 2, 0, 1, 1, 2, 2, index++);     // row path, offset
    case_copy(8, 4, 0, 48, 0, 0, -1, -1, index++);  // tocopy widening
    case_copy(8, 4, 0, 16, 0, 0, -1, -1, index++);  // dst smaller: no widen

    // Copy_To rect form: clipping against the source surface.
    case_copy_rect(8, 4, 0, 0, 6, 2, 8, 8, index++);
    case_copy_rect(8, 4, 0, 0, 0, 0, 8, 4, index++);
    case_copy_rect(4, 3, 2, 0, 0, 0, 4, 3, index++);
    case_copy_rect(4, 3, 2, 0, 3, 2, 4, 4, index++);

    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
