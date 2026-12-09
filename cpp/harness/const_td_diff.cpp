// Differential test: the game constant tables from TIBERIANDAWN/CONST.CPP vs
// the cpp2rust translation.
//
// `CONST.CPP` is data only -- 248 own live lines, 18 initialised globals and no
// functions -- so the data *is* the unit. This harness compares every table
// against the C++ side, entry for entry, including the two type-class tables
// and the four theater rows, because a shifted index silently changes a weapon
// or a land cost the game reads through an index.
//
// The Tiberian Dawn readings this pins (they differ from the Red Alert twin):
//
//   * `MAP_CELL_W` is 64, so `AdjacentCell[0]` is -64.
//   * `THEATER_COUNT` is 4 (`DESERT`, `JUNGLE`, `TEMPERATE`, `WINTER`).
//   * `LAND_COUNT` is 7, with `LAND_TIBERIUM`'s radar colour 143.
//   * `BULLET_SNIPER` is the first bullet and `ANIM_GUN_N` is 50.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>

#include "const.h"

// C ABI of the Rust translation.
extern "C" {
struct ConstTDTableView {
    const unsigned char *ptr;
    size_t len;
    size_t elem;
};
ConstTDTableView cnc_const_td_table(uint32_t id);
size_t cnc_const_td_land_count(void);
size_t cnc_const_td_theater_count(void);
}

namespace {

int checks = 0;
int failures = 0;
int index = 0;

void check(bool ok, const std::string &what, const std::string &detail)
{
    ++checks;
    ++index;
    if (!ok) {
        ++failures;
        std::printf("FAIL %s (case %d): %s\n", what.c_str(), index, detail.c_str());
    }
}

template <typename T>
void check_eq(const std::string &what, T got, T want)
{
    check(got == want, what, "C++ " + std::to_string((long long)got) +
                             " vs Rust " + std::to_string((long long)want));
}

template <typename T>
void compare_numeric(uint32_t id, const char *name, const T *cpp, size_t count)
{
    ConstTDTableView view = cnc_const_td_table(id);
    check_eq(std::string(name) + " length", (long long)view.len, (long long)count);
    check_eq(std::string(name) + " element width", (long long)view.elem,
             (long long)sizeof(T));
    if (view.len != count || view.elem != sizeof(T)) {
        return;
    }
    const T *rust = reinterpret_cast<const T *>(view.ptr);
    for (size_t i = 0; i < count; ++i) {
        check_eq(std::string(name) + "[" + std::to_string(i) + "]",
                 (long long)rust[i], (long long)cpp[i]);
    }
}

void compare_cstrings(uint32_t id, const char *name, const char *const *cpp,
                      size_t count)
{
    ConstTDTableView view = cnc_const_td_table(id);
    check_eq(std::string(name) + " length", (long long)view.len, (long long)count);
    check_eq(std::string(name) + " element width", (long long)view.elem,
             (long long)sizeof(const char *));
    if (view.len != count || view.elem != sizeof(const char *)) {
        return;
    }
    const char *const *rust = reinterpret_cast<const char *const *>(view.ptr);
    for (size_t i = 0; i < count; ++i) {
        bool same = std::strcmp(cpp[i], rust[i]) == 0;
        check(same, std::string(name) + "[" + std::to_string(i) + "]",
              std::string("C++ \"") + cpp[i] + "\" vs Rust \"" + rust[i] + "\"");
    }
}

} // namespace

int main()
{
    compare_cstrings(0, "SourceName", SourceName,
                     sizeof(SourceName) / sizeof(SourceName[0]));
    compare_numeric(1, "StoppingCoordAbs", StoppingCoordAbs,
                    sizeof(StoppingCoordAbs) / sizeof(StoppingCoordAbs[0]));

    // The weapon table, every field of every row.
    {
        ConstTDTableView view = cnc_const_td_table(2);
        check_eq("Weapons length", (long long)view.len, (long long)WEAPON_COUNT);
        check_eq("Weapons element width", (long long)view.elem,
                 (long long)sizeof(WeaponTypeClass));
        if (view.len == (size_t)WEAPON_COUNT &&
            view.elem == sizeof(WeaponTypeClass)) {
            const WeaponTypeClass *rust =
                reinterpret_cast<const WeaponTypeClass *>(view.ptr);
            for (size_t i = 0; i < (size_t)WEAPON_COUNT; ++i) {
                check_eq("Weapons[" + std::to_string(i) + "].Fires",
                         (long long)rust[i].Fires, (long long)Weapons[i].Fires);
                check_eq("Weapons[" + std::to_string(i) + "].Attack",
                         (long long)rust[i].Attack, (long long)Weapons[i].Attack);
                check_eq("Weapons[" + std::to_string(i) + "].ROF",
                         (long long)rust[i].ROF, (long long)Weapons[i].ROF);
                check_eq("Weapons[" + std::to_string(i) + "].Range",
                         (long long)rust[i].Range, (long long)Weapons[i].Range);
                check_eq("Weapons[" + std::to_string(i) + "].Sound",
                         (long long)rust[i].Sound, (long long)Weapons[i].Sound);
                check_eq("Weapons[" + std::to_string(i) + "].Anim",
                         (long long)rust[i].Anim, (long long)Weapons[i].Anim);
            }
        }
    }

    // The warhead table, every field of every row.
    {
        ConstTDTableView view = cnc_const_td_table(3);
        check_eq("Warheads length", (long long)view.len, (long long)WARHEAD_COUNT);
        check_eq("Warheads element width", (long long)view.elem,
                 (long long)sizeof(WarheadTypeClass));
        if (view.len == (size_t)WARHEAD_COUNT &&
            view.elem == sizeof(WarheadTypeClass)) {
            const WarheadTypeClass *rust =
                reinterpret_cast<const WarheadTypeClass *>(view.ptr);
            for (size_t i = 0; i < (size_t)WARHEAD_COUNT; ++i) {
                check_eq("Warheads[" + std::to_string(i) + "].SpreadFactor",
                         (long long)rust[i].SpreadFactor,
                         (long long)Warheads[i].SpreadFactor);
                check(rust[i].IsWallDestroyer == Warheads[i].IsWallDestroyer,
                      "Warheads[" + std::to_string(i) + "].IsWallDestroyer", "");
                check(rust[i].IsWoodDestroyer == Warheads[i].IsWoodDestroyer,
                      "Warheads[" + std::to_string(i) + "].IsWoodDestroyer", "");
                check(rust[i].IsTiberiumDestroyer == Warheads[i].IsTiberiumDestroyer,
                      "Warheads[" + std::to_string(i) + "].IsTiberiumDestroyer", "");
                for (int a = 0; a < ARMOR_COUNT; ++a) {
                    check_eq("Warheads[" + std::to_string(i) + "].Modifier[" +
                                 std::to_string(a) + "]",
                             (long long)rust[i].Modifier[a],
                             (long long)Warheads[i].Modifier[a]);
                }
            }
        }
    }

    compare_numeric(4, "Pixel2Lepton", Pixel2Lepton,
                    sizeof(Pixel2Lepton) / sizeof(Pixel2Lepton[0]));
    compare_numeric(5, "AdjacentCell", AdjacentCell,
                    sizeof(AdjacentCell) / sizeof(AdjacentCell[0]));
    compare_numeric(6, "AdjacentCoord", AdjacentCoord,
                    sizeof(AdjacentCoord) / sizeof(AdjacentCoord[0]));
    compare_numeric(7, "Facing8", Facing8, sizeof(Facing8) / sizeof(Facing8[0]));
    compare_numeric(8, "Facing32", Facing32, sizeof(Facing32) / sizeof(Facing32[0]));

    // Ground: every colour, seven costs and the build flag.
    {
        ConstTDTableView view = cnc_const_td_table(9);
        check_eq("Ground length", (long long)view.len, (long long)LAND_COUNT);
        check_eq("Ground element width", (long long)view.elem,
                 (long long)sizeof(GroundType));
        if (view.len == (size_t)LAND_COUNT && view.elem == sizeof(GroundType)) {
            const GroundType *rust = reinterpret_cast<const GroundType *>(view.ptr);
            for (size_t i = 0; i < (size_t)LAND_COUNT; ++i) {
                check_eq("Ground[" + std::to_string(i) + "].Color",
                         (long long)rust[i].Color, (long long)Ground[i].Color);
                for (int c = 0; c < SPEED_COUNT; ++c) {
                    check_eq("Ground[" + std::to_string(i) + "].Cost[" +
                                 std::to_string(c) + "]",
                             (long long)rust[i].Cost[c],
                             (long long)Ground[i].Cost[c]);
                }
                check(rust[i].Build == Ground[i].Build,
                      "Ground[" + std::to_string(i) + "].Build",
                      std::string("C++ ") + (Ground[i].Build ? "true" : "false"));
            }
        }
    }

    // Theaters: four fixed char arrays, every byte.
    {
        ConstTDTableView view = cnc_const_td_table(10);
        check_eq("Theaters length", (long long)view.len, (long long)THEATER_COUNT);
        check_eq("Theaters element width", (long long)view.elem,
                 (long long)sizeof(TheaterDataType));
        if (view.len == (size_t)THEATER_COUNT &&
            view.elem == sizeof(TheaterDataType)) {
            const TheaterDataType *rust =
                reinterpret_cast<const TheaterDataType *>(view.ptr);
            for (size_t i = 0; i < (size_t)THEATER_COUNT; ++i) {
                for (size_t j = 0; j < sizeof(Theaters[i].Name); ++j) {
                    check_eq("Theaters[" + std::to_string(i) + "].Name[" +
                                 std::to_string(j) + "]",
                             (long long)(unsigned char)rust[i].Name[j],
                             (long long)(unsigned char)Theaters[i].Name[j]);
                }
                for (size_t j = 0; j < sizeof(Theaters[i].Root); ++j) {
                    check_eq("Theaters[" + std::to_string(i) + "].Root[" +
                                 std::to_string(j) + "]",
                             (long long)(unsigned char)rust[i].Root[j],
                             (long long)(unsigned char)Theaters[i].Root[j]);
                }
                for (size_t j = 0; j < sizeof(Theaters[i].Suffix); ++j) {
                    check_eq("Theaters[" + std::to_string(i) + "].Suffix[" +
                                 std::to_string(j) + "]",
                             (long long)(unsigned char)rust[i].Suffix[j],
                             (long long)(unsigned char)Theaters[i].Suffix[j]);
                }
            }
        }
    }

    compare_numeric(11, "RemapGold", RemapGold,
                    sizeof(RemapGold) / sizeof(RemapGold[0]));
    compare_numeric(12, "RemapRed", RemapRed,
                    sizeof(RemapRed) / sizeof(RemapRed[0]));
    compare_numeric(13, "RemapBlue", RemapBlue,
                    sizeof(RemapBlue) / sizeof(RemapBlue[0]));
    compare_numeric(14, "RemapOrange", RemapOrange,
                    sizeof(RemapOrange) / sizeof(RemapOrange[0]));
    compare_numeric(15, "RemapGreen", RemapGreen,
                    sizeof(RemapGreen) / sizeof(RemapGreen[0]));
    compare_numeric(16, "RemapLtBlue", RemapLtBlue,
                    sizeof(RemapLtBlue) / sizeof(RemapLtBlue[0]));
    compare_numeric(17, "RemapNone", RemapNone,
                    sizeof(RemapNone) / sizeof(RemapNone[0]));

    check_eq("LAND_COUNT", (long long)cnc_const_td_land_count(),
             (long long)LAND_COUNT);
    check_eq("THEATER_COUNT", (long long)cnc_const_td_theater_count(),
             (long long)THEATER_COUNT);

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
