// The global state the crate closure keeps out of the translation.
//
// `CRATE.CPP` reaches four globals through `function.h`: the scenario-init
// flag, the rules, the map, and the frame clock. They are declared in
// `cratestub.h` and defined here, so the shipped `crate.cpp` translation unit
// and the differential harness share one instance in the C++ build. The Rust
// side carries the equivalent state in `rust/cnc_crate/src/lib.rs`, which is
// what the harness compares against.
//
// `RandomSeed` is the deterministic stand-in for `Scen.RandomNumber`; the
// harness sets it to the same seed on both sides before every case.
#include "cratestub.h"

int ScenarioInit = 0;

RulesClass Rule;

int32_t Frame = 0;

uint32_t RandomSeed = 0;

MapClass Map;
