// The closure `nullconn.cpp` needs from the object model -- the Red Alert
// `ConnectionClass` (`CONNECT.H:128-300`) and the packet header
// `CommHeaderType` (`CONNECT.H:112-117`).
//
// `REDALERT/NULLCONN.CPP` includes `function.h`, the umbrella that pulls in the
// whole game. Measured: the unit is 43 own live lines and the two `*Class`
// names it reaches are `NullModemConnClass` (the module's own class) and
// `ConnectionClass` (its immediate base, declared by the module's own
// `CONNECT.H`, not by the game object model).
//
// Only the base members the unit reaches are flattened here:
//
//   * the constructor -- `NULLCONN.CPP:56-57` chains to
//     `ConnectionClass(numsend, numreceive, maxlen, magicnum, 60, -1, 1200)`;
//   * the destructor -- `NULLCONN.CPP:93` runs the base destructor after
//     `delete [] SendBuf`;
//   * `Init` -- `NULLCONN.CPP:120/128` calls `ConnectionClass::Init()`;
//   * `MaxPacketLen` -- read by the inline `Actual_Max_Packet`.
//
// The shipped `ConnectionClass` constructor (`CONNECT.CPP:80-125`) computes
// `MaxPacketLen = maxlen + sizeof(CommHeaderType)`, stores the five settings,
// allocates `PacketBuf`, and allocates the `CommBufferClass` `Queue`. `Queue`
// is not reached by this unit's own bodies, so the stub does not carry
// `CommBufferClass`; `Init` therefore resets the shipped counters and sequence
// IDs and leaves the absent queue alone.
//
// **The width trap is `unsigned long`.** On Win32 it is four bytes, so
// `CommHeaderType` is `2 + 1 + pad + 4 = 8` bytes and every connection's
// `MaxPacketLen` is `maxlen + 8`. On this 64-bit host it is eight bytes, so the
// shipped `unsigned long` is pinned to `uint32_t` throughout, exactly as
// `cpp/extracted/connect/connect.h` does for the Tiberian Dawn twin.
#ifndef NULLCONNSTUB_H
#define NULLCONNSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `WIN32`'s port handle; the shipped build defines WIN32 (`RedAlert.vcxproj`),
   so `NULLCONN.H` selects the `HANDLE` branch. */
typedef void *HANDLE;

/* The GreenLeaf type spelled by the `#else` branch of `NULLCONN.H`; declared so
   the non-Win32 spelling still parses. */
typedef struct PORT PORT;

/* `CONNECT.H:112-117`, with the shipped `unsigned long` pinned to 32 bits. */
typedef struct {
	unsigned short MagicNumber;
	unsigned char Code;
	uint32_t PacketID;
} CommHeaderType;

/* The reached slice of `CONNECT.H`'s `ConnectionClass`. */
class ConnectionClass {
	public:
		ConnectionClass (int numsend, int numrecieve, int maxlen,
			unsigned short magicnum, uint32_t retry_delta,
			uint32_t max_retries, uint32_t timeout, int extralen = 0);
		~ConnectionClass ();

		void Init (void);

		/* `CONNECT.H:207-209`: the hardware-dependent send, pure virtual in the
		   shipped class. De-virtualised here: only `NullModemConnClass` overrides
		   it, and the module never dispatches through the base. */
		int Send (char *buf, int buflen, void *extrabuf,
			int extralen);

	protected:
		/* `CONNECT.CPP:96`; read by the module's inline `Actual_Max_Packet`. */
		int MaxPacketLen;

		/* `CONNECT.CPP:121`; freed by the base destructor. */
		char *PacketBuf;

		/* `CONNECT.CPP:101-125`, the five settings the constructor stores. */
		unsigned short MagicNum;
		uint32_t RetryDelta;
		uint32_t MaxRetries;
		uint32_t Timeout;

		/* `CONNECT.CPP:179-185`, the state `Init` resets. */
		uint32_t NumRecNoAck;
		uint32_t NumRecAck;
		uint32_t NumSendNoAck;
		uint32_t NumSendAck;
		uint32_t LastSeqID;
		uint32_t LastReadID;
};

/* `CONNECT.CPP:80-125`, reduced to the reached members; `Queue` is not reached
   by this unit's own bodies and is not carried. */
inline ConnectionClass::ConnectionClass (int numsend, int numrecieve,
	int maxlen, unsigned short magicnum, uint32_t retry_delta,
	uint32_t max_retries, uint32_t timeout, int extralen)
{
	(void)numsend;
	(void)numrecieve;
	(void)extralen;
	MaxPacketLen = maxlen + (int)sizeof(CommHeaderType);
	MagicNum = magicnum;
	RetryDelta = retry_delta;
	MaxRetries = max_retries;
	Timeout = timeout;
	PacketBuf = new char [ MaxPacketLen ];
}

/* `CONNECT.CPP:151-159`. */
inline ConnectionClass::~ConnectionClass ()
{
	delete [] PacketBuf;
}

/* `CONNECT.CPP:177-189`, with the absent `Queue` reduction declared above. */
inline void ConnectionClass::Init (void)
{
	NumRecNoAck = 0;
	NumRecAck = 0;
	NumSendNoAck = 0;
	NumSendAck = 0;
	LastSeqID = 0xffffffffu;
	LastReadID = 0xffffffffu;
}

#endif
