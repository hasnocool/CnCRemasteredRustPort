// The module header for `REDALERT/COMBAT.CPP`.
//
// The shipped file includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`:
// 176 own live lines and the class set
// `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'SmudgeClass',
// 'TechnoClass', 'WarheadTypeClass']`. `combatstub.h` is the de-virtualised
// closure: the reached members of those six classes, the five global inputs
// (`Warheads`, `OverlayTypes`, `Rule`, `Special`, `Map`), the shipped
// coordinate and fixed-point helpers, and the `AnimType`/`TemplateType`/
// `SmudgeType` spellings the four bodies return or test.
#ifndef COMBAT_H

#include "combatstub.h"

#define COMBAT_H

int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance);
void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead);
AnimType Combat_Anim(int damage, WarheadType warhead, LandType land);
void Wide_Area_Damage(COORDINATE coord, LEPTON radius, int rawdamage, TechnoClass * source, WarheadType warhead);

#endif
