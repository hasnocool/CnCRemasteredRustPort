// The closure `ipxgconn.cpp` (Tiberian Dawn) needs from the object model and
// IPX.
//
// `TIBERIANDAWN/IPXGCONN.CPP` includes `function.h`, the umbrella that pulls in
// the whole game. Measured with `tools/measure_units.py --defines shipped`:
// the unit is **141 own live lines**; its class set is `['IPXAddressClass',
// 'IPXConnClass', 'IPXGlobalConnClass']`. `IPXGlobalConnClass` is the module's
// own class; `IPXConnClass` is the base it chains to (translated from
// `TIBERIANDAWN/IPXCONN.CPP` in this directory), and `IPXAddressClass` is the
// address value type.
//
// The closure is spelled here, de-virtualised and inline, exactly as
// `ipxconn_td/ipxconnstub.h` spells the connection's:
//
//   * `IPXAddressClass` (`IPXADDR.CPP`) -- plain data, no virtuals. The four
//     members the module reaches are carried with their shipped bodies; the
//     header-only forms (`Set_Address(header)`, the comparison operators) are
//     not reached and are not carried.
//   * `CommHeaderType` and `CommBufferClass` (`CONNECT.H`, `COMBUF.CPP`) --
//     the packet header and the send/receive repository. This unit is the
//     first that reads the queues directly (`Queue_Send`, `Queue_Receive`,
//     `Get_Send`, `Get_Receive`, `Num_Send`, `Num_Receive`, `Send_Total`,
//     `UnQueue_Receive`), so the reached bodies are carried, with the shipped
//     bit-fields widened to `int` (the only values written are 0 and 1).
//   * `ConnectionClass` and `NonSequencedConnClass` (`CONNECT.CPP`,
//     `NOSEQCON.CPP`) -- the base chain, flattened to the reached constructor,
//     destructor, `Init`, and the staging buffer and queue the module reads.
//     The virtual dispatch is gone: `IPXConnClass` declares the members it
//     uses and `IPXGlobalConnClass` declares its own.
//   * `TcpipManagerClass`/`Winsock` (`TCPIP.CPP`) -- the four `Winsock`
//     members the module calls. The bodies are the stub ABI, so the C++ side
//     and the Rust translation read one connected/write state.
//   * the IPX runtime (`IPX.CPP`/`IPX95.CPP`), the shipped spellings over the
//     same stub ABI, and the `IPXERR_SOCKET_ERROR` value the module compares
//     the open result against.
//
// The shipped `long`s are pinned to `uint32_t`: Win32 `long` is 32 bits and the
// host's is 64.
#ifndef IPXGCONNSTUB_H
#define IPXGCONNSTUB_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define __stdcall
typedef int BOOL;
typedef int32_t cnc_long;

/* `IPX.H:38-42`. */
typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

/* `IPX.H:51-62`: the packet header. The module only passes pointers to it. */
typedef struct IPXHEADER {
	unsigned short CheckSum;
	unsigned short Length;
	unsigned char TransportControl;
	unsigned char PacketType;
	unsigned char DestNetworkNumber[4];
	unsigned char DestNetworkNode[6];
	unsigned short DestNetworkSocket;
	unsigned char SourceNetworkNumber[4];
	unsigned char SourceNetworkNode[6];
	unsigned short SourceNetworkSocket;
} IPXHeaderType;

/* `IPX.H:70-96`: the event control block. The module stores pointers only. */
typedef struct ECB {
	void *Link_Address;
	void (*Event_Service_Routine)(void);
	unsigned char InUse;
	unsigned char CompletionCode;
	unsigned short SocketNumber;
	unsigned short ConnectionID;
	unsigned short RestOfWorkspace;
	unsigned char DriverWorkspace[12];
	unsigned char ImmediateAddress[6];
	unsigned short PacketCount;
	struct {
		unsigned char Buffer[4];
	} Frags[1];
} ECBType;

/* `IPX.H:145`: the socket-already-open error the base retries through. */
#define IPXERR_SOCKET_ERROR 0x00ff

/* The stub ABI: the external world the module reaches. The Rust translation
** defines these; the C++ extraction calls the same symbols, so both halves of
** the differential harness read one state. */
#ifdef __cplusplus
extern "C" {
#endif
int cnc_ipxgconn_winsock_connected(void);
void cnc_ipxgconn_winsock_write(void *buffer, int length);
int cnc_ipxgconn_open_socket(int socket);
void cnc_ipxgconn_close_socket(int socket);
int cnc_ipxgconn_get_local_target(unsigned char *network, unsigned char *node,
                                  unsigned short socket,
                                  unsigned char *bridge);
int cnc_ipxgconn_send_packet(unsigned char *buf, unsigned char *packet,
                             int length, unsigned char *net,
                             unsigned char *node);
int cnc_ipxgconn_broadcast_packet(unsigned char *buf, int length);
int cnc_ipxgconn_start_listening(void);
void cnc_ipxgconn_shut_down(void);
#ifdef __cplusplus
}
#endif

/* `IPX.CPP`'s shipped spellings over the stub ABI. */
static inline int IPX_Open_Socket(unsigned short socket) {
	return cnc_ipxgconn_open_socket((int)socket);
}
static inline int IPX_Close_Socket(unsigned short socket) {
	cnc_ipxgconn_close_socket((int)socket);
	return (0);
}
static inline int IPX_Get_Local_Target(unsigned char *dest_network,
                                       unsigned char *dest_node,
                                       unsigned short dest_socket,
                                       unsigned char *bridge_address) {
	return cnc_ipxgconn_get_local_target(dest_network, dest_node, dest_socket,
	                                     bridge_address);
}

/* `IPX95.H`'s shipped spellings over the stub ABI. */
static inline BOOL IPX_Start_Listening95(void) {
	return cnc_ipxgconn_start_listening();
}
static inline void IPX_Shut_Down95(void) {
	cnc_ipxgconn_shut_down();
}
static inline int IPX_Send_Packet95(unsigned char *dest, unsigned char *buf,
                                    int length, unsigned char *net,
                                    unsigned char *node) {
	return cnc_ipxgconn_send_packet(dest, buf, length, net, node);
}
static inline int IPX_Broadcast_Packet95(unsigned char *buf, int length) {
	return cnc_ipxgconn_broadcast_packet(buf, length);
}

/* `CONNECT.H:206-217`: the packet header every connection prefixes. Win32
** `unsigned long` is 32 bits, so `PacketID` is `uint32_t` here. */
typedef struct {
	unsigned short MagicNumber;
	unsigned char Code;
	uint32_t PacketID;
} CommHeaderType;

/* `COMBUF.H:59-68`: one output queue entry. The shipped bit-fields are widened
** to `int`; the only values written are 0 and 1. */
typedef struct {
	int IsActive;
	int IsACK;
	uint32_t FirstTime;
	uint32_t LastTime;
	uint32_t SendCount;
	int BufLen;
	char *Buffer;
} SendQueueType;

/* `COMBUF.H:73-81`: one input queue entry. */
typedef struct {
	int IsActive;
	int IsRead;
	int IsACK;
	int BufLen;
	char *Buffer;
} ReceiveQueueType;

/* `IPXADDR.H`'s `IPXAddressClass`, with the shipped bodies this unit reaches
** (`IPXADDR.CPP`). Non-virtual: it has no virtual members in the first place. */
class IPXAddressClass
{
	public:
		IPXAddressClass(void) {
			NetworkNumber[0] = 0xff;
			NetworkNumber[1] = 0xff;
			NetworkNumber[2] = 0xff;
			NetworkNumber[3] = 0xff;
			NodeAddress[0] = 0xff;
			NodeAddress[1] = 0xff;
			NodeAddress[2] = 0xff;
			NodeAddress[3] = 0xff;
			NodeAddress[4] = 0xff;
			NodeAddress[5] = 0xff;
		}

		void Set_Address(NetNumType net, NetNodeType node) {
			memcpy(NetworkNumber, net, 4);
			memcpy(NodeAddress, node, 6);
		}

		void Get_Address(NetNumType net, NetNodeType node) {
			memcpy(net, NetworkNumber, 4);
			memcpy(node, NodeAddress, 6);
		}

		int Is_Broadcast(void) {
			return (NetworkNumber[0] == 0xff && NetworkNumber[1] == 0xff
			        && NetworkNumber[2] == 0xff && NetworkNumber[3] == 0xff
			        && NodeAddress[0] == 0xff && NodeAddress[1] == 0xff
			        && NodeAddress[2] == 0xff && NodeAddress[3] == 0xff
			        && NodeAddress[4] == 0xff && NodeAddress[5] == 0xff);
		}

	private:
		NetNumType NetworkNumber;
		NetNodeType NodeAddress;
};

/* `COMBUF.H`'s `CommBufferClass`, with the shipped bodies this unit reaches
** (`COMBUF.CPP`). The debug printers and response-time accounting are not
** reached and are not carried. */
class CommBufferClass
{
	public:
		CommBufferClass(int numsend, int numrecieve, int maxlen) {
			int i;

			MaxSend = numsend;
			MaxReceive = numrecieve;
			MaxPacketSize = maxlen;

			SendQueue = new SendQueueType[numsend];
			ReceiveQueue = new ReceiveQueueType[numrecieve];
			SendIndex = new int[numsend];
			ReceiveIndex = new int[numrecieve];

			for (i = 0; i < MaxSend; i++) {
				SendQueue[i].Buffer = new char[maxlen];
			}
			for (i = 0; i < MaxReceive; i++) {
				ReceiveQueue[i].Buffer = new char[maxlen];
			}

			Init();
		}

		~CommBufferClass() {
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

		void Init(void) {
			int i;

			SendTotal = 0;
			ReceiveTotal = 0;
			SendCount = 0;
			ReceiveCount = 0;

			for (i = 0; i < MaxSend; i++) {
				SendQueue[i].IsActive = 0;
				SendQueue[i].IsACK = 0;
				SendQueue[i].FirstTime = 0;
				SendQueue[i].LastTime = 0;
				SendQueue[i].SendCount = 0;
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
		}

		int Queue_Send(void *buf, int buflen) {
			int i;
			int index;

			if (SendCount == MaxSend)
				return (0);

			index = -1;
			for (i = 0; i < MaxSend; i++) {
				if (SendQueue[i].IsActive == 0) {
					index = i;
					break;
				}
			}

			SendQueue[index].IsActive = 1;
			SendQueue[index].IsACK = 0;
			SendQueue[index].FirstTime = 0;
			SendQueue[index].LastTime = 0;
			SendQueue[index].SendCount = 0;
			SendQueue[index].BufLen = buflen;
			memcpy(SendQueue[index].Buffer, buf, buflen);

			SendIndex[SendCount] = index;
			SendCount++;
			SendTotal++;

			return (1);
		}

		int UnQueue_Send(void *buf, int *buflen, int index) {
			int i;

			if (SendCount == 0 || SendQueue[SendIndex[index]].IsActive == 0)
				return (0);

			if (buf != NULL) {
				memcpy(buf, SendQueue[SendIndex[index]].Buffer,
				       SendQueue[SendIndex[index]].BufLen);
				(*buflen) = SendQueue[SendIndex[index]].BufLen;
			}

			SendQueue[SendIndex[index]].IsActive = 0;
			SendQueue[SendIndex[index]].IsACK = 0;
			SendQueue[SendIndex[index]].FirstTime = 0;
			SendQueue[SendIndex[index]].LastTime = 0;
			SendQueue[SendIndex[index]].SendCount = 0;
			SendQueue[SendIndex[index]].BufLen = 0;

			for (i = index; i < SendCount - 1; i++) {
				SendIndex[i] = SendIndex[i + 1];
			}
			SendIndex[SendCount - 1] = 0;
			SendCount--;

			return (1);
		}

		int Num_Send(void) { return (SendCount); }
		SendQueueType * Get_Send(int index) {
			if (SendQueue[SendIndex[index]].IsActive == 0) {
				return (NULL);
			}
			return (&SendQueue[SendIndex[index]]);
		}
		uint32_t Send_Total(void) { return (SendTotal); }

		int Queue_Receive(void *buf, int buflen) {
			int i;
			int index;

			if (ReceiveCount == MaxReceive)
				return (0);

			index = -1;
			for (i = 0; i < MaxReceive; i++) {
				if (ReceiveQueue[i].IsActive == 0) {
					index = i;
					break;
				}
			}

			ReceiveQueue[index].IsActive = 1;
			ReceiveQueue[index].IsRead = 0;
			ReceiveQueue[index].IsACK = 0;
			ReceiveQueue[index].BufLen = buflen;
			memcpy(ReceiveQueue[index].Buffer, buf, buflen);

			ReceiveIndex[ReceiveCount] = index;
			ReceiveCount++;
			ReceiveTotal++;

			return (1);
		}

		int UnQueue_Receive(void *buf, int *buflen, int index) {
			int i;

			if (ReceiveCount == 0 || ReceiveQueue[ReceiveIndex[index]].IsActive == 0)
				return (0);

			if (buf != NULL) {
				memcpy(buf, ReceiveQueue[ReceiveIndex[index]].Buffer,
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

			return (1);
		}

		int Num_Receive(void) { return (ReceiveCount); }
		ReceiveQueueType * Get_Receive(int index) {
			if (ReceiveQueue[ReceiveIndex[index]].IsActive == 0) {
				return (NULL);
			}
			return (&ReceiveQueue[ReceiveIndex[index]]);
		}
		uint32_t Receive_Total(void) { return (ReceiveTotal); }

	private:
		int MaxSend;
		int MaxReceive;
		int MaxPacketSize;
		SendQueueType *SendQueue;
		int SendCount;
		uint32_t SendTotal;
		int *SendIndex;
		ReceiveQueueType *ReceiveQueue;
		int ReceiveCount;
		uint32_t ReceiveTotal;
		int *ReceiveIndex;
};

/* `CONNECT.H`'s `ConnectionClass`, reduced to the reached staging buffer and
** header fields (`CONNECT.CPP:66-136`). The pure-virtual services and the
** clock are not reached by this unit's own lines. */
class ConnectionClass
{
	public:
		enum ConnectionEnum {
			PACKET_DATA_ACK,
			PACKET_DATA_NOACK,
			PACKET_ACK,
			PACKET_COUNT,
		};

		ConnectionClass(int maxlen, unsigned short magicnum,
		                uint32_t retry_delta, uint32_t max_retries,
		                uint32_t timeout) {
			MaxPacketLen = maxlen + sizeof(CommHeaderType);
			MagicNum = magicnum;
			RetryDelta = retry_delta;
			MaxRetries = max_retries;
			Timeout = timeout;
			PacketBuf = new char[MaxPacketLen];
		}

		~ConnectionClass() {
			delete [] PacketBuf;
		}

	protected:
		int MaxPacketLen;
		char *PacketBuf;
		unsigned short MagicNum;
		uint32_t RetryDelta;
		uint32_t MaxRetries;
		uint32_t Timeout;
};

/* `NOSEQCON.H`'s `NonSequencedConnClass`, reduced to the reached constructor,
** destructor, `Init`, and the queue the module reads (`NOSEQCON.CPP:75-150`).
** The shipped base derives from `ConnectionClass`; this extraction never
** dispatches through either, so the reached members are flattened into the one
** class the module names. */
class NonSequencedConnClass : public ConnectionClass
{
	public:
		NonSequencedConnClass(int numsend, int numrecieve, int maxlen,
		                      unsigned short magicnum, uint32_t retry_delta,
		                      uint32_t max_retries, uint32_t timeout) :
			ConnectionClass(maxlen, magicnum, retry_delta, max_retries, timeout) {
			Queue = new CommBufferClass(numsend, numrecieve, MaxPacketLen);
		}

		~NonSequencedConnClass() {
			delete Queue;
		}

		void Init(void) {
			NumRecNoAck = 0;
			NumRecAck = 0;
			NumSendNoAck = 0;
			NumSendAck = 0;
			LastSeqID = 0xffffffff;
			LastReadID = 0xffffffff;
			Queue->Init();
		}

		CommBufferClass *Queue;

	protected:
		uint32_t NumRecNoAck;
		uint32_t NumRecAck;
		uint32_t NumSendNoAck;
		uint32_t NumSendAck;
		uint32_t LastSeqID;
		uint32_t LastReadID;
};

/* `TCPIP.H`'s `TcpipManagerClass`, reduced to the two reached members. Their
** bodies are the stub ABI, so the harness's socket state is one value for both
** languages. */
class TcpipManagerClass
{
	public:
		int Get_Connected(void) {
			return cnc_ipxgconn_winsock_connected();
		}
		void Write(void *buffer, int length) {
			cnc_ipxgconn_winsock_write(buffer, length);
		}
};

/* `TCPIP.H:177`. Defined by the extraction's second TU (`ipxgconnstub.cpp`),
** which is the C++ side's recorder. */
extern TcpipManagerClass Winsock;

#endif
