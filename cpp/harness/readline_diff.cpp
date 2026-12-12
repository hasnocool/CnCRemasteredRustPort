// Differential test: REDALERT/READLINE.CPP vs the cpp2rust translation.
//
// Both sides see identical bytes and identical storage sizes. The stream
// overload runs over a C++ `MemoryStraw` and a Rust `Source`; the file overload
// runs over a C++ `MemoryFile` and the Rust port's callback-backed `FileClass`.
// The file cases also compare the observable file state after the call -- the
// position, the open flag, and how many times Open and Close ran -- because
// `FileStraw`'s open/close policy is half of the unit.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstddef>
#include <string>
#include <vector>

#include "readline.h"
#include "xstraw.h"
#include "wwfile.h"

// The shipped header declares `strtrim`, but READLINE.CPP defines
// `strtrimcpp`; the harness calls the definition, as the unit's own body does.
void strtrimcpp(char *buffer);

// Must match `cnc_readline::FileClassCallbacks` exactly.
struct FileClassCallbacks {
    void *ctx;
    int (*is_open)(void *ctx);
    int (*is_available)(void *ctx, int forced);
    int (*open)(void *ctx, int rights);
    int64_t (*read)(void *ctx, void *buffer, int64_t size);
    void (*close)(void *ctx);
};

// C ABI of the Rust translation.
extern "C" {
int cnc_readline_strtrim(char *buffer);
int cnc_readline_read_line(void *source, char *buffer, int len, int *eof);
int cnc_readline_read_line_file(const FileClassCallbacks *cb, char *buffer,
                                int len, int *eof);
void *cnc_readline_source_create(const void *data, int length);
void cnc_readline_source_destroy(void *source);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long c, long r, const char *what, int len, const char *data) {
    checks++;
    if (c != r) {
        std::printf("FAIL %s (case %d, len %d): C++ %ld vs Rust %ld\n",
                    what, checks, len, c, r);
        failures++;
    }
    (void)data;
}

void check_mem(const void *c, const void *r, size_t n, const char *what) {
    checks++;
    if (std::memcmp(c, r, n) != 0) {
        std::printf("FAIL %s (case %d): C++ vs Rust differ\n", what, checks);
        const unsigned char *cc = (const unsigned char *)c;
        const unsigned char *rr = (const unsigned char *)r;
        for (size_t i = 0; i < n; ++i) {
            if (cc[i] != rr[i]) {
                std::printf("  byte %zu: C++ %u Rust %u\n", i, cc[i], rr[i]);
                break;
            }
        }
        failures++;
    }
}

// A `Straw` over a byte string, the C++ stream side.
class MemoryStraw : public Straw {
public:
    explicit MemoryStraw(const std::string &data) : Data(data), Pos(0) {}
    int Get(void *source, int slen) override {
        if (source == NULL || slen <= 0) return 0;
        size_t remaining = Data.size() - Pos;
        size_t n = (size_t)slen < remaining ? (size_t)slen : remaining;
        if (n != 0) {
            std::memcpy(source, Data.data() + Pos, n);
            Pos += n;
        }
        return (int)n;
    }
private:
    std::string Data;
    size_t Pos;
};

// A `FileClass` over a byte string, the C++ file side.
class MemoryFile : public FileClass {
public:
    explicit MemoryFile(const std::string &data)
        : Data(data), Pos(0), IsOpenFlag(false), Available(true), AllowOpen(true),
          StopAfter((size_t)-1), Opens(0), Closes(0) {}

    char const *File_Name(void) const override { return "memory"; }
    char const *Set_Name(char const *filename) override { return filename; }
    int Create(void) override { return 0; }
    int Delete(void) override { return 0; }
    int Is_Available(int forced = false) override { (void)forced; return Available ? 1 : 0; }
    int Is_Open(void) const override { return IsOpenFlag ? 1 : 0; }
    int Open(char const *, int rights = READ) override { return Open(rights); }
    int Open(int rights = READ) override {
        (void)rights;
        Opens++;
        if (!AllowOpen) return 0;
        IsOpenFlag = true;
        return 1;
    }
    cnc_long Read(void *buffer, cnc_long size) override {
        if (!IsOpenFlag || size <= 0) return 0;
        if (Pos >= StopAfter) return 0;
        size_t remaining = Data.size() - Pos;
        size_t n = (size_t)size < remaining ? (size_t)size : remaining;
        if (n != 0) {
            std::memcpy(buffer, Data.data() + Pos, n);
            Pos += n;
        }
        return (cnc_long)n;
    }
    cnc_long Seek(cnc_long, int = SEEK_CUR) override { return 0; }
    cnc_long Size(void) override { return (cnc_long)Data.size(); }
    cnc_long Write(void const *, cnc_long) override { return 0; }
    void Close(void) override {
        Closes++;
        IsOpenFlag = false;
    }
    void Error(int, int = false, char const * = NULL) override {}

    std::string Data;
    size_t Pos;
    bool IsOpenFlag;
    bool Available;
    bool AllowOpen;
    size_t StopAfter;
    size_t Opens;
    size_t Closes;
};

int cb_is_open(void *ctx) { return ((MemoryFile *)ctx)->Is_Open(); }
int cb_is_available(void *ctx, int forced) {
    return ((MemoryFile *)ctx)->Is_Available(forced);
}
int cb_open(void *ctx, int rights) { return ((MemoryFile *)ctx)->Open(rights); }
int64_t cb_read(void *ctx, void *buffer, int64_t size) {
    return ((MemoryFile *)ctx)->Read(buffer, (cnc_long)size);
}
void cb_close(void *ctx) { ((MemoryFile *)ctx)->Close(); }

FileClassCallbacks callbacks_for(MemoryFile &file) {
    FileClassCallbacks cb = {
        &file, cb_is_open, cb_is_available, cb_open, cb_read, cb_close,
    };
    return cb;
}

// --- strtrim -------------------------------------------------------------
void check_strtrim(const char *text) {
    unsigned char cbuf[128];
    unsigned char rbuf[128];
    std::memset(cbuf, 0x7f, sizeof(cbuf));
    std::memset(rbuf, 0x7f, sizeof(rbuf));
    size_t n = std::strlen(text);
    std::memcpy(cbuf, text, n + 1);
    std::memcpy(rbuf, text, n + 1);

    int c = (int)std::strlen(text);
    strtrimcpp((char *)cbuf);
    c = (int)std::strlen((char *)cbuf);
    int r = cnc_readline_strtrim((char *)rbuf);
    check_eq(c, r, "strtrim return", 0, text);
    check_mem(cbuf, rbuf, sizeof(cbuf), "strtrim buffer");
}

// --- Read_Line(Straw &) --------------------------------------------------
void check_stream(const std::string &data, int len, bool repeat) {
    // The whole stream, one line at a time, until either side reports eof.
    MemoryStraw cstraw(data);
    void *rsrc = cnc_readline_source_create(data.data(), (int)data.size());
    size_t max = len > 0 ? (size_t)len : 1;
    std::vector<unsigned char> cbuf(max, 0x7f);
    std::vector<unsigned char> rbuf(max, 0x7f);

    for (int line = 0; line < 32; ++line) {
        bool ceof = false;
        int reof = -1;
        std::memset(cbuf.data(), 0x7f, cbuf.size());
        std::memset(rbuf.data(), 0x7f, rbuf.size());
        int cn = Read_Line(cstraw, (char *)cbuf.data(), len, ceof);
        int rn = cnc_readline_read_line(rsrc, (char *)rbuf.data(), len, &reof);
        check_eq(cn, rn, "Read_Line(Straw) return", len, data.c_str());
        check_eq(ceof ? 1 : 0, reof, "Read_Line(Straw) eof", len, data.c_str());
        check_mem(cbuf.data(), rbuf.data(), cbuf.size(), "Read_Line(Straw) buffer");
        if (!repeat || ceof) break;
    }
    cnc_readline_source_destroy(rsrc);
}

// --- Read_Line(FileClass &) ----------------------------------------------
struct FileExpect {
    bool open;
    bool available;
    bool allow_open;
    size_t stop_after;
    bool start_open;
};

void check_file(const std::string &data, int len, bool repeat,
                FileExpect e) {
    MemoryFile cfile(data);
    MemoryFile rfile(data);
    cfile.IsOpenFlag = e.start_open;
    rfile.IsOpenFlag = e.start_open;
    cfile.Available = rfile.Available = e.available;
    cfile.AllowOpen = rfile.AllowOpen = e.allow_open;
    cfile.StopAfter = rfile.StopAfter = e.stop_after;
    FileClassCallbacks cb = callbacks_for(rfile);

    size_t max = len > 0 ? (size_t)len : 1;
    std::vector<unsigned char> cbuf(max, 0x7f);
    std::vector<unsigned char> rbuf(max, 0x7f);

    for (int line = 0; line < 32; ++line) {
        bool ceof = false;
        int reof = -1;
        std::memset(cbuf.data(), 0x7f, cbuf.size());
        std::memset(rbuf.data(), 0x7f, rbuf.size());
        int cn = Read_Line(cfile, (char *)cbuf.data(), len, ceof);
        int rn = cnc_readline_read_line_file(&cb, (char *)rbuf.data(), len, &reof);
        check_eq(cn, rn, "Read_Line(File) return", len, data.c_str());
        check_eq(ceof ? 1 : 0, reof, "Read_Line(File) eof", len, data.c_str());
        check_mem(cbuf.data(), rbuf.data(), cbuf.size(), "Read_Line(File) buffer");
        check_eq((long)cfile.Pos, (long)rfile.Pos, "Read_Line(File) position", len, data.c_str());
        check_eq(cfile.Is_Open(), rfile.Is_Open(), "Read_Line(File) open state", len, data.c_str());
        check_eq((long)cfile.Opens, (long)rfile.Opens, "Read_Line(File) opens", len, data.c_str());
        check_eq((long)cfile.Closes, (long)rfile.Closes, "Read_Line(File) closes", len, data.c_str());
        if (!repeat || ceof) break;
    }
}

} // namespace

int main() {
    // strtrim: every shape the shipped strip distinguishes.
    const char *trims[] = {
        "",
        " ",
        "   \t\r\n",
        "hello",
        "  hello  ",
        "\t\r\n hello \t\r\n",
        "a b\tc",
        "x",
        "\x0b\x0c payload \x0b\x0c",
        " \t \r\n\r\n ",
        "trailing only   ",
        "   leading only",
        "internal\nnewline",
        "\r\r\rkeep\r\r\r",
    };
    for (size_t i = 0; i < sizeof(trims) / sizeof(trims[0]); ++i) {
        check_strtrim(trims[i]);
    }
    check_eq(0, cnc_readline_strtrim(NULL), "strtrim(null)", 0, "");

    // Read_Line: line shapes, with the three EOF shapes that matter.
    const std::string loads[] = {
        std::string("hello\r\nworld\r\n"),
        std::string("  hi  \nnext\n"),
        std::string("a\rb\r\n"),
        std::string("one\ntwo\nthree\n"),
        std::string("tail"),
        std::string("tail\n"),
        std::string(""),
        std::string("\n"),
        std::string("\r\n"),
        std::string("   \r\n"),
        std::string("abcdefghij\r\n"),
        std::string("x\n\n\ny\n"),
        std::string("caf\xE9\r\n"),
        std::string("\t\v\f\r\n"),
    };
    const int lens[] = {0, 1, 2, 3, 4, 5, 8, 16, 32};

    for (size_t i = 0; i < sizeof(loads) / sizeof(loads[0]); ++i) {
        for (size_t j = 0; j < sizeof(lens) / sizeof(lens[0]); ++j) {
            check_stream(loads[i], lens[j], false);
            check_stream(loads[i], lens[j], true);
        }
    }

    // File overload: normal, already open, unavailable, refused open, and a
    // short read part-way through a line.
    FileExpect normal = {false, true, true, (size_t)-1, false};
    FileExpect already = {true, true, true, (size_t)-1, true};
    FileExpect unavailable = {false, false, true, (size_t)-1, false};
    FileExpect refused = {false, true, false, (size_t)-1, false};

    for (size_t i = 0; i < sizeof(loads) / sizeof(loads[0]); ++i) {
        for (size_t j = 0; j < sizeof(lens) / sizeof(lens[0]); ++j) {
            check_file(loads[i], lens[j], false, normal);
            check_file(loads[i], lens[j], false, already);
            check_file(loads[i], lens[j], false, unavailable);
            check_file(loads[i], lens[j], false, refused);
        }
    }

    FileExpect short_read = {false, true, true, 2, false};
    const std::string partials[] = {
        std::string("abcdef\n"),
        std::string("ab\ncd\n"),
        std::string("a"),
    };
    for (size_t i = 0; i < sizeof(partials) / sizeof(partials[0]); ++i) {
        for (size_t j = 0; j < sizeof(lens) / sizeof(lens[0]); ++j) {
            check_file(partials[i], lens[j], false, short_read);
        }
    }

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
