// The closure `flasher.cpp` needs from the object model.
//
// `REDALERT/FLASHER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model -- the 168-file blocker. But the module itself needs
// nothing from it: after the preprocessor, `flasher.cpp` is 31 lines whose only
// external names are `HOUSE_COUNT` (an enumerator in `Defines.H`) and
// `NoInitClass` (an empty tag struct in `FTIMER.H`). `MonoClass`, which
// `Debug_Dump` needs, is behind `#ifdef CHEAT_KEYS` and that is not defined.
//
// So this stub supplies the two, spelled exactly as the shipped headers spell
// them:
//
//   * `HOUSE_COUNT` is the count of the `HousesType` enumerators in `Defines.H`,
//     which is 20 -- measured by walking the enum, not guessed. It is the length
//     of `FlasherClass::FlashCountPerPlayer` and the bound of the loops that
//     walk it, so a wrong number changes the module's answers.
//   * `NoInitClass` is the "construct without initialising" tag the object model
//     tags each of its "leave it alone" constructors with. Its `operator()` is
//     empty, and `FlasherClass(NoInitClass const &)` is declared and never
//     defined -- its body is `{}` in the header, so nothing is lost.
//
// This is the same shape as `mixfilestub.h` and `bmp8stub.h`: the module's own
// logic is what the differential harness compares, and the two names it reaches
// for from the object model are supplied rather than dragged in.
#ifndef FLASHERSTUB_H
#define FLASHERSTUB_H

/* `HOUSE_COUNT`, from `Defines.H`'s `HousesType`. */
#define HOUSE_COUNT 20

/* `NoInitClass`, from `FTIMER.H`. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

#endif
