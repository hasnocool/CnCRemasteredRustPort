// The module header for `TIBERIANDAWN/COMBAT.CPP`.
//
// The shipped file includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`:
// 76 own live lines and the class set
// `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'TechnoClass',
// 'WarheadTypeClass']`. `combatstub.h` is the de-virtualised closure: the
// reached members of those five classes, the four global inputs
// (`Warheads`, `OverlayTypes`, `Special`, `Map`), and the shipped coordinate
// and fixed-point helpers.
#ifndef COMBAT_H

#include "combatstub.h"

#define COMBAT_H

int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance);
void Explosion_Damage(COORDINATE coord, unsigned strength, TechnoClass *source, WarheadType warhead);

#endif
