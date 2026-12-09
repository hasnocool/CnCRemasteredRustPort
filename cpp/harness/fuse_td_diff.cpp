// Differential test: `FuseClass` from TIBERIANDAWN/FUSE.CPP vs the cpp2rust
// translation, for the Tiberian Dawn twin.
//
// The shipped unit includes only `function.h`, the umbrella that pulls in the
// whole object model. Measured, it supplied eight names: `COORDINATE`,
// `Distance`, `MAX`, `MIN`, `ICON_LEPTON_W`, `Coord_X`, `Coord_Y` and the
// save-game `FileClass`. The TD copy passes its arguments to
// `WIN32LIB/WWSTD.H`'s upper-case `MAX`/`MIN` templates (the RA copy uses
// `JSHELL.H`'s lower-case pair), and its `Coord_X`/`Coord_Y` are `short`-returning
// (`FUNCTION.H`), so `Coord_X(0xFFFF)` is `-1` -- the TD difference from the RA
// twin, whose stub returns an unsigned `LEPTON`.
//
// What this harness sweeps, and where the interesting behaviour is:
//
//   * **The coordinate readers and the near-metric.** Both sides split every
//     coordinate the same way, and a 100x100 square is 150, not 141.
//   * **The arming clamp.** A shorter time is raised to the arming delay, and
//     both are clamped to a byte.
//   * **An unarmed fuse reports true**, because `!Timer` fires on the first
//     checkup.
//   * **The frame that exhausts arming returns false**; the closeness test runs
//     on the frame after.
//   * **The closeness test fires when the distance is *larger* than the one last
//     recorded**, under an icon width of 256 -- a passed-by detection.
//   * **The round trip through both halves.** The C++ side writes with its own
//     `FileClass`, the Rust side reads that file; the Rust side writes with its
//     own file object, the C++ side reads that one. Each write is flushed, which
//     is the stdio-buffering defect this sweep exists to catch.
//
// Both halves compile the same extraction, so what is compared is `FuseClass`'s
// own logic against a shared closure.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <vector>

#define private public
#include "../extracted/fuse_td/fuse.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_fuse_td_create();
void cnc_fuse_td_destroy(void *handle);
unsigned int cnc_fuse_td_timer(void const *handle);
unsigned int cnc_fuse_td_arming(void const *handle);
unsigned int cnc_fuse_td_head_to(void const *handle);
int cnc_fuse_td_proximity(void const *handle);
unsigned int cnc_fuse_td_target(void const *handle);
void cnc_fuse_td_arm(void *handle, unsigned int location, unsigned int target,
                     int timeto, int arming);
int cnc_fuse_td_checkup(void *handle, unsigned int newlocation);
int cnc_fuse_td_write(void *handle, void *file);
int cnc_fuse_td_read(void *handle, void *file);
int cnc_fuse_td_distance(unsigned int from, unsigned int to);
int cnc_fuse_td_coord_x(unsigned int coord);
int cnc_fuse_td_coord_y(unsigned int coord);

void *cnc_fuse_td_file_object(char const *filename);
void cnc_fuse_td_file_destroy(void *handle);
int cnc_fuse_td_file_is_open(void const *handle);
int cnc_fuse_td_file_is_available(void const *handle);
int cnc_fuse_td_file_open(void *handle, int rights);
int cnc_fuse_td_file_read(void *handle, void *out, int len);
int cnc_fuse_td_file_write(void *handle, void const *src, int len);
int cnc_fuse_td_file_seek(void *handle, int pos, int dir);
int cnc_fuse_td_file_size(void const *handle);
void cnc_fuse_td_file_close(void *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
    checks++;
    if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
    checks++;
    if (c != r) {
        std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
        failures++;
    }
}

/// Both halves' view of a fuse after an operation. Structurally identical: the
/// same five reads, only the entry point differing.
struct Snapshot {
    unsigned char timer;
    unsigned char arming;
    unsigned int head_to;
    short proximity;
    unsigned int target;
};

Snapshot c_side(FuseClass &f) {
    Snapshot s;
    s.timer = f.Timer;
    s.arming = f.Arming;
    s.head_to = f.HeadTo;
    s.proximity = f.Proximity;
    s.target = f.Fuse_Target();
    return s;
}

Snapshot rust_side(void *f) {
    Snapshot s;
    s.timer = (unsigned char)cnc_fuse_td_timer(f);
    s.arming = (unsigned char)cnc_fuse_td_arming(f);
    s.head_to = cnc_fuse_td_head_to(f);
    s.proximity = (short)cnc_fuse_td_proximity(f);
    s.target = cnc_fuse_td_target(f);
    return s;
}

/// Every recorded value, checked on BOTH sides and against the expected value.
void check_snapshot(Snapshot c, Snapshot r, Snapshot expected, char const *what,
                    int &index) {
    check_eq((long)c.timer, (long)r.timer, what, index++);
    check_eq((long)c.timer, (long)expected.timer, what, index++);
    check_eq((long)r.timer, (long)expected.timer, what, index++);

    check_eq((long)c.arming, (long)r.arming, what, index++);
    check_eq((long)c.arming, (long)expected.arming, what, index++);
    check_eq((long)r.arming, (long)expected.arming, what, index++);

    check_eq((long)c.head_to, (long)r.head_to, what, index++);
    check_eq((long)c.head_to, (long)expected.head_to, what, index++);
    check_eq((long)r.head_to, (long)expected.head_to, what, index++);

    check_eq((long)c.proximity, (long)r.proximity, what, index++);
    check_eq((long)c.proximity, (long)expected.proximity, what, index++);
    check_eq((long)r.proximity, (long)expected.proximity, what, index++);

    check_eq((long)c.target, (long)r.target, what, index++);
    check_eq((long)c.target, (long)expected.target, what, index++);
    check_eq((long)r.target, (long)expected.target, what, index++);
}

std::vector<char> read_all(char const *path) {
    FILE *h = fopen(path, "rb");
    std::vector<char> out;
    int ch;
    while (h && (ch = fgetc(h)) != EOF) out.push_back((char)ch);
    if (h) fclose(h);
    return out;
}

} // namespace

int main() {
    int index = 0;

    std::printf("==> COORDINATE's width, halves and signed short readers\n");
    {
        check_eq((long)sizeof(COORDINATE), 4,
                 "COORDINATE is 32 bits on both sides", index++);
        bool ok = true;
        for (unsigned int c = 0; c < 512; c++) {
            if (Coord_X(c) != cnc_fuse_td_coord_x(c) ||
                Coord_Y(c) != cnc_fuse_td_coord_y(c)) {
                ok = false;
                break;
            }
        }
        check(ok, "and both halves read every coordinate the same way", index++);
        // TD's one-liners return `short`: 0xFFFF is -1, not 65535.
        check_eq((long)Coord_X(0xFFFFu), -1L,
                 "C++ Coord_X(0xFFFF) sign-extends", index++);
        check_eq((long)cnc_fuse_td_coord_x(0xFFFFu), -1L,
                 "Rust Coord_X(0xFFFF) sign-extends", index++);
        check_eq((long)Coord_Y(0x8000u << 16), -32768L,
                 "C++ Coord_Y(0x8000 high) sign-extends", index++);
        check_eq((long)cnc_fuse_td_coord_y(0x8000u << 16), -32768L,
                 "Rust Coord_Y(0x8000 high) sign-extends", index++);
    }

    std::printf("==> the shipped Distance, routed onto cnc_coord\n");
    {
        bool ok = true;
        for (unsigned int a = 0; a < 512; a += 7) {
            for (unsigned int b = 0; b < 512; b += 11) {
                if (Distance(a, b) != cnc_fuse_td_distance(a, b)) { ok = false; }
            }
        }
        check(ok, "the two Distance implementations agree over a grid", index++);
        check_eq((long)Distance(0, (100u << 16) | 100u), 150L,
                 "C++ a 100x100 square is 150, not 141", index++);
        check_eq((long)cnc_fuse_td_distance(0, (100u << 16) | 100u), 150L,
                 "Rust a 100x100 square is 150, not 141", index++);
    }

    std::printf("==> the arming clamp\n");
    {
        FuseClass cpp;
        void *rust = cnc_fuse_td_create();

        cpp.Arm_Fuse(0, (1024u << 16) | 0u, 5, 40);
        cnc_fuse_td_arm(rust, 0, (1024u << 16) | 0u, 5, 40);
        Snapshot expected = {40, 40, (1024u << 16) | 0u, 1024, (1024u << 16) | 0u};
        check_snapshot(c_side(cpp), rust_side(rust), expected,
                       "both raised the time to the arming delay", index);

        cpp.Arm_Fuse(0, (16u << 16) | 0u, 0x1FF, 0x2FF);
        cnc_fuse_td_arm(rust, 0, (16u << 16) | 0u, 0x1FF, 0x2FF);
        Snapshot clamped = {0xFF, 0xFF, (16u << 16) | 0u, 16, (16u << 16) | 0u};
        check_snapshot(c_side(cpp), rust_side(rust), clamped,
                       "and both clamped to a byte", index);

        cnc_fuse_td_destroy(rust);
    }

    std::printf("==> an unarmed fuse reports true\n");
    {
        FuseClass cpp;
        void *rust = cnc_fuse_td_create();
        bool c = cpp.Fuse_Checkup(0);
        int r = cnc_fuse_td_checkup(rust, 0);
        check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "both agree on the result", index++);
        check(c, "C++ reports true -- `!Timer` fires", index++);
        check(r != 0, "Rust reports true -- `!Timer` fires", index++);
        Snapshot expected = {0, 0, 0, 0, 0};
        check_snapshot(c_side(cpp), rust_side(rust), expected,
                       "and their states agree", index);
        cnc_fuse_td_destroy(rust);
    }

    std::printf("==> an arming fuse, frame by frame\n");
    {
        unsigned int const target = 0;      // standing on it, so closeness would fire
        FuseClass cpp;
        void *rust = cnc_fuse_td_create();
        cpp.Arm_Fuse(0, target, 30, 20);
        cnc_fuse_td_arm(rust, 0, target, 30, 20);
        bool ok = true;
        for (int frame = 0; frame < 20; frame++) {
            bool c = cpp.Fuse_Checkup(target);
            int r = cnc_fuse_td_checkup(rust, target);
            if ((c ? 1 : 0) != (r ? 1 : 0) || c) { ok = false; break; }
        }
        check(ok, "both agree every arming frame returns false", index++);
        Snapshot exhausted = {30 - 20, 0, target, 0, target};
        check_snapshot(c_side(cpp), rust_side(rust), exhausted,
                       "the frame that exhausts arming", index);

        bool c = cpp.Fuse_Checkup(target);
        int r = cnc_fuse_td_checkup(rust, target);
        check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "the next frame agrees", index++);
        check(c, "C++ fires on the frame after the exhaustion", index++);
        check(r != 0, "Rust fires on the frame after the exhaustion", index++);
        Snapshot fired = {30 - 20 - 1, 0, target, 0, target};
        check_snapshot(c_side(cpp), rust_side(rust), fired,
                       "and the timer walked down on it", index);
        cnc_fuse_td_destroy(rust);
    }

    std::printf("==> a fuse with no arming, on the timer\n");
    {
        unsigned int const target = (0x2000u << 16) | 0x2000u;
        unsigned int const spot = (0x0001u << 16) | 0x0001u;
        FuseClass cpp;
        void *rust = cnc_fuse_td_create();
        cpp.Arm_Fuse(0, target, 8, 0);
        cnc_fuse_td_arm(rust, 0, target, 8, 0);
        bool ok = true;
        for (int frame = 0; frame < 7; frame++) {
            bool c = cpp.Fuse_Checkup(spot);
            int r = cnc_fuse_td_checkup(rust, spot);
            if ((c ? 1 : 0) != (r ? 1 : 0) || c) { ok = false; break; }
        }
        check(ok, "both agree on the first seven frames", index++);
        Snapshot seven = {1, 0, target, 12286, target};
        check_snapshot(c_side(cpp), rust_side(rust), seven,
                       "and both walked the timer to one", index);
        bool c = cpp.Fuse_Checkup(spot);
        int r = cnc_fuse_td_checkup(rust, spot);
        check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "the eighth frame agrees", index++);
        check(c, "C++ fires when the timer runs out", index++);
        check(r != 0, "Rust fires when the timer runs out", index++);
        cnc_fuse_td_destroy(rust);
    }

    std::printf("==> the closeness test, near and moving away\n");
    {
        // Near enough fires outright, and the early return leaves Proximity alone.
        {
            FuseClass cpp;
            void *rust = cnc_fuse_td_create();
            cpp.Arm_Fuse(0, (16u << 16) | 0u, 60, 0);
            cnc_fuse_td_arm(rust, 0, (16u << 16) | 0u, 60, 0);
            unsigned int const spot = (4u << 16) | 0u;
            bool c = cpp.Fuse_Checkup(spot);
            int r = cnc_fuse_td_checkup(rust, spot);
            check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "inside 16 lepton agrees", index++);
            check(c, "C++ fires inside 16 lepton", index++);
            check(r != 0, "Rust fires inside 16 lepton", index++);
            Snapshot expected = {60 - 1, 0, (16u << 16) | 0u, 16, (16u << 16) | 0u};
            check_snapshot(c_side(cpp), rust_side(rust), expected,
                           "and the early return leaves Proximity alone", index);
            cnc_fuse_td_destroy(rust);
        }
        // Moving away while close: 100 stands as the armed proximity, 50 records,
        // 75 is larger and under the width so it fires.
        {
            FuseClass cpp;
            void *rust = cnc_fuse_td_create();
            cpp.Arm_Fuse((0x64u << 16) | 0u, 0, 60, 0);
            cnc_fuse_td_arm(rust, (0x64u << 16) | 0u, 0, 60, 0);

            bool c = cpp.Fuse_Checkup((0x32u << 16) | 0u);
            int r = cnc_fuse_td_checkup(rust, (0x32u << 16) | 0u);
            check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "50 lepton agrees", index++);
            check(!c, "C++ 50 lepton is smaller, only records", index++);
            check(r == 0, "Rust 50 lepton is smaller, only records", index++);
            Snapshot recorded = {60 - 1, 0, 0, 50, 0};
            check_snapshot(c_side(cpp), rust_side(rust), recorded,
                           "and the new proximity replaces the old", index);

            c = cpp.Fuse_Checkup((0x4Bu << 16) | 0u);
            r = cnc_fuse_td_checkup(rust, (0x4Bu << 16) | 0u);
            check_eq(c ? 1 : 0, (long)(r ? 1 : 0), "75 lepton agrees", index++);
            check(c, "C++ 75 lepton is larger and under the width, fires", index++);
            check(r != 0, "Rust 75 lepton is larger and under the width, fires", index++);
            Snapshot still = {60 - 2, 0, 0, 50, 0};
            check_snapshot(c_side(cpp), rust_side(rust), still,
                           "and the fired checkup left the recorded value alone", index);
            cnc_fuse_td_destroy(rust);
        }
    }

    std::printf("==> the round trip through both halves\n");
    {
        char const *cpath = "/tmp/cnc_fuse_td_c.bin";
        char const *rpath = "/tmp/cnc_fuse_td_r.bin";

        FuseClass cpp;
        void *rust = cnc_fuse_td_create();
        unsigned int const location = (0x123u << 16) | 0x456u;
        unsigned int const target = (0xABCu << 16) | 0xDEFu;
        cpp.Arm_Fuse(location, target, 77, 33);
        cnc_fuse_td_arm(rust, location, target, 77, 33);
        for (int i = 0; i < 5; i++) {
            cpp.Fuse_Checkup(target);
            cnc_fuse_td_checkup(rust, target);
        }
        Snapshot expected = {77 - 5, 33 - 5, target, 3685, target};
        check_snapshot(c_side(cpp), rust_side(rust), expected,
                       "both halves start the round trip identical", index);

        // Each half writes with its own file object.
        FileClass cpp_file(cpath);
        void *rfile = cnc_fuse_td_file_object(rpath);
        cpp_file.Open(2 /* WRITE */);
        cnc_fuse_td_file_open(rfile, 2 /* WRITE */);
        cpp.Fuse_Write(cpp_file);
        cnc_fuse_td_write(rust, rfile);
        cpp_file.Close();
        cnc_fuse_td_file_close(rfile);

        std::vector<char> cbytes = read_all(cpath);
        std::vector<char> rbytes = read_all(rpath);
        check_eq((long)cbytes.size(), 8L,
                 "C++ wrote one byte, one byte, four bytes and two bytes", index++);
        check_eq((long)rbytes.size(), 8L,
                 "Rust wrote one byte, one byte, four bytes and two bytes", index++);
        check(cbytes == rbytes, "and the two files agree byte for byte", index++);

        // The C++ half reads the Rust half's file, and the Rust half reads the
        // C++ half's file. This is the stdio-buffering sweep.
        FuseClass cback;
        FileClass rust_written(rpath);
        rust_written.Open(1 /* READ */);
        cback.Fuse_Read(rust_written);
        rust_written.Close();

        void *rback = cnc_fuse_td_create();
        void *cpp_written = cnc_fuse_td_file_object(cpath);
        cnc_fuse_td_file_open(cpp_written, 1 /* READ */);
        cnc_fuse_td_read(rback, cpp_written);
        cnc_fuse_td_file_close(cpp_written);

        Snapshot c_cross = c_side(cback);
        Snapshot r_cross = rust_side(rback);
        check_snapshot(c_cross, r_cross, expected,
                       "and the cross-half read-back states agree", index);
        check(c_cross.head_to == expected.head_to && r_cross.head_to == expected.head_to,
              "the target survived both directions", index++);

        cnc_fuse_td_file_destroy(cpp_written);
        cnc_fuse_td_destroy(rback);
        cnc_fuse_td_file_destroy(rfile);
        cnc_fuse_td_destroy(rust);
    }

    std::printf("\n");
    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    } else {
        std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
        return 1;
    }
}
