// The closure `rules.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/RULES.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 52 own live lines, and the only
// live bodies are `DifficultyClass::DifficultyClass` and
// `RulesClass::RulesClass`. The two `*Class` names it reaches are the module's
// own classes; no foreign object-model class is touched and there are no
// virtual calls, no table accessors and no drawing.
//
// The one umbrella name the live code needs is `DIFF_COUNT`, the count of the
// difficulty records in `RulesClass::Diff`. The shipped `DEFINES.H:222-231`
// defines `DiffType` with three difficulty levels, so `DIFF_COUNT` is 3. The
// enum is copied verbatim rather than reduced to a `#define`, because the
// translator carries the enumerator names through to the translation and the
// harness pins the count.
//
// The two classes and their shipped default values live in `rules.h`; this
// stub carries only the type the header's `Diff[DIFF_COUNT]` member needs.
#ifndef RULESSTUB_H
#define RULESSTUB_H

/* `DEFINES.H:222-231`'s difficulty enum, verbatim. */
typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,

	DIFF_COUNT,
	DIFF_FIRST = 0
} DiffType;

#endif
