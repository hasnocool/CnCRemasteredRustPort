// Differential test: the Red Alert private-profile API from
// REDALERT/PROFILE.CPP vs the cpp2rust translation.
//
// `PROFILE.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: 388 own live lines and two class names. The only OO
// reach, `Read_Private_Config_Struct`, builds an `INIClass` over a `FileClass`;
// `tools/prepare_profile.py` carves it out and it stays in the C++ core. What
// this harness compares is the rest: the six `WW*` scanner calls and the
// fourteen `Read_Bin_*` / `Write_Bin_*` helpers, all standalone code over a
// caller's buffer.
//
// What is swept: a full profile-section round trip. Each case starts from the
// same buffer on both sides, calls the same read or write, and compares every
// answer plus the *entire* buffer -- because the writers mutate the caller's
// buffer in place, erase entries, append sections and insert entries back into
// the middle of it.
//
// The reads cover the integer, hexadecimal and string calls, whole-section
// listing (a NULL entry), defaults, absent sections, absent entries,
// case-insensitive section and entry names, CRLF and LF buffers, values longer
// than the caller's buffer, and the null-profile shortcuts. The writes cover
// replacing an entry, appending an entry, appending a section, deleting an
// entry by deleting its section, the null-profile and null-section no-ops, and
// reading each written value back.
//
// The binary half drives both file-static cursors in lockstep: init, numeric
// reads and writes, string reads and writes, cursor movement, the high-water
// marks, and the pointer-identity rejection of a foreign buffer. Every call's
// answer and every byte it touched is compared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "profile.h"

// C ABI of the Rust translation.
extern "C" {
unsigned int cnc_profile_get_hex(char const *section, char const *entry,
                                 char *profile);
int cnc_profile_get_int(char const *section, char const *entry, int def,
                        char *profile);
bool cnc_profile_write_int(char const *section, char const *entry, int value,
                           char *profile);
long long cnc_profile_get_string(char const *section, char const *entry,
                                 char const *def, char *retbuffer,
                                 int retlen, char *profile);
bool cnc_profile_write_string(char const *section, char const *entry,
                              char const *string, char *profile);

char *cnc_profile_read_bin_buffer();
bool cnc_profile_read_bin_init(char *buffer, int length);
int cnc_profile_read_bin_length(char *buffer);
bool cnc_profile_read_bin_num(void *num, int length, char *buffer);
int cnc_profile_read_bin_pos(char *buffer);
int cnc_profile_read_bin_pos_set(unsigned int pos, char *buffer);
bool cnc_profile_read_bin_string(char *string, char *buffer);

char *cnc_profile_write_bin_buffer();
bool cnc_profile_write_bin_init(char *buffer, int length);
int cnc_profile_write_bin_length(char *buffer);
bool cnc_profile_write_bin_num(void *num, int length, char *buffer);
int cnc_profile_write_bin_pos(char *buffer);
int cnc_profile_write_bin_pos_set(unsigned int pos, char *buffer);
bool cnc_profile_write_bin_string(char *string, int length, char *buffer);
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

void check_eq(unsigned long got, unsigned long want, char const *what,
              int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %lu want %lu (case %d)\n", what, got,
                    want, index);
    }
}

void check_str_eq(char const *got, char const *want, char const *what,
                  int index) {
    checks++;
    if (std::strcmp(got, want) != 0) {
        failures++;
        std::printf("FAILURES: %s: got %s want %s (case %d)\n", what, got, want,
                    index);
    }
}

constexpr std::size_t CAP = 4096;

struct Buffers {
    std::vector<char> c;
    std::vector<char> r;
};

Buffers make_buffers(std::string const &initial, int &index) {
    Buffers b;
    b.c.assign(CAP, 0);
    b.r.assign(CAP, 0);
    check(initial.size() + 1 <= CAP, "initial profile fits the buffer", index);
    std::memcpy(b.c.data(), initial.data(), initial.size() + 1);
    std::memcpy(b.r.data(), initial.data(), initial.size() + 1);
    return b;
}

void compare_buffers(Buffers const &b, char const *what, int index) {
    bool same = std::memcmp(b.c.data(), b.r.data(), CAP) == 0;
    check(same, what, index);
    check_eq(std::strlen(b.c.data()), std::strlen(b.r.data()), what, index);
    if (!same) {
        std::size_t first = 0;
        while (first < CAP && b.c[first] == b.r[first]) {
            first++;
        }
        std::printf("  first difference at %zu: c=%02x r=%02x\n", first,
                    static_cast<unsigned char>(b.c[first]),
                    static_cast<unsigned char>(b.r[first]));
        std::printf("  C: %s\n  R: %s\n", b.c.data(), b.r.data());
    }
}

/// The shipped return is a pointer; the ABI reports `-1` for NULL, `-2` for
/// `retbuffer`, and the offset inside `profile` otherwise. Both sides use it.
long long c_code(char *answer, char *retbuffer, char *profile) {
    if (!answer) {
        return -1;
    }
    if (retbuffer && answer == retbuffer) {
        return -2;
    }
    return static_cast<long long>(answer - profile);
}

void compare_get_int(std::string const &initial, char const *section,
                     char const *entry, int def, int &index) {
    Buffers b = make_buffers(initial, index);
    int c = WWGetPrivateProfileInt(section, entry, def, b.c.data());
    int r = cnc_profile_get_int(section, entry, def, b.r.data());
    check_eq(static_cast<unsigned long>(c), static_cast<unsigned long>(r),
             "WWGetPrivateProfileInt", index);
    compare_buffers(b, "WWGetPrivateProfileInt buffer", index);
}

void compare_get_hex(std::string const &initial, char const *section,
                     char const *entry, int &index) {
    Buffers b = make_buffers(initial, index);
    unsigned int c = WWGetPrivateProfileHex(section, entry, b.c.data());
    unsigned int r = cnc_profile_get_hex(section, entry, b.r.data());
    check_eq(c, r, "WWGetPrivateProfileHex", index);
    compare_buffers(b, "WWGetPrivateProfileHex buffer", index);
}

void compare_get_string(std::string const &initial, char const *section,
                        char const *entry, char const *def, int retlen,
                        bool null_buffer, int &index) {
    Buffers b = make_buffers(initial, index);
    std::vector<char> c_ret(CAP, 0);
    std::vector<char> r_ret(CAP, 0);
    char *c_retptr = null_buffer ? nullptr : c_ret.data();
    char *r_retptr = null_buffer ? nullptr : r_ret.data();
    char *c = WWGetPrivateProfileString(section, entry, def, c_retptr, retlen,
                                        b.c.data());
    long long r = cnc_profile_get_string(section, entry, def, r_retptr,
                                         retlen, b.r.data());
    check_eq(static_cast<unsigned long>(c_code(c, c_retptr, b.c.data())),
             static_cast<unsigned long>(r),
             "WWGetPrivateProfileString pointer code", index);
    if (!null_buffer) {
        check(std::memcmp(c_ret.data(), r_ret.data(), CAP) == 0,
              "WWGetPrivateProfileString return buffer", index);
    }
    compare_buffers(b, "WWGetPrivateProfileString buffer", index);
}

void compare_write_int(std::string const &initial, char const *section,
                       char const *entry, int value, int &index) {
    Buffers b = make_buffers(initial, index);
    bool c = WWWritePrivateProfileInt(section, entry, value, b.c.data());
    bool r = cnc_profile_write_int(section, entry, value, b.r.data());
    check_eq(c, r, "WWWritePrivateProfileInt return", index);
    compare_buffers(b, "WWWritePrivateProfileInt buffer", index);
}

void compare_write_string(std::string const &initial, char const *section,
                          char const *entry, char const *string, int &index) {
    Buffers b = make_buffers(initial, index);
    bool c = WWWritePrivateProfileString(section, entry, string, b.c.data());
    bool r = cnc_profile_write_string(section, entry, string, b.r.data());
    check_eq(c, r, "WWWritePrivateProfileString return", index);
    compare_buffers(b, "WWWritePrivateProfileString buffer", index);
}

void compare_null_guards(int &index) {
    // `WWWritePrivateProfileInt`: no profile or no section is a silent success.
    check_eq(WWWritePrivateProfileInt("Sound", "IRQ", 5, nullptr),
             cnc_profile_write_int("Sound", "IRQ", 5, nullptr),
             "write int null profile", index);
    check_eq(WWWritePrivateProfileInt(nullptr, "IRQ", 5, nullptr),
             cnc_profile_write_int(nullptr, "IRQ", 5, nullptr),
             "write int null section", index);
    check_eq(WWWritePrivateProfileString("Sound", "IRQ", "5", nullptr),
             cnc_profile_write_string("Sound", "IRQ", "5", nullptr),
             "write string null profile", index);

    // A read with a null profile copies the default, then answers `retbuffer`.
    char c_ret[32];
    char r_ret[32];
    std::memset(c_ret, 0x5a, sizeof(c_ret));
    std::memset(r_ret, 0x5a, sizeof(r_ret));
    char *c = WWGetPrivateProfileString("Sound", "IRQ", "42", c_ret, 32,
                                        nullptr);
    long long r = cnc_profile_get_string("Sound", "IRQ", "42", r_ret, 32,
                                         nullptr);
    check_eq(static_cast<unsigned long>(c_code(c, c_ret, nullptr)),
             static_cast<unsigned long>(r),
             "get string null profile pointer", index);
    check(std::memcmp(c_ret, r_ret, sizeof(c_ret)) == 0,
          "get string null profile buffer", index);
    check_str_eq(c_ret, "42", "get string null profile default", index);
}

void run_case(std::string const &initial, char const *label, int &index) {
    std::printf("-- %s\n", label);
    compare_get_int(initial, "Sound", "IRQ", 0, index);
    compare_get_int(initial, "Sound", "DMA", -7, index);
    compare_get_int(initial, "sound", "irq", 99, index);
    compare_get_int(initial, "Absent", "IRQ", 13, index);
    compare_get_hex(initial, "Sound", "Card", index);
    compare_get_hex(initial, "Sound", "Port", index);
    compare_get_hex(initial, "Absent", "Card", index);
    compare_get_string(initial, "Sound", "Card", "def", 64, false, index);
    compare_get_string(initial, "Sound", "Missing", "def", 64, false, index);
    compare_get_string(initial, "sound", "card", "def", 64, false, index);
    compare_get_string(initial, "Absent", "Missing", "def", 64, false, index);
    compare_get_string(initial, "Sound", nullptr, nullptr, CAP, false, index);
    compare_get_string(initial, "Sound", nullptr, nullptr, 8, false, index);
    compare_get_string(initial, "Sound", nullptr, nullptr, 0, true, index);
    compare_get_string(initial, "Language", "Language", nullptr, 4, false,
                       index);

    compare_write_int(initial, "Sound", "IRQ", 7, index);
    compare_write_int(initial, "Sound", "Channels", 2, index);
    compare_write_int(initial, "NewSection", "Value", -42, index);
    compare_write_int(initial, "Sound", "IRQ", 0, index);
    compare_write_string(initial, "Sound", "Card", "SB16", index);
    compare_write_string(initial, "Sound", "Quality", "high", index);
    compare_write_string(initial, "Language", "Language", "FRE", index);
    compare_write_string(initial, "Fresh", "Entry", "value", index);
    compare_write_string(initial, "Sound", nullptr, nullptr, index);
    compare_write_string(initial, "Absent", nullptr, nullptr, index);
    compare_write_string(initial, "Sound", "Card", nullptr, index);
    index++;
}

// ---------------------------------------------------------------------------
// The binary serialisation helpers.
// ---------------------------------------------------------------------------

struct BinBuffers {
    std::vector<char> c;
    std::vector<char> r;
};

BinBuffers make_bin(std::size_t size, int &index) {
    BinBuffers b;
    b.c.assign(size, 0);
    b.r.assign(size, 0);
    check(size <= CAP, "binary buffer fits", index);
    return b;
}

void compare_bin_bytes(BinBuffers const &b, char const *what, int index) {
    check(std::memcmp(b.c.data(), b.r.data(), b.c.size()) == 0, what, index);
}

void run_binary(int &index) {
    // The read cursor: init, numeric reads at both ends, the refused read that
    // ends exactly at the buffer end, cursor movement and the high-water mark.
    {
        BinBuffers b = make_bin(8, index);
        char const seed[8] = {0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x78};
        std::memcpy(b.c.data(), seed, 8);
        std::memcpy(b.r.data(), seed, 8);
        check_eq(Read_Bin_Init(b.c.data(), 8),
                 cnc_profile_read_bin_init(b.r.data(), 8),
                 "Read_Bin_Init", index);
        check_eq(Read_Bin_Length(b.c.data()),
                 cnc_profile_read_bin_length(b.r.data()),
                 "Read_Bin_Length initial", index);
        check(Read_Bin_Buffer() == b.c.data()
                  && cnc_profile_read_bin_buffer() == b.r.data(),
              "Read_Bin_Buffer answers the bound buffer", index);

        unsigned int c_num = 0;
        unsigned int r_num = 0;
        check_eq(Read_Bin_Num(&c_num, 2, b.c.data()),
                 cnc_profile_read_bin_num(&r_num, 2, b.r.data()),
                 "Read_Bin_Num 2", index);
        check_eq(c_num, r_num, "Read_Bin_Num 2 value", index);
        check_eq(Read_Bin_Pos(b.c.data()), cnc_profile_read_bin_pos(b.r.data()),
                 "Read_Bin_Pos after 2", index);
        check_eq(Read_Bin_Length(b.c.data()),
                 cnc_profile_read_bin_length(b.r.data()),
                 "Read_Bin_Length after 2", index);

        check_eq(Read_Bin_PosSet(6, b.c.data()),
                 cnc_profile_read_bin_pos_set(6, b.r.data()),
                 "Read_Bin_PosSet", index);
        check_eq(Read_Bin_Num(&c_num, 2, b.c.data()),
                 cnc_profile_read_bin_num(&r_num, 2, b.r.data()),
                 "Read_Bin_Num refused at the end", index);
        check_eq(Read_Bin_Pos(b.c.data()), cnc_profile_read_bin_pos(b.r.data()),
                 "Read_Bin_Pos after the refusal", index);
        check_eq(Read_Bin_Length(b.c.data()),
                 cnc_profile_read_bin_length(b.r.data()),
                 "Read_Bin_Length after the refusal", index);

        // Length 0 and 5 are refused by both.
        check_eq(Read_Bin_Num(&c_num, 0, b.c.data()),
                 cnc_profile_read_bin_num(&r_num, 0, b.r.data()),
                 "Read_Bin_Num length 0", index);
        check_eq(Read_Bin_Num(&c_num, 5, b.c.data()),
                 cnc_profile_read_bin_num(&r_num, 5, b.r.data()),
                 "Read_Bin_Num length 5", index);

        // A foreign buffer is rejected by the pointer-identity checks.
        char other_c[8] = {0};
        char other_r[8] = {0};
        check_eq(static_cast<unsigned long>(Read_Bin_Pos(other_c)),
                 static_cast<unsigned long>(cnc_profile_read_bin_pos(other_r)),
                 "Read_Bin_Pos foreign", index);
        check_eq(static_cast<unsigned long>(Read_Bin_Length(other_c)),
                 static_cast<unsigned long>(cnc_profile_read_bin_length(other_r)),
                 "Read_Bin_Length foreign", index);
        check_eq(static_cast<unsigned long>(Read_Bin_PosSet(1, other_c)),
                 static_cast<unsigned long>(cnc_profile_read_bin_pos_set(1, other_r)),
                 "Read_Bin_PosSet foreign", index);
        check_eq(Read_Bin_Num(&c_num, 1, other_c),
                 cnc_profile_read_bin_num(&r_num, 1, other_r),
                 "Read_Bin_Num foreign", index);
    }

    // The length-prefixed read: the length byte, the NUL-terminated payload,
    // and the `length + 2` advance.
    {
        BinBuffers b = make_bin(8, index);
        char const seed[8] = {3, 'a', 'b', 'c', 0, 0, 0, 0};
        std::memcpy(b.c.data(), seed, 8);
        std::memcpy(b.r.data(), seed, 8);
        Read_Bin_Init(b.c.data(), 8);
        cnc_profile_read_bin_init(b.r.data(), 8);
        char c_out[256];
        char r_out[256];
        std::memset(c_out, 0x5a, sizeof(c_out));
        std::memset(r_out, 0x5a, sizeof(r_out));
        check_eq(Read_Bin_String(c_out, b.c.data()),
                 cnc_profile_read_bin_string(r_out, b.r.data()),
                 "Read_Bin_String", index);
        check(std::memcmp(c_out, r_out, sizeof(c_out)) == 0,
              "Read_Bin_String bytes", index);
        check_eq(Read_Bin_Pos(b.c.data()), cnc_profile_read_bin_pos(b.r.data()),
                 "Read_Bin_String advance", index);
        compare_bin_bytes(b, "Read_Bin_String buffer", index);

        // A truncated string is refused when the payload runs past the end.
        std::vector<char> short_c(8, 0);
        std::vector<char> short_r(8, 0);
        short_c[0] = 6;
        short_r[0] = 6;
        Read_Bin_Init(short_c.data(), 8);
        cnc_profile_read_bin_init(short_r.data(), 8);
        check_eq(Read_Bin_String(c_out, short_c.data()),
                 cnc_profile_read_bin_string(r_out, short_r.data()),
                 "Read_Bin_String truncated", index);
        check_eq(Read_Bin_Pos(short_c.data()),
                 cnc_profile_read_bin_pos(short_r.data()),
                 "Read_Bin_String truncated cursor", index);
    }

    // The write cursor: init, numeric writes up to the exact end, the refusal
    // past it, the high-water mark, and the foreign buffer.
    {
        BinBuffers b = make_bin(8, index);
        check_eq(Write_Bin_Init(b.c.data(), 8),
                 cnc_profile_write_bin_init(b.r.data(), 8),
                 "Write_Bin_Init", index);
        check(Write_Bin_Buffer() == b.c.data()
                  && cnc_profile_write_bin_buffer() == b.r.data(),
              "Write_Bin_Buffer answers the bound buffer", index);

        unsigned int word = 0xaabbccdd;
        check_eq(Write_Bin_Num(&word, 4, b.c.data()),
                 cnc_profile_write_bin_num(&word, 4, b.r.data()),
                 "Write_Bin_Num 4", index);
        compare_bin_bytes(b, "Write_Bin_Num bytes", index);
        check_eq(Write_Bin_Pos(b.c.data()),
                 cnc_profile_write_bin_pos(b.r.data()),
                 "Write_Bin_Pos after 4", index);
        check_eq(Write_Bin_PosSet(4, b.c.data()),
                 cnc_profile_write_bin_pos_set(4, b.r.data()),
                 "Write_Bin_PosSet", index);
        check_eq(Write_Bin_Num(&word, 4, b.c.data()),
                 cnc_profile_write_bin_num(&word, 4, b.r.data()),
                 "Write_Bin_Num to the exact end", index);
        compare_bin_bytes(b, "Write_Bin_Num exact-end bytes", index);
        check_eq(Write_Bin_Length(b.c.data()),
                 cnc_profile_write_bin_length(b.r.data()),
                 "Write_Bin_Length", index);
        check_eq(Write_Bin_Num(&word, 1, b.c.data()),
                 cnc_profile_write_bin_num(&word, 1, b.r.data()),
                 "Write_Bin_Num past the end", index);
        check_eq(Write_Bin_Pos(b.c.data()),
                 cnc_profile_write_bin_pos(b.r.data()),
                 "Write_Bin_Pos after the refusal", index);
        compare_bin_bytes(b, "Write_Bin_Num refused bytes", index);

        char other_c[8] = {0};
        char other_r[8] = {0};
        check_eq(static_cast<unsigned long>(Write_Bin_Pos(other_c)),
                 static_cast<unsigned long>(cnc_profile_write_bin_pos(other_r)),
                 "Write_Bin_Pos foreign", index);
        check_eq(static_cast<unsigned long>(Write_Bin_Length(other_c)),
                 static_cast<unsigned long>(cnc_profile_write_bin_length(other_r)),
                 "Write_Bin_Length foreign", index);
        check_eq(Write_Bin_Num(&word, 1, other_c),
                 cnc_profile_write_bin_num(&word, 1, other_r),
                 "Write_Bin_Num foreign", index);
    }

    // The length-prefixed write: length byte, payload, the byte after it, and
    // the `length + 2` advance.
    {
        BinBuffers b = make_bin(8, index);
        Write_Bin_Init(b.c.data(), 8);
        cnc_profile_write_bin_init(b.r.data(), 8);
        char payload[4] = {'a', 'b', 'c', 0};
        check_eq(Write_Bin_String(payload, 3, b.c.data()),
                 cnc_profile_write_bin_string(payload, 3, b.r.data()),
                 "Write_Bin_String", index);
        compare_bin_bytes(b, "Write_Bin_String bytes", index);
        check_eq(Write_Bin_Pos(b.c.data()),
                 cnc_profile_write_bin_pos(b.r.data()),
                 "Write_Bin_String advance", index);
        check_eq(Write_Bin_Length(b.c.data()),
                 cnc_profile_write_bin_length(b.r.data()),
                 "Write_Bin_String length", index);

        // A negative length and a length past 255 are both refused.
        check_eq(Write_Bin_String(payload, -1, b.c.data()),
                 cnc_profile_write_bin_string(payload, -1, b.r.data()),
                 "Write_Bin_String negative", index);
        check_eq(Write_Bin_String(payload, 256, b.c.data()),
                 cnc_profile_write_bin_string(payload, 256, b.r.data()),
                 "Write_Bin_String over 255", index);
        compare_bin_bytes(b, "Write_Bin_String refused bytes", index);
    }
}

} // namespace

int main() {
    int index = 0;

    std::printf("== the shipped profile dialect ==\n");
    run_case("[Sound]\r\nCard=0x220\r\nIRQ=5\r\nDMA=1\r\n"
             "Port=0x388\r\nBitsPerSample=16\r\nChannels=2\r\n"
             "Speed=22050\r\nReverse=0\r\n[Language]\r\nLanguage=ENG\r\n",
             "full CRLF profile", index);
    run_case("[Sound]\nCard=0x1f\nIRQ=7\nDMA=3\n[Language]\nLanguage=ENG\n",
             "LF profile", index);
    run_case("", "empty buffer", index);
    run_case("[Sound]", "section header only, no newline", index);
    run_case("[Sound]\r\nIRQ = 9 \r\nCard = 0x10 \r\n",
             "spaces around '='", index);
    run_case("[sound]\r\nirq=3\r\nCARD=0X12C\r\n", "lower-case names", index);
    run_case("[Sound]\r\nIRQ=9\r\n[Other]\r\nKey=Value\r\n"
             "[Language]\r\nLanguage=DEU\r\n[Sound]\r\nDMA=2\r\n",
             "duplicate sections", index);
    run_case("[Sound]\r\nIRQ=12345678901234567890\r\n"
             "Card=0xDEADBEEF\r\n",
             "long and overflowing values", index);
    run_case("[Sound]\r\nIRQ=0x10\r\nCard=-0x10\r\nPort=  0x7f\r\n",
             "hex forms", index);
    // `WWGetPrivateProfileHex` leaves `card` uninitialized when `sscanf("%x")`
    // fails, so only the decimal entry here is non-numeric; the card and port
    // stay parseable, because an uninitialized read has no value to compare.
    run_case("[Sound]\r\nIRQ=abc\r\nCard=0x10\r\nPort=0x20\r\n",
             "non-numeric decimal value", index);
    run_case("[Sound]\r\nIRQ=1\r\n\r\n[Empty]\r\n\r\n[Language]\r\n"
             "Language=ENG\r\n",
             "empty section in the middle", index);

    std::printf("== the null shortcuts ==\n");
    compare_null_guards(index);

    std::printf("== the binary serialisation helpers ==\n");
    run_binary(index);

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
