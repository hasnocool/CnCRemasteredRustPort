// Differential test: the game constant tables from REDALERT/CONST.CPP vs the
// cpp2rust translation.
//
// `CONST.CPP` was one of the unclaimed "no-class" units, and it is: 586 own live
// lines, class set empty, 38 initialised globals and no functions. So there is
// no arithmetic to sweep here -- the data *is* the unit. This harness compares
// every table against the C++ side, entry for entry, and every name table as a
// C string, because a shifted index is the failure mode: the game reads a table
// through an index, and a wrong row silently changes a mission name, a crate
// weight or a facing.
//
// The three readings this harness pins as measured, not guessed:
//
//   * `VQ_COUNT` is **124** -- the Retaliation block is part of the shipped
//     table, and the pre-Retaliation count (119) is wrong today.
//   * `AdjacentCell[0]` is **-128**, not +128: the expression is `-(MAP_CELL_W)`.
//   * `RemapEmber[12]` is **12** (`BLACK`) and every other entry is **103**
//     (`CC_EMBER_COLOR = CYCLE_COLOR_START + CYCLE_COLOR_COUNT`).
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>

#include "const.h"

// C ABI of the Rust translation.
extern "C" {
struct ConstTableView {
    const unsigned char *ptr;
    size_t len;
    size_t elem;
};
ConstTableView cnc_const_table(uint32_t id);
size_t cnc_const_vq_count(void);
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
    ConstTableView view = cnc_const_table(id);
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
    ConstTableView view = cnc_const_table(id);
    check_eq(std::string(name) + " length", (long long)view.len, (long long)count);
    check_eq(std::string(name) + " element width", (long long)view.elem,
             (long long)sizeof(const char *));
    if (view.len != count || view.elem != sizeof(const char *)) {
        return;
    }
    const char *const *rust =
        reinterpret_cast<const char *const *>(view.ptr);
    for (size_t i = 0; i < count; ++i) {
        bool same = std::strcmp(cpp[i], rust[i]) == 0;
        check(same, std::string(name) + "[" + std::to_string(i) + "]",
              std::string("C++ \"") + cpp[i] + "\" vs Rust \"" + rust[i] + "\"");
    }
}

void compare_bytes(uint32_t id, const char *name, const unsigned char *cpp,
                   size_t count)
{
    ConstTableView view = cnc_const_table(id);
    check_eq(std::string(name) + " length", (long long)view.len, (long long)count);
    check_eq(std::string(name) + " element width", (long long)view.elem, 1LL);
    if (view.len != count || view.elem != 1) {
        return;
    }
    const unsigned char *rust = view.ptr;
    for (size_t i = 0; i < count; ++i) {
        check_eq(std::string(name) + "[" + std::to_string(i) + "]",
                 (long long)rust[i], (long long)cpp[i]);
    }
}

} // namespace

int main()
{
    // Access codes: the shipped Win32 width is 32 bits, not the host's long.
    compare_numeric(0, "PlayCodes", PlayCodes,
                    sizeof(PlayCodes) / sizeof(PlayCodes[0]));
    compare_numeric(1, "CheatCodes", CheatCodes,
                    sizeof(CheatCodes) / sizeof(CheatCodes[0]));
    compare_numeric(2, "EditorCodes", EditorCodes,
                    sizeof(EditorCodes) / sizeof(EditorCodes[0]));

    // Name tables.
    compare_cstrings(3, "Missions", Missions,
                     sizeof(Missions) / sizeof(Missions[0]));
    compare_numeric(4, "SpecialWeaponHelp", SpecialWeaponHelp,
                    sizeof(SpecialWeaponHelp) / sizeof(SpecialWeaponHelp[0]));
    compare_cstrings(5, "SpecialWeaponFile", SpecialWeaponFile,
                     sizeof(SpecialWeaponFile) / sizeof(SpecialWeaponFile[0]));
    compare_cstrings(6, "QuarryName", QuarryName,
                     sizeof(QuarryName) / sizeof(QuarryName[0]));
    compare_cstrings(7, "FormationName", FormationName,
                     sizeof(FormationName) / sizeof(FormationName[0]));
    compare_cstrings(8, "SourceName", SourceName,
                     sizeof(SourceName) / sizeof(SourceName[0]));
    compare_cstrings(9, "ArmorName", ArmorName,
                     sizeof(ArmorName) / sizeof(ArmorName[0]));

    // `__test__` is a char pointer, not an array; its 78 bytes are compared.
    {
        ConstTableView view = cnc_const_table(10);
        check_eq("__test__ length", (long long)view.len, 78LL);
        const unsigned char *rust = view.ptr;
        for (size_t i = 0; i < 78; ++i) {
            check_eq("__test__[" + std::to_string(i) + "]",
                     (long long)rust[i], (long long)(unsigned char)__test__[i]);
        }
    }

    compare_cstrings(11, "VQName", VQName,
                     sizeof(VQName) / sizeof(VQName[0]));
    check_eq("VQ_COUNT", (long long)VQ_COUNT, (long long)(sizeof(VQName) / sizeof(VQName[0])));
    check_eq("cnc_const_vq_count", (long long)cnc_const_vq_count(), (long long)VQ_COUNT);

    compare_numeric(12, "StoppingCoordAbs", StoppingCoordAbs,
                    sizeof(StoppingCoordAbs) / sizeof(StoppingCoordAbs[0]));
    compare_numeric(13, "Pixel2Lepton", Pixel2Lepton,
                    sizeof(Pixel2Lepton) / sizeof(Pixel2Lepton[0]));
    compare_numeric(14, "AdjacentCell", AdjacentCell,
                    sizeof(AdjacentCell) / sizeof(AdjacentCell[0]));
    compare_numeric(15, "AdjacentCoord", AdjacentCoord,
                    sizeof(AdjacentCoord) / sizeof(AdjacentCoord[0]));

    compare_numeric(16, "CrateShares", CrateShares,
                    sizeof(CrateShares) / sizeof(CrateShares[0]));
    compare_numeric(17, "CrateAnims", CrateAnims,
                    sizeof(CrateAnims) / sizeof(CrateAnims[0]));
    compare_numeric(18, "CrateData", CrateData,
                    sizeof(CrateData) / sizeof(CrateData[0]));
    compare_cstrings(19, "CrateNames", CrateNames,
                     sizeof(CrateNames) / sizeof(CrateNames[0]));

    compare_numeric(20, "Facing8", Facing8,
                    sizeof(Facing8) / sizeof(Facing8[0]));
    compare_numeric(21, "Facing16", Facing16,
                    sizeof(Facing16) / sizeof(Facing16[0]));
    compare_numeric(22, "Rotation16", Rotation16,
                    sizeof(Rotation16) / sizeof(Rotation16[0]));
    compare_numeric(23, "Facing32", Facing32,
                    sizeof(Facing32) / sizeof(Facing32[0]));

    compare_numeric(24, "GroundColor", GroundColor,
                    sizeof(GroundColor) / sizeof(GroundColor[0]));
    compare_numeric(25, "SnowColor", SnowColor,
                    sizeof(SnowColor) / sizeof(SnowColor[0]));

    // Ground is all zero, but the struct's field layout is the thing to check.
    {
        ConstTableView view = cnc_const_table(26);
        check_eq("Ground length", (long long)view.len, (long long)LAND_COUNT);
        check_eq("Ground element width", (long long)view.elem,
                 (long long)sizeof(GroundType));
        if (view.len == (size_t)LAND_COUNT && view.elem == sizeof(GroundType)) {
            const GroundType *rust = reinterpret_cast<const GroundType *>(view.ptr);
            for (size_t i = 0; i < (size_t)LAND_COUNT; ++i) {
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

    // Theaters: the three fixed char arrays, every byte.
    {
        ConstTableView view = cnc_const_table(27);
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

    compare_numeric(28, "RemapCiv2", RemapCiv2,
                    sizeof(RemapCiv2) / sizeof(RemapCiv2[0]));
    compare_numeric(29, "RemapCiv4", RemapCiv4,
                    sizeof(RemapCiv4) / sizeof(RemapCiv4[0]));
    compare_numeric(30, "RemapCiv5", RemapCiv5,
                    sizeof(RemapCiv5) / sizeof(RemapCiv5[0]));
    compare_numeric(31, "RemapCiv6", RemapCiv6,
                    sizeof(RemapCiv6) / sizeof(RemapCiv6[0]));
    compare_numeric(32, "RemapCiv7", RemapCiv7,
                    sizeof(RemapCiv7) / sizeof(RemapCiv7[0]));
    compare_numeric(33, "RemapCiv8", RemapCiv8,
                    sizeof(RemapCiv8) / sizeof(RemapCiv8[0]));
    compare_numeric(34, "RemapCiv9", RemapCiv9,
                    sizeof(RemapCiv9) / sizeof(RemapCiv9[0]));
    compare_numeric(35, "RemapCiv10", RemapCiv10,
                    sizeof(RemapCiv10) / sizeof(RemapCiv10[0]));
    compare_numeric(36, "RemapEmber", RemapEmber,
                    sizeof(RemapEmber) / sizeof(RemapEmber[0]));

    compare_bytes(37, "Keys", reinterpret_cast<const unsigned char *>(Keys),
                  sizeof(Keys));

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
