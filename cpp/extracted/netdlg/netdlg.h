#ifndef NETDLG_H
#define NETDLG_H

// The closure `netdlg.cpp` needs from the object model. Measured with
// `tools/measure_units.py --defines shipped REDALERT/NETDLG.CPP`: 6 own live
// lines -- the six `//PG` stub definitions at the top of the shipped file.
// Everything after them sits inside `#if (0) //PG` (line 116 to the closing
// `#endif` at EOF) and is compiled out of every build; it is kept verbatim
// in `netdlg.cpp` and deliberately not translated.
//
// Declarations are `FUNCTION.H`'s NETDLG.CPP block (lines 792-796) plus
// `EXTERNS.H`'s Client/Server_Remote_Connect (lines 478-479). The shipped
// file defines only these six; Shutdown_Network, Compute_Name_CRC and
// Net_Reconnect_Dialog exist only inside the `#if (0)` body.
#include "netdlgstub.h"

bool Init_Network(void);
bool Remote_Connect(void);
bool Client_Remote_Connect(void);
bool Server_Remote_Connect(void);
void Destroy_Connection(int id, int error);
bool Process_Global_Packet(GlobalPacketType *packet, IPXAddressClass *address);

#endif
