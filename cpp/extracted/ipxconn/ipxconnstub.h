// The closure `ipxconn.cpp` (Red Alert) needs from the object model and IPX.
//
// `REDALERT/IPXCONN.CPP` includes `function.h`, the umbrella that pulls in the
// whole game, then `ipx95.h` and `tcpip.h`. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **175 own live
// lines**; its class set is `['ConnectionClass', 'IPXAddressClass',
// 'IPXConnClass']`. `IPXConnClass` is the module's own class; the other two are
// the base connection and the address value type, and neither's logic is this
// unit's.
//
// The closure is spelled here, de-virtualised and inline, exactly as
// `bfiostub.h`/`noseqconstub.h` spell theirs:
//
//   * `IPXAddressClass` (`IPXADDR.CPP`) -- plain data, no virtuals. The four
//     members the module reaches are carried with their shipped bodies; the
//     header-only forms (`Set_Address(header)`, the comparison operators) are
//     not reached and are not carried.
//   * `ConnectionClass` (`CONNECT.CPP`) -- the base. Only the constructor and
//     `Init` are reached, and no live line reads the base's staging buffer, so
//     the constructor stores nothing and does not allocate; the class exists to
//     keep the module's base-initialiser and its qualified `Init` call spelled
//     as shipped.
//   * `TcpipManagerClass`/`Winsock` (`TCPIP.CPP`) -- the four `Winsock`
//     members the module calls. The bodies are the stub ABI, so the C++ side
//     and the Rust translation read one connected/write state.
//   * the IPX runtime (`IPX.CPP`/`IPX95.CPP`), the shipped spellings over the
//     same stub ABI, and the `IPXERR_SOCKET_ERROR` value the module compares
//     the open result against.
//   * `WWDebugString` (`EXTERNS.H:450`), reached by the one diagnostic in
//     `Open_Socket`.
//
// The two shipped `long`s (`Handler`, `handler_rm_ptr`) are pinned to
// `int32_t`: Win32 `long` is 32 bits and the host's is 64.
#ifndef IPXCONNSTUB_H
#define IPXCONNSTUB_H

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

/* `IPX.H:145`: the socket-already-open error the module retries through. */
#define IPXERR_SOCKET_ERROR 0x00ff

/* The stub ABI: the external world the module reaches. The Rust translation
** defines these; the C++ extraction calls the same symbols, so both halves of
** the differential harness read one state. */
#ifdef __cplusplus
extern "C" {
#endif
int cnc_ipxconn_winsock_connected(void);
void cnc_ipxconn_winsock_write(void *buffer, int length);
int cnc_ipxconn_open_socket(int socket);
void cnc_ipxconn_close_socket(int socket);
int cnc_ipxconn_get_local_target(unsigned char *network, unsigned char *node,
                                 unsigned short socket,
                                 unsigned char *bridge);
int cnc_ipxconn_send_packet(unsigned char *buf, unsigned char *packet,
                            int length, unsigned char *net,
                            unsigned char *node);
int cnc_ipxconn_broadcast_packet(unsigned char *buf, int length);
int cnc_ipxconn_start_listening(void);
void cnc_ipxconn_shut_down(void);
void cnc_ipxconn_debug_string(char const *message);
#ifdef __cplusplus
}
#endif

/* `IPX.CPP`'s shipped spellings over the stub ABI. */
static inline int IPX_Open_Socket(unsigned short socket) {
	return cnc_ipxconn_open_socket((int)socket);
}
static inline int IPX_Close_Socket(unsigned short socket) {
	cnc_ipxconn_close_socket((int)socket);
	return (0);
}
static inline int IPX_Get_Local_Target(unsigned char *dest_network,
                                       unsigned char *dest_node,
                                       unsigned short dest_socket,
                                       unsigned char *bridge_address) {
	return cnc_ipxconn_get_local_target(dest_network, dest_node, dest_socket,
	                                    bridge_address);
}

/* `IPX95.H`'s shipped spellings over the stub ABI. */
static inline BOOL IPX_Start_Listening95(void) {
	return cnc_ipxconn_start_listening();
}
static inline void IPX_Shut_Down95(void) {
	cnc_ipxconn_shut_down();
}
static inline int IPX_Send_Packet95(unsigned char *dest, unsigned char *buf,
                                    int length, unsigned char *net,
                                    unsigned char *node) {
	return cnc_ipxconn_send_packet(dest, buf, length, net, node);
}
static inline int IPX_Broadcast_Packet95(unsigned char *buf, int length) {
	return cnc_ipxconn_broadcast_packet(buf, length);
}

/* `EXTERNS.H:450`. */
static inline void WWDebugString(char const *message) {
	cnc_ipxconn_debug_string(message);
}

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

/* `CONNECT.H`'s `ConnectionClass`, reduced to the reached members. The
** constructor and `Init` are the only members the module calls; no live line
** reads the base's staging buffer, so the shipped `new char[MaxPacketLen]` is
** not carried (documented in the crate docs). */
class ConnectionClass
{
	public:
		ConnectionClass(int numsend, int numrecieve, int maxlen,
		                unsigned short magicnum, uint32_t retry_delta,
		                uint32_t max_retries, uint32_t timeout,
		                int extralen = 0) {
			(void)numsend;
			(void)numrecieve;
			(void)maxlen;
			(void)magicnum;
			(void)retry_delta;
			(void)max_retries;
			(void)timeout;
			(void)extralen;
		}
		~ConnectionClass(void) {}

		void Init(void) {}
};

/* `TCPIP.H`'s `TcpipManagerClass`, reduced to the two reached members. Their
** bodies are the stub ABI, so the harness's socket state is one value for both
** languages. */
class TcpipManagerClass
{
	public:
		int Get_Connected(void) {
			return cnc_ipxconn_winsock_connected();
		}
		void Write(void *buffer, int length) {
			cnc_ipxconn_winsock_write(buffer, length);
		}
};

/* `TCPIP.H:177`. Defined by the extraction's second TU (`ipxconnstub.cpp`),
** which is the C++ side's recorder. */
extern TcpipManagerClass Winsock;

#endif
