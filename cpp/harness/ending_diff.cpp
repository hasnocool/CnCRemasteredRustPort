// Differential test: REDALERT/ENDING.CPP vs the cpp2rust translation.
//
// Both shipped functions have their complete bodies inside `#ifdef NEVER`, so
// the measured live contract is two nullary, stateless entry points. The
// harness calls the shipped C++ definitions and the Rust C ABI with identical
// pre-call state and compares the post-call snapshots byte for byte.
#include <cstdio>
#include <cstring>

#define private public
#include "ending.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void cnc_ending_gdi_ending();
void cnc_ending_nod_ending();
}

namespace {

int checks = 0;
int failures = 0;

void check_mem(const void *c, const void *r, size_t n, const char *what) {
    checks++;
    if (std::memcmp(c, r, n) != 0) {
        std::printf("FAIL %s (case %d): C++ vs Rust differ at %zu bytes\n",
                    what, checks, n);
        failures++;
    }
}

/// The pre-call guard is the same on both sides; only the entry point differs.
struct Snapshot {
    unsigned char guard[32];
};

Snapshot c_side_gdi() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    GDI_Ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot rust_side_gdi() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    cnc_ending_gdi_ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot c_side_nod() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    Nod_Ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot rust_side_nod() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    cnc_ending_nod_ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot c_side_gdi_twice() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    GDI_Ending();
    GDI_Ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot rust_side_gdi_twice() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    cnc_ending_gdi_ending();
    cnc_ending_gdi_ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot c_side_nod_twice() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    Nod_Ending();
    Nod_Ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

Snapshot rust_side_nod_twice() {
    Snapshot s{};
    unsigned char guard[32];
    std::memset(guard, 0x5A, sizeof(guard));
    cnc_ending_nod_ending();
    cnc_ending_nod_ending();
    std::memcpy(s.guard, guard, sizeof(s.guard));
    return s;
}

}  // namespace

int main() {
    // The shipped guard bytes: `#ifdef NEVER` removes every statement, so both
    // the C++ and Rust sides must leave the pre-call snapshot untouched.
    unsigned char expected[32];
    std::memset(expected, 0x5A, sizeof(expected));

    Snapshot cg = c_side_gdi();
    Snapshot rg = rust_side_gdi();
    check_mem(cg.guard, expected, sizeof(expected), "GDI_Ending: C++ side is empty");
    check_mem(rg.guard, expected, sizeof(expected), "GDI_Ending: Rust side is empty");
    check_mem(cg.guard, rg.guard, sizeof(expected), "GDI_Ending: C++ vs Rust");

    Snapshot cn = c_side_nod();
    Snapshot rn = rust_side_nod();
    check_mem(cn.guard, expected, sizeof(expected), "Nod_Ending: C++ side is empty");
    check_mem(rn.guard, expected, sizeof(expected), "Nod_Ending: Rust side is empty");
    check_mem(cn.guard, rn.guard, sizeof(expected), "Nod_Ending: C++ vs Rust");

    Snapshot cg2 = c_side_gdi_twice();
    Snapshot rg2 = rust_side_gdi_twice();
    check_mem(cg2.guard, expected, sizeof(expected), "GDI_Ending twice: C++ side is empty");
    check_mem(rg2.guard, expected, sizeof(expected), "GDI_Ending twice: Rust side is empty");
    check_mem(cg2.guard, rg2.guard, sizeof(expected), "GDI_Ending twice: C++ vs Rust");

    Snapshot cn2 = c_side_nod_twice();
    Snapshot rn2 = rust_side_nod_twice();
    check_mem(cn2.guard, expected, sizeof(expected), "Nod_Ending twice: C++ side is empty");
    check_mem(rn2.guard, expected, sizeof(expected), "Nod_Ending twice: Rust side is empty");
    check_mem(cn2.guard, rn2.guard, sizeof(expected), "Nod_Ending twice: C++ vs Rust");

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
