// Differential test: AircraftTypeClass from REDALERT/AADATA.CPP vs Rust.
// Adapted from aadata_td_diff.cpp (Tiberian Dawn) to the Red Alert unit:
// 7 records, no Who_Can_Build_Me/Repair_*, empty Init, 71-field snapshot.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/aadata -isystem cpp/win32shim \
//   cpp/harness/aadata_diff.cpp cpp/extracted/aadata/aadata.cpp \
//   cpp/extracted/aadata/aadatasub.cpp \
//   rust/target/release/libcnc_aadata.a -lpthread -ldl -lm -o /tmp/cnc_aadata_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "aadata.h"
extern "C" {
void cnc_aadata_init(void);
void *cnc_adata_as_reference(signed char type);
unsigned long cnc_adata_snapshot(const void *, int64_t *, unsigned long);
void cnc_adata_init_heap(void);
int cnc_adata_heap_count(void);
void cnc_adata_one_time(void);
void cnc_adata_init_theater(signed char theater);
const char *cnc_adata_anim_name(signed char anim);
const char *cnc_aadata_ini_name(const void *);
unsigned long cnc_aadata_image_data(const void *);
unsigned long cnc_aadata_cameo_data(const void *);
int cnc_aadata_from_name(const char *);
unsigned long cnc_aadata_lrotor(void);
unsigned long cnc_aadata_rrotor(void);
void cnc_aadata_create_one_of(int type, int house);
int cnc_aadata_rec_type(void);
int cnc_aadata_rec_house(void);
void cnc_aadata_rec_reset(void);
int CNC_Aircraft_Type_Get(void);
int CNC_Aircraft_House_Get(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
// Field order mirrors rust/cnc_aadata/src/lib.rs snapshot() exactly (71 fields).
static void snap_cpp(AircraftTypeClass const &a, int64_t *o) {
    int i = 0;
    o[i++] = a.RTTI;
    o[i++] = a.ID;
    o[i++] = a.FullName;
    o[i++] = a.IsCrushable; o[i++] = a.IsStealthy; o[i++] = a.IsSelectable;
    o[i++] = a.IsLegalTarget; o[i++] = a.IsInsignificant; o[i++] = a.IsImmune;
    o[i++] = a.IsSentient; o[i++] = a.IsFootprint;
    o[i++] = a.Armor; o[i++] = a.MaxStrength;
    o[i++] = a.ImageData != 0; o[i++] = a.DimensionData != 0; o[i++] = a.RadarIcon != 0;
    o[i++] = a.Remap;
    o[i++] = a.IsDoubleOwned; o[i++] = a.IsInvisible; o[i++] = a.IsLeader;
    o[i++] = a.IsScanner; o[i++] = a.IsNominal; o[i++] = a.IsTheater;
    o[i++] = a.IsTurretEquipped; o[i++] = a.IsRepairable; o[i++] = a.IsCrew;
    o[i++] = a.IsRemappable; o[i++] = a.IsCloakable; o[i++] = a.IsSelfHealing;
    o[i++] = a.IsExploding;
    o[i++] = a.MZone; o[i++] = a.ThreatRange; o[i++] = a.MaxPassengers;
    o[i++] = a.SightRange; o[i++] = a.Cost; o[i++] = a.Level;
    o[i++] = (int64_t)a.Prerequisite; o[i++] = a.Risk; o[i++] = a.Reward;
    o[i++] = a.MaxSpeed; o[i++] = a.Speed; o[i++] = a.MaxAmmo;
    o[i++] = (int64_t)a.Ownable;
    o[i++] = a.CameoData != 0;
    o[i++] = a.Rotation; o[i++] = a.ROT;
    o[i++] = a.PrimaryWeapon != 0; o[i++] = a.SecondaryWeapon != 0;
    o[i++] = a.HorizontalOffset; o[i++] = a.VerticalOffset;
    o[i++] = a.PrimaryOffset; o[i++] = a.PrimaryLateral;
    o[i++] = a.SecondaryOffset; o[i++] = a.SecondaryLateral;
    o[i++] = a.Points;
    o[i++] = a.IsFixedWing; o[i++] = a.IsLandable;
    o[i++] = a.IsRotorEquipped; o[i++] = a.IsRotorCustom;
    o[i++] = a.Type; o[i++] = a.Mission; o[i++] = a.Building; o[i++] = a.LandingSpeed;
    int w = 0, h = 0; a.Dimensions(w, h);
    o[i++] = w; o[i++] = h;
    short const *occ = a.Occupy_List(false);
    o[i++] = occ[0]; o[i++] = occ[1];
    short const *ovl = a.Overlap_List();
    o[i++] = ovl[0]; o[i++] = ovl[8];
    o[i++] = a.Max_Pips();
    o[i++] = a.Create_And_Place(0, HOUSE_NONE) ? 1 : 0;
}
static void compare_all(char const *phase) {
    char msg[160];
    for (int t = 0; t < AIRCRAFT_COUNT; t++) {
        AircraftTypeClass const &a = AircraftTypeClass::As_Reference((AircraftType)t);
        const void *r = cnc_adata_as_reference((signed char)t);
        int64_t sc[71], sr[71];
        snap_cpp(a, sc);
        unsigned long n = cnc_adata_snapshot(r, sr, 71);
        std::snprintf(msg, sizeof msg, "%s snapshot len type=%d", phase, t);
        CHECK(n == 71, msg);
        for (int i = 0; i < 71; i++) {
            std::snprintf(msg, sizeof msg, "%s snapshot type=%d field=%d cpp=%lld rs=%lld", phase, t, i, (long long)sc[i], (long long)sr[i]);
            CHECK(sc[i] == sr[i], msg);
        }
        std::snprintf(msg, sizeof msg, "%s ini type=%d", phase, t);
        CHECK(std::strcmp(a.IniName, cnc_adata_anim_name((signed char)t)) == 0, msg);
        CHECK(std::strcmp(a.IniName, cnc_aadata_ini_name(r)) == 0, msg);
        // Pinned literals from REDALERT/AADATA.CPP static records.
        CHECK(sc[1] == t && sc[59] == t, "pinned ID/Type == enum");
        CHECK(sc[0] == RTTI_AIRCRAFTTYPE, "pinned RTTI");
        CHECK(sc[60] == MISSION_HUNT, "pinned Mission");
        if (t == AIRCRAFT_BADGER) CHECK(sc[63] == 56 && sc[64] == 56, "pinned Badger dimensions");
        else CHECK(sc[63] == 21 && sc[64] == 20, "pinned dimensions");
        CHECK(sc[65] == 0 && sc[66] == REFRESH_EOL, "pinned occupy list");
        CHECK(sc[67] == -(MAP_CELL_W - 1) && sc[68] == REFRESH_EOL, "pinned overlap list");
        CHECK(sc[69] == 0, "pinned Max_Pips (no weapon, 0 passengers)");
        CHECK(sc[70] == 0, "pinned Create_And_Place false");
        CHECK(a.Create_And_Place(0, HOUSE_GOOD) == false, "create_and_place cpp");
        int w1 = 0, h1 = 0; a.Dimensions(w1, h1);
        CHECK(w1 == sc[63] && h1 == sc[64], "dimensions cpp");
    }
}
int main(void) {
    cnc_aadata_init();
    AircraftTypeClass::Init_Heap();
    cnc_adata_init_heap();
    CHECK(AircraftTypes.Count() == 7, "cpp heap count 7");
    CHECK(cnc_adata_heap_count() == 7, "rs heap count 7");
    CHECK(AircraftTypes.Count() == cnc_adata_heap_count(), "heap count parity");
    // Snapshot length guard: short buffer rejected by Rust side.
    {
        int64_t tiny[70];
        const void *r = cnc_adata_as_reference(0);
        CHECK(cnc_adata_snapshot(r, tiny, 70) == 0, "snapshot short-buffer guard");
        CHECK(cnc_adata_snapshot(r, 0, 71) == 0, "snapshot null-buffer guard");
    }
    compare_all("pre-one-time");
    // From_Name: exact, case-insensitive, unknown, empty, prefix, null.
    {
        struct Case { const char *name; int want; };
        static const Case cases[] = {
            {"TRAN", AIRCRAFT_TRANSPORT}, {"BADR", AIRCRAFT_BADGER},
            {"U2", AIRCRAFT_U2}, {"MIG", AIRCRAFT_MIG}, {"YAK", AIRCRAFT_YAK},
            {"HELI", AIRCRAFT_LONGBOW}, {"HIND", AIRCRAFT_HIND},
            {"tran", AIRCRAFT_TRANSPORT}, {"badr", AIRCRAFT_BADGER},
            {"u2", AIRCRAFT_U2}, {"XXXX", AIRCRAFT_NONE}, {"", AIRCRAFT_NONE},
            {"TRANX", AIRCRAFT_NONE}, {"TRA", AIRCRAFT_NONE},
        };
        for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
            int c = AircraftTypeClass::From_Name(cases[i].name);
            int r = cnc_aadata_from_name(cases[i].name);
            CHECK(c == r, "from_name parity");
            CHECK(c == cases[i].want, "from_name pinned");
        }
        CHECK(AircraftTypeClass::From_Name(0) == cnc_aadata_from_name(0), "from_name null parity");
        CHECK(cnc_aadata_from_name(0) == AIRCRAFT_NONE, "from_name null pinned");
    }
    // Create_One_Of recorder: cpp AircraftClass ctor vs Rust generated ctor.
    {
        struct Case { int type; int house; };
        static const Case cases[] = {
            {AIRCRAFT_HIND, HOUSE_BAD}, {AIRCRAFT_TRANSPORT, HOUSE_GOOD},
            {AIRCRAFT_BADGER, HOUSE_SPAIN}, {AIRCRAFT_MIG, HOUSE_USSR},
            {AIRCRAFT_LONGBOW, HOUSE_ENGLAND},
        };
        for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
            AircraftTypeClass const &a = AircraftTypeClass::As_Reference((AircraftType)cases[i].type);
            HouseTypeClass ht; ht.House = (HousesType)cases[i].house;
            HouseClass hc; hc.Class = &ht;
            a.Create_One_Of(&hc);
            int ct = CNC_Aircraft_Type_Get(), ch = CNC_Aircraft_House_Get();
            cnc_aadata_rec_reset();
            cnc_aadata_create_one_of(cases[i].type, cases[i].house);
            CHECK(ct == cnc_aadata_rec_type() && ch == cnc_aadata_rec_house(), "create_one_of parity");
            CHECK(ct == cases[i].type && ch == cases[i].house, "create_one_of pinned");
        }
    }
    // One_Time: MFCD FNV tokens must match exactly on both sides.
    AircraftTypeClass::One_Time();
    cnc_adata_one_time();
    for (int t = 0; t < AIRCRAFT_COUNT; t++) {
        AircraftTypeClass const &a = AircraftTypeClass::As_Reference((AircraftType)t);
        const void *r = cnc_adata_as_reference((signed char)t);
        CHECK(a.CameoData != 0 && a.ImageData != 0, "one_time cpp tokens nonzero");
        CHECK(cnc_aadata_cameo_data(r) == (unsigned long)a.CameoData, "one_time cameo token");
        CHECK(cnc_aadata_image_data(r) == (unsigned long)a.ImageData, "one_time image token");
    }
    CHECK((unsigned long)AircraftTypeClass::LRotorData == cnc_aadata_lrotor(), "lrotor token");
    CHECK((unsigned long)AircraftTypeClass::RRotorData == cnc_aadata_rrotor(), "rrotor token");
    CHECK(cnc_aadata_lrotor() != 0 && cnc_aadata_rrotor() != 0, "rotor tokens nonzero");
    compare_all("post-one-time");
    // Init(TheaterType) is empty in RA on both sides: tokens must not change.
    for (int th = -1; th < THEATER_COUNT; th++) {
        AircraftTypeClass::Init((TheaterType)th);
        cnc_adata_init_theater((signed char)th);
        const void *r = cnc_adata_as_reference(AIRCRAFT_HIND);
        AircraftTypeClass const &a = AircraftTypeClass::As_Reference(AIRCRAFT_HIND);
        CHECK(cnc_aadata_cameo_data(r) == (unsigned long)a.CameoData, "init cameo unchanged");
        CHECK(cnc_aadata_image_data(r) == (unsigned long)a.ImageData, "init image unchanged");
    }
    std::printf("aadata_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
