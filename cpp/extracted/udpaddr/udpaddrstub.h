// The exact external closure of UDPADDR.CPP: nothing.
//
// The live code is one function that returns `false`. The dialog in the
// shipped source is inside `#if (0)//PG` and reaches `GadgetClass`,
// `ColorListClass`, `CCINIClass`, `PacketTransport` and the rest only in that
// dead branch, so none of it is carried. `prepare_udpaddr.py` asserts that no
// live line names any of them and that the dead branch stays compiled out.
#ifndef UDPADDRSTUB_H
#define UDPADDRSTUB_H

#endif
