// The unit's own header: `REDALERT/SEQCONN.H`'s `SequencedConnClass`.
//
// `SEQCONN.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps
// the whole file), so the extraction resurrects its bodies verbatim
// against this header plus `seqconnstub.h` (the `ConnectionClass` slice
// and `CommQueueClass`). The shipped members are kept in the shipped
// order; the `virtual` specifiers are dropped and the shipped
// `unsigned long` counters are pinned to `uint32_t` (see the stub's width
// note).
#ifndef SEQCONN_H
#define SEQCONN_H

#include <stdint.h>

#include "seqconnstub.h"

class SequencedConnClass : public ConnectionClass
{
	public:
		SequencedConnClass (int numsend, int numrecieve, int maxlen,
			unsigned short magicnum, uint32_t retry_delta,
			uint32_t max_retries, uint32_t timeout);
		~SequencedConnClass ();

		void Init (void);

		int Send_Packet (void * buf, int buflen, int ack_req);
		int Receive_Packet (void * buf, int buflen);
		int Get_Packet (void * buf, int *buflen);

		CommQueueClass *Queue;

	protected:
		int Service_Send_Queue (void);
		int Service_Receive_Queue (void);

		uint32_t NumRecNoAck;
		uint32_t NumRecAck;
		uint32_t NumSendNoAck;
		uint32_t NumSendAck;
};

#endif
