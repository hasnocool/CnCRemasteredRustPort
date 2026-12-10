// The object pools, the type reference tables and the map the `target`
// closure keeps out of the translation.
//
// `TARGET.CPP` resolves a target value through the fourteen shipped object
// pools (`EXTERNS.H:206-222`), the nine type-class reference tables
// (`TYPE.H`'s `As_Reference` statics) and the cell map (`EXTERNS.H:188`).
// They are declared in `targetstub.h` and defined here, so the shipped
// `target.cpp` translation unit and the differential harness share one
// instance in the C++ build. The Rust side carries the equivalent state in
// `rust/cnc_target/src/lib.rs`, which is what the harness compares against.
#include "target.h"

TFixedIHeapClass<AircraftClass> Aircraft;
TFixedIHeapClass<AnimClass> Anims;
TFixedIHeapClass<BuildingClass> Buildings;
TFixedIHeapClass<BulletClass> Bullets;
TFixedIHeapClass<InfantryClass> Infantry;
TFixedIHeapClass<OverlayClass> Overlays;
TFixedIHeapClass<SmudgeClass> Smudges;
TFixedIHeapClass<TeamClass> Teams;
TFixedIHeapClass<TeamTypeClass> TeamTypes;
TFixedIHeapClass<TerrainClass> Terrains;
TFixedIHeapClass<TriggerClass> Triggers;
TFixedIHeapClass<UnitClass> Units;
TFixedIHeapClass<VesselClass> Vessels;
TFixedIHeapClass<TriggerTypeClass> TriggerTypes;

InfantryTypeClass InfantryTypeClass::Slots[64];
UnitTypeClass UnitTypeClass::Slots[64];
VesselTypeClass VesselTypeClass::Slots[64];
AircraftTypeClass AircraftTypeClass::Slots[64];
BuildingTypeClass BuildingTypeClass::Slots[64];
BulletTypeClass BulletTypeClass::Slots[64];
OverlayTypeClass OverlayTypeClass::Slots[64];
SmudgeTypeClass SmudgeTypeClass::Slots[64];
TerrainTypeClass TerrainTypeClass::Slots[64];
AnimTypeClass AnimTypeClass::Slots[64];

MapEditClass Map;
