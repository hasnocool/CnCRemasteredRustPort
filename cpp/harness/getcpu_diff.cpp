// Differential test: GETCPU.CPP vs the cpp2rust translation.
// Proves the three CPUID.ASM symbols against GNU inline assembly CPUID.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cpuid.h>

#include "getcpu.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_getcpu_detect_mmx();
int cnc_getcpu_cpu_type();
const char *cnc_getcpu_vendor_id();
int cnc_getcpu_vendor_id_size();
void cnc_getcpu_get_cpu_type(int *, int *, char *, int);
}

// CPUID.ASM's three data/function symbols, as the harness's C++ closure.
// They mirror the shipped assembly: leaf 0 fills VendorID, leaf 1 fills
// CPUType and tests EDX bit 23. Global scope: Get_CPU_Type links to these.
extern "C" {
char Ref_CPUType = 0;
char Ref_VendorID[19] = "Not available";

int Ref_Detect_MMX_Availability(void) {
    unsigned int eax, ebx, ecx, edx;
    unsigned int max_leaf = 0;
    if (__get_cpuid(0, &eax, &ebx, &ecx, &edx)) {
        max_leaf = eax;
        uint32_t v[3] = {ebx, edx, ecx};
        for (int i = 0; i < 3; ++i) {
            Ref_VendorID[i*4+0] = (char)(v[i] & 0xFF);
            Ref_VendorID[i*4+1] = (char)((v[i] >> 8) & 0xFF);
            Ref_VendorID[i*4+2] = (char)((v[i] >> 16) & 0xFF);
            Ref_VendorID[i*4+3] = (char)((v[i] >> 24) & 0xFF);
        }
        for (int i = 12; i < 16; ++i) Ref_VendorID[i] = ' ';
    }
    if (max_leaf < 1 || !__get_cpuid(1, &eax, &ebx, &ecx, &edx)) {
        Ref_CPUType = 4;
        return 0;
    }
    int family = (eax >> 8) & 0xF;
    Ref_CPUType = (char)family;
    return (family >= 5 && (edx & (1u << 23))) ? 1 : 0;
}
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long c, long r, const char *what) {
    checks++;
    if (c != r) {
        std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
                    what, checks, c, r);
        failures++;
    }
}

void check_mem(const char *c, const char *r, size_t n, const char *what) {
    checks++;
    if (std::memcmp(c, r, n) != 0) {
        std::printf("FAIL %s (case %d): C++ vs Rust differ at %zu bytes\n",
                    what, checks, n);
        for (size_t i = 0; i < n; ++i) {
            if (c[i] != r[i]) {
                std::printf("  byte %zu: C++ %d Rust %d\n", i, (unsigned char)c[i], (unsigned char)r[i]);
                break;
            }
        }
        failures++;
    }
}

/// Reference: CPUID.ASM semantics via GNU inline assembly.
/// Returns (mmx, cpu_type, vendor[12])
struct CpuidRef {
    int mmx;
    int cpu_type;
    char vendor[12];
};

CpuidRef reference() {
    CpuidRef ref{};
    unsigned int eax, ebx, ecx, edx;
    unsigned int max_leaf = 0;
    if (__get_cpuid(0, &eax, &ebx, &ecx, &edx)) {
        max_leaf = eax;
        // Vendor: EBX, EDX, ECX
        uint32_t v[3] = {ebx, edx, ecx};
        for (int i = 0; i < 3; ++i) {
            ref.vendor[i*4+0] = v[i] & 0xFF;
            ref.vendor[i*4+1] = (v[i] >> 8) & 0xFF;
            ref.vendor[i*4+2] = (v[i] >> 16) & 0xFF;
            ref.vendor[i*4+3] = (v[i] >> 24) & 0xFF;
        }
    }
    if (max_leaf >= 1 && __get_cpuid(1, &eax, &ebx, &ecx, &edx)) {
        ref.mmx = (edx & (1u << 23)) ? 1 : 0;
        int family = (eax >> 8) & 0xF;
        ref.cpu_type = (family >= 5) ? family : 4;
    } else {
        ref.mmx = 0;
        ref.cpu_type = 4;
    }
    return ref;
}

} // namespace

int main() {
    // Reference values from CPUID on this host.
    CpuidRef ref = reference();

    // Run the extracted C++ Get_CPU_Type (which calls the stub definitions).
    int c_cpu_type = 0;
    bool c_mmx = false;
    char c_vendor[19] = {0};
    Get_CPU_Type(c_cpu_type, c_mmx, c_vendor, sizeof(c_vendor));

    // Run the Rust translation via C ABI.
    int r_mmx_abi = cnc_getcpu_detect_mmx();
    int r_cpu_type_abi = cnc_getcpu_cpu_type();
    const char *r_vendor_abi = cnc_getcpu_vendor_id();
    int r_vendor_size = cnc_getcpu_vendor_id_size();

    // Compare C++ vs Rust ABI (both should equal reference).
    check_eq(ref.mmx, c_mmx ? 1 : 0, "MMX: C++ vs reference");
    check_eq(ref.mmx, r_mmx_abi, "MMX: Rust vs reference");
    check_eq(ref.cpu_type, c_cpu_type, "CPUType: C++ vs reference");
    check_eq(ref.cpu_type, r_cpu_type_abi, "CPUType: Rust vs reference");

    check_mem(ref.vendor, c_vendor, 12, "VendorID: C++ vs reference");
    check_mem(ref.vendor, r_vendor_abi, 12, "VendorID: Rust vs reference");

    // VendorID size check.
    check_eq(19, r_vendor_size, "VendorID array size");

    // Every strncpy length: C++ and Rust copy the same prefix and leave the
    // tail untouched. 0..=20 covers zero, the 12-byte vendor, and overrun into
    // the four trailing spaces.
    for (int len = 0; len <= 20; ++len) {
        char c_buf[24]; char r_buf[24];
        std::memset(c_buf, 0x5a, sizeof(c_buf));
        std::memset(r_buf, 0x5a, sizeof(r_buf));
        int rm = 0;
        Get_CPU_Type(c_cpu_type, c_mmx, c_buf, len);
        cnc_getcpu_get_cpu_type(&r_cpu_type_abi, &rm, r_buf, len);
        check_mem(c_buf, r_buf, sizeof(c_buf), "strncpy length sweep: C++ vs Rust");
        check_eq((int)c_mmx, rm, "strncpy length sweep: MMX flag");
    }

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    } else {
        std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
        return 1;
    }
}
