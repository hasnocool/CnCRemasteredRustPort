// The closure `ccten.cpp` needs, and it is nearly nothing.
//
// `REDALERT/CCTEN.CPP` is the TEN (Total Entertainment Network) connection
// control: init, shutdown, connect, destroy, the mono debug dump and four
// server-message senders. It is wrapped whole in `#if(TEN)`, and the shipped
// build pins that macro to **0** (`REDALERT/DEFINES.H:186` -- the comment at
// `:177` warns that only one of the online services may be enabled at a time).
// The measured live unit is therefore only the nine `#else`/empty fallbacks:
//
// * `Init_TEN` -- `return (1);`
// * `Shutdown_TEN` -- empty
// * `Connect_TEN` -- `return;`
// * `Destroy_TEN_Connection` -- `id = id; error = error;`
// * `Debug_Mono` -- empty
// * `Send_TEN_Win_Packet` -- empty
// * `Send_TEN_Alliance` -- `whom = whom; ally = ally;`
// * `Send_TEN_Out_Of_Sync` -- empty
// * `Send_TEN_Packet_Too_Late` -- empty
//
// and those reach nothing outside themselves: no `Session`, no `Ten`, no
// object model at all. The class set the measurement names is empty. The stub
// carries only the pinned macro and the declarations.
#ifndef CCTENSTUB_H
#define CCTENSTUB_H

/* `REDALERT/DEFINES.H:186`, verbatim: the shipped build compiles the whole
** `#if(TEN)` unit out. */
#define TEN	0

/* `FUNCTION.H`'s declarations of the unit's own nine functions. */
int Init_TEN(void);
void Shutdown_TEN(void);
void Connect_TEN(void);
void Destroy_TEN_Connection(int id, int error);
void Debug_Mono(void);
void Send_TEN_Win_Packet(void);
void Send_TEN_Alliance(char *whom, int ally);
void Send_TEN_Out_Of_Sync(void);
void Send_TEN_Packet_Too_Late(void);

#endif
