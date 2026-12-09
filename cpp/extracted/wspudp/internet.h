// The one name `wspudp.cpp` reaches from the shipped `INTERNET.H`.
//
// The shipped header is 40 lines of game-menu helpers; the unit names only the
// port global (`INTERNET.H:50`, defined at `INTERNET.CPP:75` as 1234). The
// shipped `long` is Win32's 32-bit width, pinned here the same way the address
// word is.
#ifndef INTERNET_H
#define INTERNET_H

#include <stdint.h>

extern int32_t PlanetWestwoodPortNumber;

#endif
