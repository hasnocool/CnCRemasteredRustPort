// The object pools the `target_td` closure keeps out of the translation.
//
// `TARGET.CPP` resolves a target value through the ten shipped object pools
// (`EXTERNS.H:141-154`). They are declared in `targetstub.h` and defined here,
// so the shipped `target.cpp` translation unit and the differential harness
// share one instance in the C++ build. The Rust side carries the equivalent
// state in `rust/cnc_target_td/src/lib.rs`, which is what the harness compares
// against.
#include "target.h"

TFixedIHeapClass<UnitClass> Units;
TFixedIHeapClass<TerrainClass> Terrains;
TFixedIHeapClass<InfantryClass> Infantry;
TFixedIHeapClass<BulletClass> Bullets;
TFixedIHeapClass<BuildingClass> Buildings;
TFixedIHeapClass<AnimClass> Anims;
TFixedIHeapClass<AircraftClass> Aircraft;
TFixedIHeapClass<TriggerClass> Triggers;
TFixedIHeapClass<TeamTypeClass> TeamTypes;
TFixedIHeapClass<TeamClass> Teams;
