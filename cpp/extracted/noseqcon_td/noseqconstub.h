// The closure `noseqcon.cpp` needs from the object model -- the Tiberian Dawn
// `ConnectionClass` and `CommBufferClass`, both declared by the module's own
// `CONNECT.H`/`COMBUF.H`, not by the game object model.
//
// `TIBERIANDAWN/NOSEQCON.CPP` includes `function.h`, the umbrella that pulls in
// the whole game. Measured: the unit is **245 own live lines** and the three
// `*Class` names it reaches are `NonSequencedConnClass` (its own class),
// `ConnectionClass` (its base) and `CommBufferClass` (the packet queue).
//
// Only the reached members of the two dependencies are carried here, with the
// shipped bodies. Both classes are de-virtualised: this extraction is the only
// user of them, and the module never dispatches through either base.
//
// **The width trap is `unsigned long`.** On Win32 it is four bytes, so
// `CommHeaderType` is `2 + 1 + pad + 4 = 8` bytes and every queue timestamp is
// a 32-bit count. On this 64-bit host `unsigned long` is eight bytes, which
// would change `MaxPacketLen` by 8 for every connection and every queue entry
// layout. The extraction pins every shipped `unsigned long` to `uint32_t`.
//
// The queue-entry bit fields (`IsActive:1`, `IsACK:1`, ...) are carried as
// 32-bit words: the shipped code only ever writes 0 or 1 and reads them as
// booleans, so the observable behaviour is identical while the generated Rust
// keeps the same plain-integer shape.
#ifndef NOSEQCONSTUB_H
#define NOSEQCONSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

/* `CONNECT.H`: the header prefixed to every packet, with the shipped
   `unsigned long` pinned to 32 bits. */
typedef struct {
	unsigned short MagicNumber;
	unsigned char Code;
	uint32_t PacketID;
} CommHeaderType;

/* `COMBUF.H`: one output queue entry, with `unsigned long` pinned. */
typedef struct {
	uint32_t IsActive;
	uint32_t IsACK;
	uint32_t FirstTime;
	uint32_t LastTime;
	uint32_t SendCount;
	int BufLen;
	char *Buffer;
} SendQueueType;

/* `COMBUF.H`: one input queue entry. */
typedef struct {
	uint32_t IsActive;
	uint32_t IsRead;
	uint32_t IsACK;
	int BufLen;
	char *Buffer;
} ReceiveQueueType;

/* The clock value the differential harness drives; supplied by
   `noseqconstub.cpp` so the unit's `Time` reads an input, not its own
   storage. */
uint32_t NoseqconStubTime(void);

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

		/* `CONNECT.H`'s pure virtual hardware send, de-virtualised: this
		   extraction is its only caller and never dispatches through the base. */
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

/* `CONNECT.CPP:79-125`, reduced to the reached members. */
inline ConnectionClass::ConnectionClass (int maxlen, unsigned short magicnum,
	uint32_t retry_delta, uint32_t max_retries, uint32_t timeout)
{
	MaxPacketLen = maxlen + (int)sizeof(CommHeaderType);
	MagicNum = magicnum;
	RetryDelta = retry_delta;
	MaxRetries = max_retries;
	Timeout = timeout;
	PacketBuf = new char [ MaxPacketLen ];
}

/* `CONNECT.CPP:139-147`. */
inline ConnectionClass::~ConnectionClass ()
{
	delete [] PacketBuf;
}

/* `CONNECT.CPP:193-217` under the shipped `WWLIB32_H`: the current time in
   60ths of a second. The value is the harness's input. */
inline uint32_t ConnectionClass::Time (void)
{
	return NoseqconStubTime();
}

/* The reached slice of `COMBUF.H`'s `CommBufferClass`, with the shipped
   bodies from `COMBUF.CPP:75-137, 159-593`. */
class CommBufferClass {
	public:
		CommBufferClass (int numsend, int numrecieve, int maxlen);
		~CommBufferClass ();

		void Init (void);

		int Queue_Send (void *buf, int buflen);
		int UnQueue_Send (void *buf, int *buflen, int index);
		int Num_Send (void) { return (SendCount); }
		int Max_Send (void) { return (MaxSend); }
		SendQueueType * Get_Send (int index);

		int Queue_Receive (void *buf, int buflen);
		int UnQueue_Receive (void *buf, int *buflen, int index);
		int Num_Receive (void) { return (ReceiveCount); }
		int Max_Receive (void) { return (MaxReceive); }
		ReceiveQueueType * Get_Receive (int index);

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
		uint32_t SendTotal;
		int *SendIndex;

		ReceiveQueueType *ReceiveQueue;
		int ReceiveCount;
		uint32_t ReceiveTotal;
		int *ReceiveIndex;

		int DebugOffset;
		int DebugSize;
		char **DebugNames;
		int DebugMaxNames;
};

/* `COMBUF.CPP:75-114`. */
inline CommBufferClass::CommBufferClass (int numsend, int numreceive, int maxlen)
{
	int i;

	MaxSend = numsend;
	MaxReceive = numreceive;
	MaxPacketSize = maxlen;

	SendQueue = new SendQueueType[numsend];
	ReceiveQueue = new ReceiveQueueType[numreceive];

	SendIndex = new int[numsend];
	ReceiveIndex = new int[numreceive];

	for (i = 0; i < MaxSend; i++) {
		SendQueue[i].Buffer = new char[maxlen];
	}

	for (i = 0; i < MaxReceive; i++) {
		ReceiveQueue[i].Buffer = new char[maxlen];
	}

	Init();
}

/* `COMBUF.CPP:118-137`. */
inline CommBufferClass::~CommBufferClass ()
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

	delete [] SendIndex;
	delete [] ReceiveIndex;
}

/* `COMBUF.CPP:159-210`. */
inline void CommBufferClass::Init(void)
{
	int i;

	SendTotal = 0L;
	ReceiveTotal = 0L;

	DelaySum = 0L;
	NumDelay = 0L;
	MeanDelay = 0L;
	MaxDelay = 0L;

	SendCount = 0;
	ReceiveCount = 0;

	for (i = 0; i < MaxSend; i++) {
		SendQueue[i].IsActive = 0;
		SendQueue[i].IsACK = 0;
		SendQueue[i].FirstTime = 0L;
		SendQueue[i].LastTime = 0L;
		SendQueue[i].SendCount = 0L;
		SendQueue[i].BufLen = 0;

		SendIndex[i] = 0;
	}

	for (i = 0; i < MaxReceive; i++) {
		ReceiveQueue[i].IsActive = 0;
		ReceiveQueue[i].IsRead = 0;
		ReceiveQueue[i].IsACK = 0;
		ReceiveQueue[i].BufLen = 0;

		ReceiveIndex[i] = 0;
	}

	DebugOffset = 0;
	DebugSize = 0;
	DebugNames = NULL;
	DebugMaxNames = 0;
}

/* `COMBUF.CPP:253-318`. */
inline int CommBufferClass::Queue_Send(void *buf, int buflen)
{
	int i;
	int index;

	if (SendCount==MaxSend)
		return(0);

	index = -1;
	for (i = 0; i < MaxSend; i++) {
		if (SendQueue[i].IsActive==0) {
			index = i;
			break;
		}
	}

	SendQueue[index].IsActive = 1;
	SendQueue[index].IsACK = 0;
	SendQueue[index].FirstTime = 0L;
	SendQueue[index].LastTime = 0L;
	SendQueue[index].SendCount = 0L;
	SendQueue[index].BufLen = buflen;

	memcpy(SendQueue[index].Buffer,buf,buflen);

	SendIndex[SendCount] = index;

	SendCount++;
	SendTotal++;

	return(1);
}

/* `COMBUF.CPP:327-380`. */
inline int CommBufferClass::UnQueue_Send(void *buf, int *buflen, int index)
{
	int i;

	if (SendCount==0 || SendQueue[SendIndex[index]].IsActive==0)
		return(0);

	if (buf!=NULL) {
		memcpy(buf,SendQueue[SendIndex[index]].Buffer,
			SendQueue[SendIndex[index]].BufLen);
		(*buflen) = SendQueue[SendIndex[index]].BufLen;
	}

	SendQueue[SendIndex[index]].IsActive = 0;
	SendQueue[SendIndex[index]].IsACK = 0;
	SendQueue[SendIndex[index]].FirstTime = 0L;
	SendQueue[SendIndex[index]].LastTime = 0L;
	SendQueue[SendIndex[index]].SendCount = 0L;
	SendQueue[SendIndex[index]].BufLen = 0;

	for (i = index; i < SendCount - 1; i++) {
		SendIndex[i] = SendIndex[i + 1];
	}
	SendIndex[SendCount - 1] = 0;
	SendCount--;

	return(1);
}

/* `COMBUF.CPP:389-401`. */
inline SendQueueType * CommBufferClass::Get_Send(int index)
{
	if (SendQueue[SendIndex[index]].IsActive==0) {
		return(NULL);
	} else {
		return(&SendQueue[SendIndex[index]]);
	}
}

/* `COMBUF.CPP:416-482`. */
inline int CommBufferClass::Queue_Receive(void *buf, int buflen)
{
	int i;
	int index;

	if (ReceiveCount==MaxReceive) {
		return(0);
	}

	index = -1;
	for (i = 0; i < MaxReceive; i++) {
		if (ReceiveQueue[i].IsActive==0) {
			index = i;
			break;
		}
	}

	ReceiveQueue[index].IsActive = 1;
	ReceiveQueue[index].IsRead = 0;
	ReceiveQueue[index].IsACK = 0;
	ReceiveQueue[index].BufLen = buflen;

	memcpy(ReceiveQueue[index].Buffer,buf,buflen);

	ReceiveIndex[ReceiveCount] = index;

	ReceiveCount++;
	ReceiveTotal++;

	return(1);
}

/* `COMBUF.CPP:497-550`. */
inline int CommBufferClass::UnQueue_Receive(void *buf, int *buflen, int index)
{
	int i;

	if (ReceiveCount==0 || ReceiveQueue[ReceiveIndex[index]].IsActive==0) {
		return(0);
	}

	if (buf!=NULL) {
		memcpy(buf,ReceiveQueue[ReceiveIndex[index]].Buffer,
			ReceiveQueue[ReceiveIndex[index]].BufLen);
		(*buflen) = ReceiveQueue[ReceiveIndex[index]].BufLen;
	}

	ReceiveQueue[ReceiveIndex[index]].IsActive = 0;
	ReceiveQueue[ReceiveIndex[index]].IsRead = 0;
	ReceiveQueue[ReceiveIndex[index]].IsACK = 0;
	ReceiveQueue[ReceiveIndex[index]].BufLen = 0;

	for (i = index; i < ReceiveCount - 1; i++) {
		ReceiveIndex[i] = ReceiveIndex[i + 1];
	}
	ReceiveIndex[ReceiveCount - 1] = 0;
	ReceiveCount--;

	return(1);
}

/* `COMBUF.CPP:558-570`. */
inline ReceiveQueueType * CommBufferClass::Get_Receive(int index)
{
	if (ReceiveQueue[ReceiveIndex[index]].IsActive==0) {
		return(NULL);
	} else {
		return(&ReceiveQueue[ReceiveIndex[index]]);
	}
}

/* `COMBUF.CPP:594-625`. */
inline void CommBufferClass::Add_Delay(uint32_t delay)
{
	int roundoff = 0;

	if (NumDelay==256) {
		DelaySum -= MeanDelay;
		DelaySum += delay;
		if ( (DelaySum & 0x00ff) > 127)
			roundoff = 1;
		MeanDelay = (DelaySum >> 8) + roundoff;
	} else {
		NumDelay++;
		DelaySum += delay;
		MeanDelay = DelaySum / NumDelay;
	}

	if (delay > MaxDelay)
		MaxDelay = delay;
}

#endif
