// The closure `ipxgconn.cpp` (Red Alert) needs from the object model and IPX.
//
// `REDALERT/IPXGCONN.CPP` includes `function.h`, the umbrella that pulls in
// the whole game. Measured with `tools/measure_units.py --defines shipped`:
// the unit is **175 own live lines**; its class set is `['IPXAddressClass',
// 'IPXConnClass', 'IPXGlobalConnClass']`. `IPXGlobalConnClass` is the module's
// own class; `IPXConnClass` is the base it chains to (translated from
// `REDALERT/IPXCONN.CPP` in this directory), and `IPXAddressClass` is the
// address value type.
//
// The closure is spelled here, de-virtualised and inline, exactly as the
// Tiberian Dawn extraction spells its own:
//
//   * `IPXAddressClass` (`IPXADDR.CPP`) -- plain data, no virtuals. The
//     members the module reaches are carried with their shipped bodies: the
//     default constructor, `Set_Address`/`Get_Address`, `Is_Broadcast`, and
//     `operator==` (Red Alert's resend check compares addresses). The
//     header-form overloads are not reached and are not carried.
//   * `CommHeaderType` and `CommBufferClass` (`CONNECT.H`, `COMBUF.CPP`) --
//     the packet header and the send/receive repository, including the
//     optional extra-data buffer Red Alert's global connection stores the
//     sender's address in. The shipped bit-fields are widened to `int` (the
//     only values written are 0 and 1); the response-time and debug
//     accounting are not reached and are not carried.
//   * `ConnectionClass` (`CONNECT.CPP`) -- the base, reduced to the reached
//     constructor, destructor, `Init`, and the staging buffer and queue the
//     module reads. Red Alert's `IPXConnClass` derives from it directly (no
//     `NonSequencedConnClass`), and the virtual dispatch is gone.
//   * `TcpipManagerClass`/`Winsock` (`TCPIP.CPP`) -- the two `Winsock`
//     members the module calls. Their bodies are the stub ABI, so the C++
//     side and the Rust translation read one connected/write state.
//   * the IPX runtime (`IPX.CPP`/`IPX95.CPP`), the shipped spellings over the
//     same stub ABI, and the `IPXERR_SOCKET_ERROR` value the base compares
//     the open result against.
//
// The shipped `long`s are pinned to 32 bits: Win32 `long` is 32 bits and the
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

/* `WWDEBUG.CPP`'s debug print. The base's socket-already-open branch calls it;
** the harness records nothing, so the extraction carries a no-op. */
static inline void WWDebugString(char const *message) {
	(void)message;
}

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
	int ExtraLen;
	char *ExtraBuffer;
} SendQueueType;

/* `COMBUF.H:73-81`: one input queue entry. */
typedef struct {
	int IsActive;
	int IsRead;
	int IsACK;
	int BufLen;
	char *Buffer;
	int ExtraLen;
	char *ExtraBuffer;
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

		int operator == (IPXAddressClass & addr) {
			if ((NetworkNumber[0] == 0 && NetworkNumber[1] == 0
			     && NetworkNumber[2] == 0 && NetworkNumber[3] == 0)
			    || (addr.NetworkNumber[0] == 0 && addr.NetworkNumber[1] == 0
			        && addr.NetworkNumber[2] == 0 && addr.NetworkNumber[3] == 0)) {
				return (memcmp(NodeAddress, addr.NodeAddress, 6) == 0);
			}
			return (memcmp(NodeAddress, addr.NodeAddress, 6) == 0
			        && memcmp(NetworkNumber, addr.NetworkNumber, 4) == 0);
		}

	private:
		NetNumType NetworkNumber;
		NetNodeType NodeAddress;
};

/* `COMBUF.H`'s `CommBufferClass`, with the shipped bodies this unit reaches
** (`COMBUF.CPP`). Red Alert stores the sender's address in the extra-data
** buffer, so `Queue_Send`/`Queue_Receive` and `UnQueue_*` carry it. */
class CommBufferClass
{
	public:
		CommBufferClass(int numsend, int numrecieve, int maxlen,
		                int extralen = 0) {
			int i;

			MaxSend = numsend;
			MaxReceive = numrecieve;
			MaxPacketSize = maxlen;
			MaxExtraSize = extralen;

			SendQueue = new SendQueueType[numsend];
			ReceiveQueue = new ReceiveQueueType[numrecieve];
			SendIndex = new int[numsend];
			ReceiveIndex = new int[numrecieve];

			for (i = 0; i < MaxSend; i++) {
				SendQueue[i].Buffer = new char[maxlen];
				SendQueue[i].ExtraBuffer = (MaxExtraSize > 0)
					? new char[MaxExtraSize] : NULL;
			}
			for (i = 0; i < MaxReceive; i++) {
				ReceiveQueue[i].Buffer = new char[maxlen];
				ReceiveQueue[i].ExtraBuffer = (MaxExtraSize > 0)
					? new char[MaxExtraSize] : NULL;
			}

			Init();
		}

		~CommBufferClass() {
			int i;

			for (i = 0; i < MaxSend; i++) {
				delete [] SendQueue[i].Buffer;
				if (SendQueue[i].ExtraBuffer) {
					delete [] SendQueue[i].ExtraBuffer;
				}
			}
			for (i = 0; i < MaxReceive; i++) {
				delete [] ReceiveQueue[i].Buffer;
				if (ReceiveQueue[i].ExtraBuffer) {
					delete [] ReceiveQueue[i].ExtraBuffer;
				}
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
				SendQueue[i].ExtraLen = 0;
				SendIndex[i] = 0;
			}

			for (i = 0; i < MaxReceive; i++) {
				ReceiveQueue[i].IsActive = 0;
				ReceiveQueue[i].IsRead = 0;
				ReceiveQueue[i].IsACK = 0;
				ReceiveQueue[i].BufLen = 0;
				ReceiveQueue[i].ExtraLen = 0;
				ReceiveIndex[i] = 0;
			}
		}

		int Queue_Send(void *buf, int buflen, void *extrabuf = NULL,
		               int extralen = 0) {
			int i;
			int index;

			if (SendCount == MaxSend || buflen > MaxPacketSize)
				return (0);

			index = -1;
			for (i = 0; i < MaxSend; i++) {
				if (SendQueue[i].IsActive == 0) {
					index = i;
					break;
				}
			}
			if (index == -1)
				return (0);

			SendQueue[index].IsActive = 1;
			SendQueue[index].IsACK = 0;
			SendQueue[index].FirstTime = 0;
			SendQueue[index].LastTime = 0;
			SendQueue[index].SendCount = 0;
			SendQueue[index].BufLen = buflen;
			memcpy(SendQueue[index].Buffer, buf, buflen);

			if (extrabuf != NULL && extralen > 0 && extralen <= MaxExtraSize) {
				memcpy(SendQueue[index].ExtraBuffer, extrabuf, extralen);
				SendQueue[index].ExtraLen = extralen;
			}
			else {
				SendQueue[index].ExtraLen = 0;
			}

			SendIndex[SendCount] = index;
			SendCount++;
			SendTotal++;

			return (1);
		}

		int UnQueue_Send(void *buf, int *buflen, int index,
		                 void *extrabuf = NULL, int *extralen = NULL) {
			int i;

			if (SendCount == 0 || SendQueue[SendIndex[index]].IsActive == 0)
				return (0);

			if (buf != NULL) {
				memcpy(buf, SendQueue[SendIndex[index]].Buffer,
				       SendQueue[SendIndex[index]].BufLen);
				(*buflen) = SendQueue[SendIndex[index]].BufLen;
			}

			if (extrabuf != NULL && extralen != NULL) {
				memcpy(extrabuf, SendQueue[SendIndex[index]].ExtraBuffer,
				       SendQueue[SendIndex[index]].ExtraLen);
				(*extralen) = SendQueue[SendIndex[index]].ExtraLen;
			}

			SendQueue[SendIndex[index]].IsActive = 0;
			SendQueue[SendIndex[index]].IsACK = 0;
			SendQueue[SendIndex[index]].FirstTime = 0;
			SendQueue[SendIndex[index]].LastTime = 0;
			SendQueue[SendIndex[index]].SendCount = 0;
			SendQueue[SendIndex[index]].BufLen = 0;
			SendQueue[SendIndex[index]].ExtraLen = 0;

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

		int Queue_Receive(void *buf, int buflen, void *extrabuf = NULL,
		                  int extralen = 0) {
			int i;
			int index;

			if (ReceiveCount == MaxReceive || buflen > MaxPacketSize)
				return (0);

			index = -1;
			for (i = 0; i < MaxReceive; i++) {
				if (ReceiveQueue[i].IsActive == 0) {
					index = i;
					break;
				}
			}
			if (index == -1)
				return (0);

			ReceiveQueue[index].IsActive = 1;
			ReceiveQueue[index].IsRead = 0;
			ReceiveQueue[index].IsACK = 0;
			ReceiveQueue[index].BufLen = buflen;
			memcpy(ReceiveQueue[index].Buffer, buf, buflen);

			if (extrabuf != NULL && extralen > 0 && extralen <= MaxExtraSize) {
				memcpy(ReceiveQueue[index].ExtraBuffer, extrabuf, extralen);
				ReceiveQueue[index].ExtraLen = extralen;
			}
			else {
				ReceiveQueue[index].ExtraLen = 0;
			}

			ReceiveIndex[ReceiveCount] = index;
			ReceiveCount++;
			ReceiveTotal++;

			return (1);
		}

		int UnQueue_Receive(void *buf, int *buflen, int index,
		                    void *extrabuf = NULL, int *extralen = NULL) {
			int i;

			if (ReceiveCount == 0 || ReceiveQueue[ReceiveIndex[index]].IsActive == 0)
				return (0);

			if (buf != NULL) {
				memcpy(buf, ReceiveQueue[ReceiveIndex[index]].Buffer,
				       ReceiveQueue[ReceiveIndex[index]].BufLen);
				(*buflen) = ReceiveQueue[ReceiveIndex[index]].BufLen;
			}

			if (extrabuf != NULL && extralen != NULL) {
				memcpy(extrabuf, ReceiveQueue[ReceiveIndex[index]].ExtraBuffer,
				       ReceiveQueue[ReceiveIndex[index]].ExtraLen);
				(*extralen) = ReceiveQueue[ReceiveIndex[index]].ExtraLen;
			}

			ReceiveQueue[ReceiveIndex[index]].IsActive = 0;
			ReceiveQueue[ReceiveIndex[index]].IsRead = 0;
			ReceiveQueue[ReceiveIndex[index]].IsACK = 0;
			ReceiveQueue[ReceiveIndex[index]].BufLen = 0;
			ReceiveQueue[ReceiveIndex[index]].ExtraLen = 0;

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
		int MaxExtraSize;
		SendQueueType *SendQueue;
		int SendCount;
		uint32_t SendTotal;
		int *SendIndex;
		ReceiveQueueType *ReceiveQueue;
		int ReceiveCount;
		uint32_t ReceiveTotal;
		int *ReceiveIndex;
};

/* `CONNECT.H`'s `ConnectionClass`, reduced to the reached staging buffer,
** queue, and counters (`CONNECT.CPP:92-176`). The pure-virtual services and
** the clock are not reached by this unit's own lines. Red Alert's
** `IPXConnClass` derives from this class directly. */
class ConnectionClass
{
	public:
		enum ConnectionEnum {
			PACKET_DATA_ACK,
			PACKET_DATA_NOACK,
			PACKET_ACK,
			PACKET_COUNT,
		};

		ConnectionClass(int numsend, int numrecieve, int maxlen,
		                unsigned short magicnum, uint32_t retry_delta,
		                uint32_t max_retries, uint32_t timeout,
		                int extralen = 0) {
			MaxPacketLen = maxlen + sizeof(CommHeaderType);
			MagicNum = magicnum;
			RetryDelta = retry_delta;
			MaxRetries = max_retries;
			Timeout = timeout;
			PacketBuf = new char[MaxPacketLen];
			Queue = new CommBufferClass(numsend, numrecieve, MaxPacketLen,
			                            extralen);
		}

		~ConnectionClass() {
			delete [] PacketBuf;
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
		int MaxPacketLen;
		char *PacketBuf;
		unsigned short MagicNum;
		uint32_t RetryDelta;
		uint32_t MaxRetries;
		uint32_t Timeout;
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
