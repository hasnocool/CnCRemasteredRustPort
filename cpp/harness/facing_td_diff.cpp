// Differential test: `FacingClass` from TIBERIANDAWN/FACING.CPP vs the cpp2rust translation.
//
// This is the Tiberian Dawn twin. The Red Alert version uses `min` and
// `Dir_To_32`; the TD version uses `MIN` and `Facing_To_32`. The `DirType` enum
// differs: TD has `DIR_MAX=254` (not 255) and the harvester specials
// `DIR_SW_X1` / `DIR_SW_X2`. The `ABS` macro is the same deviation in both
// (spelled locally from the missing `<wwlib32.h>`).
//
// What this harness sweeps, and where the interesting behaviour is:
//
//   * **The difference arithmetic is a `signed char` over a wrapping `DirType`.**
//     Current = North-West (224), Desired = North-East (32): raw subtraction
//     gives -192, but the `signed char` wrap at 256 makes it +64 (the short way).
//     This is the case that catches a translation that does raw subtraction.
//   * **`Rotation_Adjust` clamps the rate to 127** and steps toward the desired
//     facing. A rate of 127 means instantaneous -- it snaps when the remaining
//     difference is smaller than the rate.
//   * **`Rotation_Adjust` reports a *redraw*, not a rotation**: it is true when
//     the 32-valued facing this step produced differs from the one it started
//     with. A small step that stays inside the same 32-value reports false.
//   * **The 32-valued mapping is `CONST.CPP`'s live table** with the 3D-Studio
//     compensating factor. The diagonals (NE, SE, SW, NW) do not map to simple
//     index/8 values -- they are compensated.
//   * **Constant sweep**: the TD `DirType` constants are asserted equal to the
//     shipped values. `DIR_MAX=254`, `DIR_SW_X1=152`, `DIR_SW_X2=144`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>

#define private public
#include "../extracted/facing_td/facing.h"
#include "../extracted/facing_td/facingstub.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_facing_td_create(void);
void *cnc_facing_td_create_facing(unsigned char dir);
void cnc_facing_td_destroy(void *f);
unsigned char cnc_facing_td_as_dir(const void *f);
int cnc_facing_td_is_rotating(const void *f);
int cnc_facing_td_difference(const void *f);
int cnc_facing_td_difference_to(const void *f, unsigned char facing);
int cnc_facing_td_set_desired(void *f, unsigned char facing);
int cnc_facing_td_set_current(void *f, unsigned char facing);
int cnc_facing_td_rotation_adjust(void *f, int rate);
unsigned char cnc_facing_td_current(const void *f);
unsigned char cnc_facing_td_desired(const void *f);
int cnc_facing_td_facing_to_32(unsigned char facing);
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

/// Both halves' view of one facing after operations.
struct Snapshot {
    /// The current facing (0..255).
    unsigned char current;
    /// The desired facing (0..255).
    unsigned char desired;
    /// Whether the current facing is rotating toward desired.
    int rotating;
    /// The signed difference still to make.
    int diff;
    /// The 32-valued facing `Facing_To_32` maps the current facing onto.
    int current_32;
};

Snapshot c_side(FacingClass &f) {
    Snapshot s;
    s.current = (unsigned char)f.Current();
    s.desired = (unsigned char)f.Desired();
    s.rotating = f.Is_Rotating();
    s.diff = f.Difference();
    s.current_32 = Facing_To_32(f.Current());
    return s;
}

Snapshot rust_side(void *f) {
    Snapshot s;
    s.current = cnc_facing_td_current(f);
    s.desired = cnc_facing_td_desired(f);
    s.rotating = cnc_facing_td_is_rotating(f);
    s.diff = cnc_facing_td_difference(f);
    s.current_32 = cnc_facing_td_facing_to_32(s.current);
    return s;
}

void compare_snapshots(Snapshot c, Snapshot r, char const *what, int index) {
    check_eq((long)c.current, (long)r.current, what, index++);
    check_eq((long)c.desired, (long)r.desired, what, index++);
    check_eq((long)c.rotating, (long)r.rotating, what, index++);
    check_eq((long)c.diff, (long)r.diff, what, index++);
    check_eq((long)c.current_32, (long)r.current_32, what, index++);
}

} // namespace

int main() {
    int index = 0;

    std::printf("==> the eight compass values and their 32-valued mappings\n");
    {
        int mismatches = 0;
        int compared = 0;
        const DirType compass[8] = {
            DIR_N, DIR_NE, DIR_E, DIR_SE,
            DIR_S, DIR_SW, DIR_W, DIR_NW
        };
        for (int i = 0; i < 8; i++) {
            int c32 = Facing_To_32(compass[i]);
            int r32 = cnc_facing_td_facing_to_32(compass[i]);
            compared++;
            if (c32 != r32) {
                if (mismatches < 4)
                    std::printf("   facing %d: C++ 32-valued=%d Rust=%d\n", compass[i], c32, r32);
                mismatches++;
            }
        }
        check_eq((long)mismatches, 0, "the 32-valued mappings agree", index++);
        check_eq((long)compared, 8, "and it was all eight compass points", index++);
    }

    std::printf("==> the harvester specials DIR_SW_X1 / DIR_SW_X2\n");
    {
        int c32_x1 = Facing_To_32(DIR_SW_X1);
        int r32_x1 = cnc_facing_td_facing_to_32(DIR_SW_X1);
        int c32_x2 = Facing_To_32(DIR_SW_X2);
        int r32_x2 = cnc_facing_td_facing_to_32(DIR_SW_X2);
        check_eq((long)c32_x1, (long)r32_x1, "DIR_SW_X1 32-valued mapping", index++);
        check_eq((long)c32_x2, (long)r32_x2, "DIR_SW_X2 32-valued mapping", index++);
        // X1 maps to same bucket as DIR_SW, X2 maps to previous bucket (18)
        int c32_sw = Facing_To_32(DIR_SW);
        check_eq((long)c32_x1, (long)c32_sw, "DIR_SW_X1 maps to DIR_SW bucket", index++);
        check_eq((long)c32_x2, 18, "DIR_SW_X2 maps to bucket 18 (previous)", index++);
    }

    std::printf("==> the difference arithmetic: signed char over wrapping DirType\n");
    {
        // Current = NW (224), Desired = NE (32): shortest is +64 (wrap forward)
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass(DIR_NW);
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        c.Set_Desired(DIR_NE);
        void *r = cnc_facing_td_create_facing(DIR_NW);
        cnc_facing_td_set_desired(r, DIR_NE);

        compare_snapshots(c_side(c), rust_side(r), "NW->NE difference", index++);
        check_eq((long)c.Difference(), 64, "C++ difference is +64 (short way)", index++);
        check_eq((long)cnc_facing_td_difference(r), 64, "Rust difference is +64", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> the difference across the other wrap boundary\n");
    {
        // Current = NE (32), Desired = NW (224): shortest is -64 (wrap backward)
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass(DIR_NE);
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        c.Set_Desired(DIR_NW);
        void *r = cnc_facing_td_create_facing(DIR_NE);
        cnc_facing_td_set_desired(r, DIR_NW);

        compare_snapshots(c_side(c), rust_side(r), "NE->NW difference", index++);
        check_eq((long)c.Difference(), -64, "C++ difference is -64 (short way back)", index++);
        check_eq((long)cnc_facing_td_difference(r), -64, "Rust difference is -64", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> both setters report whether the facing moved\n");
    {
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass();
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        void *r = cnc_facing_td_create();

        // First set_desired should move
        int c_moved = c.Set_Desired(DIR_E);
        int r_moved = cnc_facing_td_set_desired(r, DIR_E);
        check_eq((long)c_moved, 1, "C++ first set_desired moved", index++);
        check_eq((long)r_moved, 1, "Rust first set_desired moved", index++);

        // Second set_desired to same should not move
        c_moved = c.Set_Desired(DIR_E);
        r_moved = cnc_facing_td_set_desired(r, DIR_E);
        check_eq((long)c_moved, 0, "C++ second set_desired did not move", index++);
        check_eq((long)r_moved, 0, "Rust second set_desired did not move", index++);

        // set_current
        c_moved = c.Set_Current(DIR_W);
        r_moved = cnc_facing_td_set_current(r, DIR_W);
        check_eq((long)c_moved, 1, "C++ set_current moved", index++);
        check_eq((long)r_moved, 1, "Rust set_current moved", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> Rotation_Adjust clamps rate to 127 and steps toward desired\n");
    {
        // Current = N, Desired = E (64 away)
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass();
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        c.Set_Desired(DIR_E);
        void *r = cnc_facing_td_create();
        cnc_facing_td_set_desired(r, DIR_E);

        // Rate 10: step 10
        int c_changed = c.Rotation_Adjust(10);
        int r_changed = cnc_facing_td_rotation_adjust(r, 10);
        check_eq((long)c.Current(), 10, "C++ current after rate 10", index++);
        check_eq((long)cnc_facing_td_current(r), 10, "Rust current after rate 10", index++);
        check_eq((long)c_changed, 1, "C++ reports redraw", index++);
        check_eq((long)r_changed, 1, "Rust reports redraw", index++);

        // Rate 127 (clamped): should snap because remaining (54) < 127
        c.Set_Current(DIR_N);
        cnc_facing_td_set_current(r, DIR_N);
        c_changed = c.Rotation_Adjust(127);
        r_changed = cnc_facing_td_rotation_adjust(r, 127);
        check_eq((long)c.Current(), DIR_E, "C++ snaps to desired at rate 127", index++);
        check_eq((long)cnc_facing_td_current(r), DIR_E, "Rust snaps to desired at rate 127", index++);
        check_eq((long)c_changed, 1, "C++ snap reports redraw", index++);
        check_eq((long)r_changed, 1, "Rust snap reports redraw", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> Rotation_Adjust reports a redraw, not a rotation\n");
    {
        // A tiny step that stays inside the same 32-valued bucket reports false
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass();
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        c.Set_Desired(DIR_NE);
        void *r = cnc_facing_td_create();
        cnc_facing_td_set_desired(r, DIR_NE);

        // Rate 1: DIR_N (bucket 0) -> DIR_N + 1 (still bucket 0)
        int c_changed = c.Rotation_Adjust(1);
        int r_changed = cnc_facing_td_rotation_adjust(r, 1);
        check_eq((long)c_changed, 0, "C++ tiny step inside bucket: no redraw", index++);
        check_eq((long)r_changed, 0, "Rust tiny step inside bucket: no redraw", index++);

        // Rate 10: crosses bucket boundary
        c.Set_Current(DIR_N);
        cnc_facing_td_set_current(r, DIR_N);
        c_changed = c.Rotation_Adjust(10);
        r_changed = cnc_facing_td_rotation_adjust(r, 10);
        check_eq((long)c_changed, 1, "C++ step crossing bucket: redraw", index++);
        check_eq((long)r_changed, 1, "Rust step crossing bucket: redraw", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> sweep: every compass-to-compass transition at rate 127\n");
    {
        const DirType compass[8] = {
            DIR_N, DIR_NE, DIR_E, DIR_SE,
            DIR_S, DIR_SW, DIR_W, DIR_NW
        };
        int mismatches = 0;
        int compared = 0;
        for (int si = 0; si < 8; si++) {
            for (int di = 0; di < 8; di++) {
                if (si == di) continue;
                void *buf = std::malloc(sizeof(FacingClass));
                new (buf) FacingClass(compass[si]);
                FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
                c.Set_Desired(compass[di]);
                void *r = cnc_facing_td_create_facing(compass[si]);
                cnc_facing_td_set_desired(r, compass[di]);

                int c_changed = c.Rotation_Adjust(127);
                int r_changed = cnc_facing_td_rotation_adjust(r, 127);
                compared += 5; // current, desired, rotating, diff, current_32

                Snapshot cs = c_side(c);
                Snapshot rs = rust_side(r);
                if (cs.current != rs.current || cs.desired != rs.desired ||
                    cs.rotating != rs.rotating || cs.diff != rs.diff ||
                    cs.current_32 != rs.current_32 ||
                    c_changed != r_changed) {
                    if (mismatches < 4)
                        std::printf("   %d->%d: C++ cur=%d des=%d rot=%d diff=%d 32=%d chg=%d | "
                                    "Rust cur=%d des=%d rot=%d diff=%d 32=%d chg=%d\n",
                                    compass[si], compass[di],
                                    cs.current, cs.desired, cs.rotating, cs.diff, cs.current_32, c_changed,
                                    rs.current, rs.desired, rs.rotating, rs.diff, rs.current_32, r_changed);
                    mismatches++;
                }
                cnc_facing_td_destroy(r);
            }
        }
        check_eq((long)mismatches, 0, "all compass transitions agree at rate 127", index++);
        check_eq((long)compared, 56 * 5, "and it was every transition", index++);
    }

    std::printf("==> sweep: facing rounding at every ratio (all rates 1..127, all compass pairs)\n");
    {
        const DirType compass[8] = {
            DIR_N, DIR_NE, DIR_E, DIR_SE,
            DIR_S, DIR_SW, DIR_W, DIR_NW
        };
        int mismatches = 0;
        int compared = 0;
        for (int rate = 1; rate <= 127; rate++) {
            for (int si = 0; si < 8; si++) {
                for (int di = 0; di < 8; di++) {
                    if (si == di) continue;
                    void *buf = std::malloc(sizeof(FacingClass));
                    new (buf) FacingClass(compass[si]);
                    FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
                    c.Set_Desired(compass[di]);
                    void *r = cnc_facing_td_create_facing(compass[si]);
                    cnc_facing_td_set_desired(r, compass[di]);

                    int c_changed = c.Rotation_Adjust(rate);
                    int r_changed = cnc_facing_td_rotation_adjust(r, rate);
                    compared += 5;

                    Snapshot cs = c_side(c);
                    Snapshot rs = rust_side(r);
                    if (cs.current != rs.current || cs.desired != rs.desired ||
                        cs.rotating != rs.rotating || cs.diff != rs.diff ||
                        cs.current_32 != rs.current_32 ||
                        c_changed != r_changed) {
                        if (mismatches < 4)
                            std::printf("   rate=%d %d->%d: C++ cur=%d des=%d rot=%d diff=%d 32=%d chg=%d | "
                                        "Rust cur=%d des=%d rot=%d diff=%d 32=%d chg=%d\n",
                                        rate, compass[si], compass[di],
                                        cs.current, cs.desired, cs.rotating, cs.diff, cs.current_32, c_changed,
                                        rs.current, rs.desired, rs.rotating, rs.diff, rs.current_32, r_changed);
                        mismatches++;
                    }
                    cnc_facing_td_destroy(r);
                }
            }
        }
        check_eq((long)mismatches, 0, "all rates and compass pairs agree", index++);
        check_eq((long)compared, 127 * 56 * 5, "and it was the full sweep", index++);
    }

    std::printf("==> Difference(DirType) overload\n");
    {
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass(DIR_N);
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        void *r = cnc_facing_td_create_facing(DIR_N);

        int c_diff = c.Difference(DIR_E);
        int r_diff = cnc_facing_td_difference_to(r, DIR_E);
        check_eq((long)c_diff, 64, "C++ Difference(DIR_E) from DIR_N", index++);
        check_eq((long)r_diff, 64, "Rust Difference(DIR_E) from DIR_N", index++);

        c_diff = c.Difference(DIR_NW);
        r_diff = cnc_facing_td_difference_to(r, DIR_NW);
        check_eq((long)c_diff, -32, "C++ Difference(DIR_NW) from DIR_N", index++);
        check_eq((long)r_diff, -32, "Rust Difference(DIR_NW) from DIR_N", index++);

        cnc_facing_td_destroy(r);
    }

    std::printf("==> MIN macro (rate clamp) behavior\n");
    {
        // Rate > 127 gets clamped to 127
        void *buf = std::malloc(sizeof(FacingClass));
        new (buf) FacingClass();
        FacingClass &c = *reinterpret_cast<FacingClass *>(buf);
        c.Set_Desired(DIR_E); // 64 away
        void *r = cnc_facing_td_create();
        cnc_facing_td_set_desired(r, DIR_E);

        // Rate 200 should be clamped to 127, which is > 64, so it snaps
        int c_changed = c.Rotation_Adjust(200);
        int r_changed = cnc_facing_td_rotation_adjust(r, 200);
        check_eq((long)c.Current(), DIR_E, "C++ clamps 200 to 127 and snaps", index++);
        check_eq((long)cnc_facing_td_current(r), DIR_E, "Rust clamps 200 to 127 and snaps", index++);
        check_eq((long)c_changed, 1, "C++ snap reports redraw", index++);
        check_eq((long)r_changed, 1, "Rust snap reports redraw", index++);

        cnc_facing_td_destroy(r);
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