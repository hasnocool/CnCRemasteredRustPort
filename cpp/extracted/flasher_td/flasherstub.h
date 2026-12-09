// The closure `flasher.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/FLASHER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over
// the shipped file, the unit's live lines reach exactly one external name,
// `HOUSE_COUNT`. The Red Alert twin's header also declares a
// `FlasherClass(NoInitClass const &)` constructor, which is why *that* closure
// carries `NoInitClass`; the Tiberian Dawn header does not, so this stub does
// not either -- the closure is re-derived, not copied.
//
// `HOUSE_COUNT` is the count of `HousesType`'s enumerators in `DEFINES.H`, and
// in Tiberian Dawn that enum runs `HOUSE_GOOD=0` through `HOUSE_MULTI6=9`, so
// `HOUSE_COUNT` is **10**, not Red Alert's 20. It is the array bound and both
// loop bounds: a wrong number changes every answer the module gives, so
// `patch_flasher_td_output.py` asserts the shipped 10 and refuses anything else.
//
// `MonoClass`, which `Debug_Dump` needs, sits behind `#ifdef CHEAT_KEYS`, which
// no file and no project setting defines -- so it never reaches the translation
// unit at all, and is not part of the closure.
#ifndef FLASHERSTUB_H
#define FLASHERSTUB_H

/* `HOUSE_COUNT`, from `DEFINES.H`'s `HousesType` -- Tiberian Dawn's is 10. */
enum { HOUSE_COUNT = 10 };

#endif
