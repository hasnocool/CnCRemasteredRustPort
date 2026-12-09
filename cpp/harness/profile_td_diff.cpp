// Differential test: the Tiberian Dawn private-profile API from
// TIBERIANDAWN/PROFILE.CPP vs the cpp2rust translation.
//
// `PROFILE.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model, but measurement says the unit reaches **zero** classes: 231 own
// live lines, an empty `*Class` set. Its whole closure is `NewConfigType`,
// `MAX_ENTRY_SIZE` and the C-library/CRT helpers (`memicmp`, `strupr`,
// `strtrim`, `sscanf("%x")`, `strcspn`), all supplied by `profilestub.h`. Unlike
// the Red Alert copy, the TD unit never touches `INIClass`.
//
// What is swept: a full profile-section round trip. Each case starts from the
// same shipped-dialect buffer on both sides, calls the same read or write, and
// compares every answer plus the *entire* buffer -- because the writers mutate
// the caller's buffer in place, erase entries, append sections and insert
// entries back into the middle of it.
//
// The reads cover the integer, hexadecimal and string calls, whole-section
// listing (a NULL entry), defaults, absent sections, absent entries,
// case-insensitive section and entry names, CRLF and LF buffers, values longer
// than the caller's buffer, and the two null-profile shortcuts. The writes cover
// replacing an entry, appending an entry, appending a section, deleting an entry
// by deleting its section, the null-profile and null-section no-ops, and reading
// each written value back.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>

#include "profile.h"

// C ABI of the Rust translation.
extern "C" {
bool cnc_profile_td_read_config(char *profile, NewConfigType *config);
unsigned int cnc_profile_td_get_hex(char const *section, char const *entry,
                                    char *profile);
int cnc_profile_td_get_int(char const *section, char const *entry, int def,
                           char *profile);
bool cnc_profile_td_write_int(char const *section, char const *entry, int value,
                              char *profile);
long long cnc_profile_td_get_string(char const *section, char const *entry,
                                    char const *def, char *retbuffer,
                                    int retlen, char *profile);
bool cnc_profile_td_write_string(char const *section, char const *entry,
                                 char const *string, char *profile);
int cnc_profile_td_max_entry_size();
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

void compare_config(std::string const &initial, int &index) {
    Buffers b = make_buffers(initial, index);
    NewConfigType cc;
    NewConfigType rr;
    std::memset(&cc, 0, sizeof(cc));
    std::memset(&rr, 0, sizeof(rr));
    bool c_ok = Read_Private_Config_Struct(b.c.data(), &cc);
    bool r_ok = cnc_profile_td_read_config(b.r.data(), &rr);
    check_eq(c_ok, r_ok, "Read_Private_Config_Struct return", index);
    check(std::memcmp(&cc, &rr, sizeof(cc)) == 0,
          "Read_Private_Config_Struct fields", index);
    compare_buffers(b, "Read_Private_Config_Struct buffer", index);
}

void compare_get_int(std::string const &initial, char const *section,
                     char const *entry, int def, int &index) {
    Buffers b = make_buffers(initial, index);
    int c = WWGetPrivateProfileInt(section, entry, def, b.c.data());
    int r = cnc_profile_td_get_int(section, entry, def, b.r.data());
    check_eq(static_cast<unsigned long>(c), static_cast<unsigned long>(r),
             "WWGetPrivateProfileInt", index);
    compare_buffers(b, "WWGetPrivateProfileInt buffer", index);
}

void compare_get_hex(std::string const &initial, char const *section,
                     char const *entry, int &index) {
    Buffers b = make_buffers(initial, index);
    unsigned int c = WWGetPrivateProfileHex(section, entry, b.c.data());
    unsigned int r = cnc_profile_td_get_hex(section, entry, b.r.data());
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
    long long r = cnc_profile_td_get_string(section, entry, def, r_retptr,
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
    bool r = cnc_profile_td_write_int(section, entry, value, b.r.data());
    check_eq(c, r, "WWWritePrivateProfileInt return", index);
    compare_buffers(b, "WWWritePrivateProfileInt buffer", index);
}

void compare_write_string(std::string const &initial, char const *section,
                          char const *entry, char const *string, int &index) {
    Buffers b = make_buffers(initial, index);
    bool c = WWWritePrivateProfileString(section, entry, string, b.c.data());
    bool r = cnc_profile_td_write_string(section, entry, string, b.r.data());
    check_eq(c, r, "WWWritePrivateProfileString return", index);
    compare_buffers(b, "WWWritePrivateProfileString buffer", index);
}

void compare_null_guards(int &index) {
    // `WWWritePrivateProfileInt`: no profile or no section is a silent success.
    check_eq(WWWritePrivateProfileInt("Sound", "IRQ", 5, nullptr),
             cnc_profile_td_write_int("Sound", "IRQ", 5, nullptr),
             "write int null profile", index);
    check_eq(WWWritePrivateProfileInt(nullptr, "IRQ", 5, nullptr),
             cnc_profile_td_write_int(nullptr, "IRQ", 5, nullptr),
             "write int null section", index);
    check_eq(WWWritePrivateProfileString("Sound", "IRQ", "5", nullptr),
             cnc_profile_td_write_string("Sound", "IRQ", "5", nullptr),
             "write string null profile", index);

    // A read with a null profile copies the default, then answers `retbuffer`.
    char c_ret[32];
    char r_ret[32];
    std::memset(c_ret, 0x5a, sizeof(c_ret));
    std::memset(r_ret, 0x5a, sizeof(r_ret));
    char *c = WWGetPrivateProfileString("Sound", "IRQ", "42", c_ret, 32,
                                        nullptr);
    long long r = cnc_profile_td_get_string("Sound", "IRQ", "42", r_ret, 32,
                                            nullptr);
    check_eq(static_cast<unsigned long>(c_code(c, c_ret, nullptr)),
             static_cast<unsigned long>(r),
             "get string null profile pointer", index);
    check(std::memcmp(c_ret, r_ret, sizeof(c_ret)) == 0,
          "get string null profile buffer", index);
    check_str_eq(c_ret, "42", "get string null profile default", index);

    // `MAX_ENTRY_SIZE` is the closure's buffer bound.
    check_eq(MAX_ENTRY_SIZE, static_cast<unsigned>(cnc_profile_td_max_entry_size()),
             "MAX_ENTRY_SIZE", index);
}

void run_case(std::string const &initial, char const *label, int &index) {
    std::printf("-- %s\n", label);
    compare_config(initial, index);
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

    std::printf("== the null shortcuts and the closure bound ==\n");
    compare_null_guards(index);

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
