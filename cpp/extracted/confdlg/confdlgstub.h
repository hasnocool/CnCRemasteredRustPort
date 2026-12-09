// The closure `confdlg.cpp` needs from the object model.
//
// `REDALERT/CONFDLG.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model, plus its own `confdlg.h`. Measured: the unit is **5 own
// live lines**, and its only live definition is
// `ConfirmationClass::Process(int)` (`CONFDLG.CPP:41-45`):
//
//     text;
//     return true;
//
// The body reads no member, writes no member, calls nothing and dereferences
// nothing. The character-string overload
// `ConfirmationClass::Process(char const *)` is inside `#if (0)` (`:47-243`),
// so it is not part of this build and is not reached here.
//
// `ConfirmationClass` itself (`CONFDLG.H:39-51`) has no base class, no fields,
// an empty constructor and a two-value private enum; the routed header defines
// it. Therefore the closure this stub must supply is **empty**: there is no
// vendor `*Class`, no window call, no text lookup and no key source in the
// live body to flatten. `gadget.h` -- the header the unit includes but whose
// every name the live lines never touch -- is replaced by this file so the
// extraction does not drag `link.h` and the gadget hierarchy into the
// translation.
//
// Anything declared here would be a name the unit does not use.
#ifndef CONFDLGSTUB_H
#define CONFDLGSTUB_H
#endif
