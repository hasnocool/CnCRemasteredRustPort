// The closure `REDALERT/SEQCONN.CPP` needs from the object model: the
// `ConnectionClass` base (`CONNECT.H`) and the `CommQueueClass` packet
// queue (`COMQUEUE.H`/`COMQUEUE.CPP`).
//
// `SEQCONN.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps
// the whole file; `tools/measure_units.py` reports 0 own live lines). The
// extraction resurrects the body verbatim (see `tools/prepare_seqconn.py`)
// against this stub, which carries only the members the bodies reach:
//
//   * `ConnectionClass` -- the constructor the shipped body chains to,
//     `MaxPacketLen`, `PacketBuf`, `MagicNum`, `RetryDelta`,
//     `MaxRetries`, `Timeout`, `Time()` and the hardware `Send`;
//   * `CommQueueClass` -- constructor, destructor, `Init`, `Queue_Send`,
//     `UnQueue_Send`, `Next_Send`, `Queue_Receive`, `UnQueue_Receive`,
//     `Next_Receive`, `Num_Receive` and `Add_Delay`, with the shipped
//     bodies (`COMQUEUE.CPP:74-660`), including the shipped `Init` quirk
//     that zeroes `ReceiveQueue[i].BufLen` inside the `MaxSend` loop.
//
// Deviations forced by the resurrection, all in the shipped body's own
// terms (the file was never compiled against the shipped headers):
//
//   * the shipped body chains to a five-argument `ConnectionClass`
//     constructor and calls a two-argument `Send`; the stub declares
//     exactly those, where `CONNECT.H` declares eight-argument and
//     four-argument pure-virtual forms;
//   * the classes are de-virtualised: this extraction is their only user
//     and nothing dispatches through a base pointer (the `noseqconstub.h`
//     precedent);
//   * **the width trap is `unsigned long`.** On Win32 it is four bytes, so
//     `CommHeaderType` is `2 + 1 + pad + 4 = 8` bytes and `MaxPacketLen`
//     is `maxlen + 8`. Every shipped `unsigned long` is pinned to
//     `uint32_t`;
//   * the queue-entry bit fields are carried as `uint32_t` words (the
//     shipped code only ever writes 0 or 1);
//   * fresh allocations are zero-filled (the `vectorstub.h` precedent):
//     the shipped `new char[n]` leaves them uninitialised, and the header
//     padding byte of every queued packet would otherwise differ.
//
// `Time()` and `Send` are the harness's inputs, defined in
// `seqconnstub.cpp` on the C++ side and in `lib.rs` on the Rust side.
#ifndef SEQCONNSTUB_H
#define SEQCONNSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* `CONNECT.H:118-122`, with `PacketID` pinned to 32 bits. */
typedef struct {
	unsigned short MagicNumber;
	unsigned char Code;
	uint32_t PacketID;
} CommHeaderType;

/* `COMQUEUE.H:67-75`, bit fields carried as words (see above). */
typedef struct {
	uint32_t IsActive;
	uint32_t IsACK;
	uint32_t FirstTime;
	uint32_t LastTime;
	uint32_t SendCount;
	int BufLen;
	char *Buffer;
} SendQueueType;

/* `COMQUEUE.H:80-86`, bit fields carried as words. */
typedef struct {
	uint32_t IsActive;
	uint32_t IsRead;
	uint32_t IsACK;
	int BufLen;
	char *Buffer;
} ReceiveQueueType;

/* The clock value the differential harness drives. */
uint32_t SeqconnStubTime(void);

/* The reached slice of `CONNECT.H`'s `ConnectionClass`. */
class ConnectionClass {
	public:
		enum ConnectionEnum {
			PACKET_DATA_ACK,
			PACKET_DATA_NOACK,
			PACKET_ACK,
			PACKET_COUNT,
		};

		ConnectionClass (int maxlen, unsigned short magicnum,
			uint32_t retry_delta, uint32_t max_retries, uint32_t timeout);
		~ConnectionClass ();

		static uint32_t Time (void);

		/* The hardware send the shipped body calls; defined by the stub. */
		int Send (char *buf, int buflen);

		unsigned short Magic_Num (void) { return (MagicNum); }

	protected:
		int MaxPacketLen;
		char *PacketBuf;
		unsigned short MagicNum;
		uint32_t RetryDelta;
		uint32_t MaxRetries;
		uint32_t Timeout;
};

/* `CONNECT.CPP`'s constructor, reduced to the reached members. */
inline ConnectionClass::ConnectionClass (int maxlen, unsigned short magicnum,
	uint32_t retry_delta, uint32_t max_retries, uint32_t timeout)
{
	MaxPacketLen = maxlen + (int)sizeof(CommHeaderType);
	MagicNum = magicnum;
	RetryDelta = retry_delta;
	MaxRetries = max_retries;
	Timeout = timeout;
	PacketBuf = new char [ MaxPacketLen ];
	memset(PacketBuf, 0, MaxPacketLen);
}

inline ConnectionClass::~ConnectionClass ()
{
	delete [] PacketBuf;
}

/* `CONNECT.CPP`'s `Time`: the current time in 60ths of a second. */
inline uint32_t ConnectionClass::Time (void)
{
	return SeqconnStubTime();
}

/* The reached slice of `COMQUEUE.H`'s `CommQueueClass`, with the shipped
   bodies from `COMQUEUE.CPP`. */
class CommQueueClass {
	public:
		CommQueueClass (int numsend, int numrecieve, int maxlen);
		~CommQueueClass ();

		void Init (void);

		int Queue_Send (void *buf, int buflen);
		int UnQueue_Send (void *buf, int *buflen);
		SendQueueType * Next_Send (void);
		int Num_Send (void) { return (SendCount); }
		int Max_Send (void) { return (MaxSend); }

		int Queue_Receive (void *buf, int buflen);
		int UnQueue_Receive (void *buf, int *buflen);
		ReceiveQueueType * Next_Receive (void);
		int Num_Receive (void) { return (ReceiveCount); }
		int Max_Receive (void) { return (MaxReceive); }

		void Add_Delay (uint32_t delay);

	private:
		int MaxSend;
		int MaxReceive;
		int MaxPacketSize;

		uint32_t DelaySum;
		uint32_t NumDelay;
		uint32_t MeanDelay;
		uint32_t MaxDelay;

		SendQueueType *SendQueue;
		int SendCount;
		int SendNext;
		int SendEmpty;
		uint32_t SendTotal;

		ReceiveQueueType *ReceiveQueue;
		int ReceiveCount;
		int ReceiveNext;
		int ReceiveEmpty;
		uint32_t ReceiveTotal;

		int DebugOffset;
		int DebugSize;
		char **DebugNames;
		int DebugMaxNames;
};

/* `COMQUEUE.CPP:74-105`. */
inline CommQueueClass::CommQueueClass (int numsend, int numreceive, int maxlen)
{
	int i;

	MaxSend = numsend;
	MaxReceive = numreceive;
	MaxPacketSize = maxlen;

	SendQueue = new SendQueueType[numsend];
	ReceiveQueue = new ReceiveQueueType[numreceive];

	for (i = 0; i < MaxSend; i++) {
		SendQueue[i].Buffer = new char[maxlen];
		memset(SendQueue[i].Buffer, 0, maxlen);
	}

	for (i = 0; i < MaxReceive; i++) {
		ReceiveQueue[i].Buffer = new char[maxlen];
		memset(ReceiveQueue[i].Buffer, 0, maxlen);
	}

	Init();
}

/* `COMQUEUE.CPP:121-139`. */
inline CommQueueClass::~CommQueueClass ()
{
	int i;

	for (i = 0; i < MaxSend; i++) {
		delete [] SendQueue[i].Buffer;
	}

	for (i = 0; i < MaxReceive; i++) {
		delete [] ReceiveQueue[i].Buffer;
	}

	delete [] SendQueue;
	delete [] ReceiveQueue;
}

/* `COMQUEUE.CPP:156-205`, including the shipped `ReceiveQueue[i].BufLen`
   write inside the `MaxSend` loop. */
inline void CommQueueClass::Init(void)
{
	int i;

	SendTotal = 0L;
	ReceiveTotal = 0L;

	DelaySum = 0L;
	NumDelay = 0L;
	MeanDelay = 0L;
	MaxDelay = 0L;

	SendCount = 0;
	SendNext = 0;
	SendEmpty = 0;

	ReceiveCount = 0;
	ReceiveNext = 0;
	ReceiveEmpty = 0;

	for (i = 0; i < MaxSend; i++) {
		SendQueue[i].IsActive = 0;
		SendQueue[i].IsACK = 0;
		SendQueue[i].FirstTime = 0L;
		SendQueue[i].LastTime = 0L;
		SendQueue[i].SendCount = 0L;
		ReceiveQueue[i].BufLen = 0;
	}
	for (i = 0; i < MaxReceive; i++) {
		ReceiveQueue[i].IsActive = 0;
		ReceiveQueue[i].IsRead = 0;
		ReceiveQueue[i].IsACK = 0;
		ReceiveQueue[i].BufLen = 0;
	}

	DebugOffset = 0;
	DebugSize = 0;
	DebugNames = NULL;
	DebugMaxNames = 0;
}

/* `COMQUEUE.CPP:223-260`. */
inline int CommQueueClass::Queue_Send(void *buf, int buflen)
{
	if (SendCount==MaxSend || SendQueue[SendEmpty].IsActive!=0) {
		return(0);
	}

	SendQueue[SendEmpty].IsActive = 1;
	SendQueue[SendEmpty].IsACK = 0;
	SendQueue[SendEmpty].FirstTime = 0L;
	SendQueue[SendEmpty].LastTime = 0L;
	SendQueue[SendEmpty].SendCount = 0L;
	SendQueue[SendEmpty].BufLen = buflen;

	memcpy(SendQueue[SendEmpty].Buffer,buf,buflen);

	SendCount++;
	SendEmpty++;
	if (SendEmpty==MaxSend) {
		SendEmpty = 0;
	}

	SendTotal++;

	return(1);
}

/* `COMQUEUE.CPP:278-312`. */
inline int CommQueueClass::UnQueue_Send(void *buf, int *buflen)
{
	if (SendCount==0 || SendQueue[SendNext].IsActive==0) {
		return(0);
	}

	if (buf!=NULL) {
		memcpy(buf,SendQueue[SendNext].Buffer,SendQueue[SendNext].BufLen);
		(*buflen) = SendQueue[SendNext].BufLen;
	}

	SendQueue[SendNext].IsActive = 0;
	SendQueue[SendNext].IsACK = 0;
	SendQueue[SendNext].FirstTime = 0L;
	SendQueue[SendNext].LastTime = 0L;
	SendQueue[SendNext].SendCount = 0L;
	SendQueue[SendNext].BufLen = 0;
	SendCount--;
	SendNext++;
	if (SendNext==MaxSend) {
		SendNext = 0;
	}

	return(1);
}

/* `COMQUEUE.CPP:329-337`. */
inline SendQueueType * CommQueueClass::Next_Send(void)
{
	if (SendCount==0) {
		return(NULL);
	} else {
		return(&SendQueue[SendNext]);
	}
}

/* `COMQUEUE.CPP:391-426`. */
inline int CommQueueClass::Queue_Receive(void *buf, int buflen)
{
	if (ReceiveCount==MaxReceive || ReceiveQueue[ReceiveEmpty].IsActive!=0) {
		return(0);
	}

	ReceiveQueue[ReceiveEmpty].IsActive = 1;
	ReceiveQueue[ReceiveEmpty].IsRead = 0;
	ReceiveQueue[ReceiveEmpty].IsACK = 0;
	ReceiveQueue[ReceiveEmpty].BufLen = buflen;

	memcpy(ReceiveQueue[ReceiveEmpty].Buffer,buf,buflen);

	ReceiveCount++;
	ReceiveEmpty++;
	if (ReceiveEmpty==MaxReceive) {
		ReceiveEmpty = 0;
	}

	ReceiveTotal++;

	return(1);
}

/* `COMQUEUE.CPP:444-477`. */
inline int CommQueueClass::UnQueue_Receive(void *buf, int *buflen)
{
	if (ReceiveCount==0 || ReceiveQueue[ReceiveNext].IsActive==0) {
		return(0);
	}

	if (buf!=NULL) {
		memcpy(buf,ReceiveQueue[ReceiveNext].Buffer,
			ReceiveQueue[ReceiveNext].BufLen);
		(*buflen) = ReceiveQueue[ReceiveNext].BufLen;
	}

	ReceiveQueue[ReceiveNext].IsActive = 0;
	ReceiveQueue[ReceiveNext].IsRead = 0;
	ReceiveQueue[ReceiveNext].IsACK = 0;
	ReceiveQueue[ReceiveNext].BufLen = 0;
	ReceiveCount--;
	ReceiveNext++;
	if (ReceiveNext==MaxReceive) {
		ReceiveNext = 0;
	}

	return(1);
}

/* `COMQUEUE.CPP:494-502`. */
inline ReceiveQueueType * CommQueueClass::Next_Receive(void)
{
	if (ReceiveCount==0) {
		return(NULL);
	} else {
		return(&ReceiveQueue[ReceiveNext]);
	}
}

/* `COMQUEUE.CPP:565-586`. */
inline void CommQueueClass::Add_Delay(uint32_t delay)
{
	int roundoff = 0;

	if (NumDelay==256) {
		DelaySum -= MeanDelay;
		DelaySum += delay;
		if ( (DelaySum & 0x00ff) > 127) {
			roundoff = 1;
		}
		MeanDelay = (DelaySum >> 8) + roundoff;
	} else {
		NumDelay++;
		DelaySum += delay;
		MeanDelay = DelaySum / NumDelay;
	}

	if (delay > MaxDelay) {
		MaxDelay = delay;
	}
}

#endif
