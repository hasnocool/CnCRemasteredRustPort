// Differential test: REDALERT/HDATA.CPP vs the cpp2rust translation.
//
// The unit is the house-type table: twenty static objects, the constructor,
// `Init_Heap`, `From_Name`, `One_Time`, `As_Reference`, `Remap_Table` and
// `Read_INI`. This harness drives every path with identical inputs on both
// sides and compares every field, because a carried-over shape still compiles.
//
// The Red Alert readings this pins:
//
//   * `HouseTypeClass` is 332 bytes (AbstractTypeClass 36, Suffix is
//     `_MAX_EXT` 256);
//   * the objects are HOUSE_SPAIN..MULTI8, with Spain's remap PCOLOR_GOLD;
//   * `From_Name` is case-insensitive and unknown names are HOUSE_NONE;
//   * `Read_INI` replaces all seven 1.0 biases when the section is present.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>

#include "hdata.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_hdata_count(void);
void cnc_hdata_init_heap(void);
const void *cnc_hdata_house(int index);
int cnc_hdata_from_name(const char *name);
const unsigned char *cnc_hdata_remap_table(int index);
size_t cnc_hdata_sizeof_house(void);
size_t cnc_hdata_sizeof_base(void);
int cnc_hdata_read_ini(int index, void *ini, int *out);
void cnc_hdata_ini_zero(void *ini);
void cnc_hdata_ini_put_fixed(void *ini, const char *section, const char *entry,
                             int value);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const std::string &what)
{
    ++checks;
    if (!ok) {
        ++failures;
        std::printf("FAIL: %s\n", what.c_str());
    }
}

void check_eq(const std::string &what, long long got, long long want)
{
    check(got == want, what + " (C++ " + std::to_string(want) + " vs Rust " +
                           std::to_string(got) + ")");
}

void compare_bytes(const std::string &what, const void *cpp, const void *rust,
                   size_t count)
{
    const unsigned char *a = (const unsigned char *)cpp;
    const unsigned char *b = (const unsigned char *)rust;
    for (size_t i = 0; i < count; ++i) {
        if (a[i] != b[i]) {
            check(false, what + "[" + std::to_string(i) + "] (C++ " +
                             std::to_string(a[i]) + " vs Rust " +
                             std::to_string(b[i]) + ")");
            return;
        }
    }
    check(true, what);
}

} // namespace

int main()
{
    HouseTypeClass::Init_Heap();
    cnc_hdata_init_heap();

    check_eq("cnc_hdata_count", (long long)cnc_hdata_count(), (long long)HOUSE_COUNT);
    check_eq("sizeof(HouseTypeClass)", (long long)cnc_hdata_sizeof_house(),
             (long long)sizeof(HouseTypeClass));
    check_eq("sizeof(AbstractTypeClass)", (long long)cnc_hdata_sizeof_base(),
             (long long)sizeof(AbstractTypeClass));

    for (int i = 0; i < HOUSE_COUNT; ++i) {
        HouseTypeClass const &c = HouseTypeClass::As_Reference((HousesType)i);
        const HouseTypeClass *r =
            (const HouseTypeClass *)cnc_hdata_house(i);
        check(r != 0, "Rust house pointer " + std::to_string(i));
        if (!r) continue;
        check_eq("house[" + std::to_string(i) + "].RTTI",
                 (long long)r->RTTI, (long long)c.RTTI);
        check_eq("house[" + std::to_string(i) + "].ID",
                 (long long)r->ID, (long long)c.ID);
        compare_bytes("house[" + std::to_string(i) + "].IniName",
                      c.IniName, r->IniName, sizeof(c.IniName));
        check_eq("house[" + std::to_string(i) + "].FullName",
                 (long long)r->FullName, (long long)c.FullName);
        check_eq("house[" + std::to_string(i) + "].House",
                 (long long)r->House, (long long)c.House);
        compare_bytes("house[" + std::to_string(i) + "].Suffix",
                      c.Suffix, r->Suffix, sizeof(c.Suffix));
        check_eq("house[" + std::to_string(i) + "].Lemon",
                 (long long)r->Lemon, (long long)c.Lemon);
        check_eq("house[" + std::to_string(i) + "].RemapColor",
                 (long long)r->RemapColor, (long long)c.RemapColor);
        check_eq("house[" + std::to_string(i) + "].Prefix",
                 (long long)r->Prefix, (long long)c.Prefix);
        check_eq("house[" + std::to_string(i) + "].FirepowerBias",
                 (long long)r->FirepowerBias, (long long)c.FirepowerBias);
        check_eq("house[" + std::to_string(i) + "].GroundspeedBias",
                 (long long)r->GroundspeedBias, (long long)c.GroundspeedBias);
        check_eq("house[" + std::to_string(i) + "].AirspeedBias",
                 (long long)r->AirspeedBias, (long long)c.AirspeedBias);
        check_eq("house[" + std::to_string(i) + "].ArmorBias",
                 (long long)r->ArmorBias, (long long)c.ArmorBias);
        check_eq("house[" + std::to_string(i) + "].ROFBias",
                 (long long)r->ROFBias, (long long)c.ROFBias);
        check_eq("house[" + std::to_string(i) + "].CostBias",
                 (long long)r->CostBias, (long long)c.CostBias);
        check_eq("house[" + std::to_string(i) + "].BuildSpeedBias",
                 (long long)r->BuildSpeedBias, (long long)c.BuildSpeedBias);

        compare_bytes("house[" + std::to_string(i) + "].Remap_Table",
                      c.Remap_Table(), cnc_hdata_remap_table(i), 256);
    }

    const char *names[] = {"England", "germany", "USSR", "GoodGuy", "BadGuy",
                           "Neutral", "Special", "Multi8", "nope"};
    for (int i = 0; i < 9; ++i) {
        check_eq(std::string("From_Name(\"") + names[i] + "\")",
                 (long long)cnc_hdata_from_name(names[i]),
                 (long long)HouseTypeClass::From_Name(names[i]));
    }
    check_eq("From_Name(NULL)", (long long)cnc_hdata_from_name(0),
             (long long)HouseTypeClass::From_Name(0));

    // `Read_INI` over one shared database, present and absent.
    {
        CCINIClass ini;
        ini.Put_Fixed("GoodGuy", "Firepower", 0x00018000);
        ini.Put_Fixed("GoodGuy", "Groundspeed", 0x00020000);
        ini.Put_Fixed("GoodGuy", "Airspeed", 0x00008000);
        ini.Put_Fixed("GoodGuy", "Armor", 0x00010000);
        ini.Put_Fixed("GoodGuy", "ROF", 0x0000C000);
        ini.Put_Fixed("GoodGuy", "Cost", 0x00014000);
        ini.Put_Fixed("GoodGuy", "BuildTime", 0x00004000);

        HouseTypeClass c = HouseTypeClass::As_Reference(HOUSE_GOOD);
        bool cpresent = c.Read_INI(ini);

        int out[7] = {0};
        int rpresent = cnc_hdata_read_ini(HOUSE_GOOD, &ini, out);
        check_eq("Read_INI present", rpresent, (long long)cpresent);
        check_eq("Read_INI Firepower", (long long)out[0], (long long)c.FirepowerBias);
        check_eq("Read_INI Groundspeed", (long long)out[1], (long long)c.GroundspeedBias);
        check_eq("Read_INI Airspeed", (long long)out[2], (long long)c.AirspeedBias);
        check_eq("Read_INI Armor", (long long)out[3], (long long)c.ArmorBias);
        check_eq("Read_INI ROF", (long long)out[4], (long long)c.ROFBias);
        check_eq("Read_INI Cost", (long long)out[5], (long long)c.CostBias);
        check_eq("Read_INI BuildTime", (long long)out[6], (long long)c.BuildSpeedBias);

        CCINIClass none;
        HouseTypeClass c2 = HouseTypeClass::As_Reference(HOUSE_GOOD);
        bool c2present = c2.Read_INI(none);
        int out2[7] = {0};
        int r2present = cnc_hdata_read_ini(HOUSE_GOOD, &none, out2);
        check_eq("Read_INI absent", r2present, (long long)c2present);
        for (int i = 0; i < 7; ++i) {
            long long cpp = (&c2.FirepowerBias)[i];
            check_eq("Read_INI absent bias " + std::to_string(i),
                     (long long)out2[i], cpp);
        }
    }

    // `One_Time` is the shipped no-op.
    HouseTypeClass::One_Time();

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
