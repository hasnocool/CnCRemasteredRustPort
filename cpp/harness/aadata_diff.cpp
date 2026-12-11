// Differential test: AircraftTypeClass from REDALERT/AADATA.CPP vs the
// cpp2rust translation (rust/cnc_aadata).
//
// The C++ side is cpp/extracted/aadata (aadata.cpp over aadatasub.cpp);
// the Rust side is driven through the cnc_adata_* C ABI. Both sides run
// the same phase sequence -- Init_Heap, One_Time, Init(theater) -- and
// after each phase every one of the 7 shipped records is snapshotted
// field by field (the Rust snapshot's 71 slots, in shipped declaration
// order) and compared, plus the heap active count and each record's
// IniName. No reset API exists for the fixed heap, so the phases run
// sequentially on both sides in the same order (the SERIAL-equivalent
// isolation for this crate: identical call history, identical state).
//
// KNOWN DIVERGENCE (not wired into run.sh): snapshot slot 10 (IsFootprint)
// is 1 on the C++ side and 0 on the Rust side for all 7 records in every
// phase (28 failures, everything else agrees). The shipped
// AircraftTypeClass ctor passes is_footprint=true to TechnoTypeClass
// (cpp/extracted/aadata/aadata.cpp ctor init list); the Rust translation
// hardcodes IsFootprint=false (rust/cnc_aadata/src/generated.rs:859).
// Fix belongs to the Rust lane; wire this harness once it lands.
//
// Build/run (mirrors cpp/harness/run.sh):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/aadata -isystem cpp/win32shim \
//     cpp/harness/aadata_diff.cpp cpp/extracted/aadata/aadata.cpp \
//     cpp/extracted/aadata/aadatasub.cpp \
//     rust/target/release/libcnc_aadata.a -lpthread -ldl -lm \
//     -o /tmp/cnc_aadata_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "aadata.h"

extern "C" {
void *cnc_adata_as_reference(int type_);
size_t cnc_adata_snapshot(void const *anim, int64_t *out, size_t length);
void cnc_adata_init_heap(void);
void cnc_adata_one_time(void);
void cnc_adata_init_theater(int theater);
int cnc_adata_heap_count(void);
char const *cnc_adata_anim_name(int anim);
}

static int checks = 0;
static int failures = 0;

static void check_eq(long long cpp_value, long long rust_value, char const *what, int index)
{
	checks++;
	if (cpp_value != rust_value) {
		failures++;
		std::printf("FAIL %s[%d]: cpp=%lld rust=%lld\n", what, index, cpp_value, rust_value);
	}
}

static void snap_cpp(AircraftTypeClass const &a, int64_t *o)
{
	int i = 0;
	int w = 0, h = 0;
	a.Dimensions(w, h);
	short const *occ = a.Occupy_List(false);
	short const *ovl = a.Overlap_List();
	o[i++] = a.RTTI;
	o[i++] = a.ID;
	o[i++] = a.FullName;
	o[i++] = a.IsCrushable;
	o[i++] = a.IsStealthy;
	o[i++] = a.IsSelectable;
	o[i++] = a.IsLegalTarget;
	o[i++] = a.IsInsignificant;
	o[i++] = a.IsImmune;
	o[i++] = a.IsSentient;
	o[i++] = a.IsFootprint;
	o[i++] = a.Armor;
	o[i++] = a.MaxStrength;
	o[i++] = a.ImageData != 0;
	o[i++] = a.DimensionData != 0;
	o[i++] = a.RadarIcon != 0;
	o[i++] = a.Remap;
	o[i++] = a.IsDoubleOwned;
	o[i++] = a.IsInvisible;
	o[i++] = a.IsLeader;
	o[i++] = a.IsScanner;
	o[i++] = a.IsNominal;
	o[i++] = a.IsTheater;
	o[i++] = a.IsTurretEquipped;
	o[i++] = a.IsRepairable;
	o[i++] = a.IsCrew;
	o[i++] = a.IsRemappable;
	o[i++] = a.IsCloakable;
	o[i++] = a.IsSelfHealing;
	o[i++] = a.IsExploding;
	o[i++] = a.MZone;
	o[i++] = a.ThreatRange;
	o[i++] = a.MaxPassengers;
	o[i++] = a.SightRange;
	o[i++] = a.Cost;
	o[i++] = a.Level;
	o[i++] = a.Prerequisite;
	o[i++] = a.Risk;
	o[i++] = a.Reward;
	o[i++] = a.MaxSpeed;
	o[i++] = a.Speed;
	o[i++] = a.MaxAmmo;
	o[i++] = a.Ownable;
	o[i++] = a.CameoData != 0;
	o[i++] = a.Rotation;
	o[i++] = a.ROT;
	o[i++] = a.PrimaryWeapon != 0;
	o[i++] = a.SecondaryWeapon != 0;
	o[i++] = a.HorizontalOffset;
	o[i++] = a.VerticalOffset;
	o[i++] = a.PrimaryOffset;
	o[i++] = a.PrimaryLateral;
	o[i++] = a.SecondaryOffset;
	o[i++] = a.SecondaryLateral;
	o[i++] = a.Points;
	o[i++] = a.IsFixedWing;
	o[i++] = a.IsLandable;
	o[i++] = a.IsRotorEquipped;
	o[i++] = a.IsRotorCustom;
	o[i++] = a.Type;
	o[i++] = a.Mission;
	o[i++] = a.Building;
	o[i++] = a.LandingSpeed;
	o[i++] = w;
	o[i++] = h;
	o[i++] = occ[0];
	o[i++] = occ[1];
	o[i++] = ovl[0];
	o[i++] = ovl[8];
	o[i++] = a.Max_Pips();
	o[i++] = a.Create_And_Place(0, HOUSE_NONE) ? 1 : 0;
}

static void check_all(char const *phase)
{
	(void)phase;
	for (int t = 0; t < (int)AIRCRAFT_COUNT; t++) {
		AircraftTypeClass const &a = AircraftTypeClass::As_Reference((AircraftType)t);
		int64_t cpp_snap[71];
		int64_t rust_snap[71];
		snap_cpp(a, cpp_snap);
		size_t n = cnc_adata_snapshot(cnc_adata_as_reference(t), rust_snap, 71);
		check_eq(71, (long long)n, "snapshot length", t);
		for (int i = 0; i < 71; i++) {
			checks++;
			if (cpp_snap[i] != rust_snap[i]) {
				failures++;
				std::printf("FAIL %s type %d slot %d: cpp=%lld rust=%lld\n",
					phase, t, i, (long long)cpp_snap[i], (long long)rust_snap[i]);
			}
		}
		char const *rust_name = cnc_adata_anim_name(t);
		checks++;
		if (std::strcmp(a.IniName, rust_name) != 0) {
			failures++;
			std::printf("FAIL %s type %d IniName: cpp=%s rust=%s\n", phase, t, a.IniName, rust_name);
		}
	}
}

int main(void)
{
	std::printf("AircraftType (RA) differential test (original C++ vs translated Rust)\n");

	AircraftTypeClass::Init_Heap();
	cnc_adata_init_heap();
	check_eq(AircraftTypes.Count(), cnc_adata_heap_count(), "heap count after Init_Heap", 0);
	check_all("init_heap");

	AircraftTypeClass::One_Time();
	cnc_adata_one_time();
	check_eq(AircraftTypes.Count(), cnc_adata_heap_count(), "heap count after One_Time", 0);
	check_all("one_time");

	AircraftTypeClass::Init(THEATER_TEMPERATE);
	cnc_adata_init_theater(THEATER_TEMPERATE);
	check_all("init_temperate");

	AircraftTypeClass::Init(THEATER_SNOW);
	cnc_adata_init_theater(THEATER_SNOW);
	check_all("init_snow");

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
