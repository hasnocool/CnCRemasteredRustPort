#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `ipxmgr.cpp` (Tiberian Dawn) needs from the object model and IPX.
//
// `TIBERIANDAWN/IPXMGR.CPP` includes `function.h`, the umbrella that pulls in
// the whole game, then `ipxmgr.h`, `wwlib32.h`, and (non-WINSOCK_IPX,
// WIN32) `ipx95.h`/`tcpip.h`. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **558 own live
// lines**; its class set is `['ConnectionClass', 'IPXAddressClass',
// 'IPXConnClass', 'IPXGlobalConnClass', 'IPXManagerClass']`.
// `IPXManagerClass` is the module's own class; the other four are the
// dependency closure spelled here, de-virtualised and inline, exactly as
// `ipxconnstub.h`/`ipxgconnstub.h` spell theirs:
//
//   * `ConnManClass` (`CONNMGR.H`) -- the abstract base: only its
//     `CONNECTION_NONE` enumerator is reached, carried verbatim.
//   * `IPXAddressClass` (`IPXADDR.CPP`) -- the members the module reaches,
//     with shipped bodies: default ctor (broadcast), `Set_Address` both
//     forms, `Get_Address(net,node)`, `Is_Broadcast`, `operator==`.
//   * `CommHeaderType`/`SendQueueType`/`CommBufferClass`
//     (`CONNECT.H`/`COMBUF.H`) -- the packet header and queue vocabulary.
//     The queue's reached methods route to the stub ABI keyed by a
//     stub-only slot field assigned at construction; the shipped
//     bit-fields are widened to `unsigned int` (only 0/1 values flow).
//   * `ConnectionClass` (`CONNECT.H`) -- reduced to the reached fields
//     and the inline timing setters/`Magic_Num`, with shipped bodies.
//   * `IPXConnClass`/`IPXGlobalConnClass` (`IPXCONN.CPP`/`IPXGCONN.CPP`)
//     -- data fields carried inline (Address/ID/Name/Queue, ProductID/
//     Bridge*); every reached method routes to the stub ABI. Their own
//     modules are translated separately (`cnc_ipxconn`/`cnc_ipxgconn`);
//     here they are the external world, scripted by the harness.
//   * `TcpipManagerClass`/`Winsock` (`TCPIP.H`) -- `Get_Connected`/`Read`
//     over the stub ABI, as in `ipxconnstub.h`.
//   * the IPX runtime (`IPX.CPP` shipped `IPX_SPX_Installed`,
//     `IPX95.CPP`'s `IPX_Get_Connection_Number`) over the stub ABI.
//   * `Session` (`SESSION.H`): only `Session.Type` is read, compared
//     against `GAME_INTERNET` (4). Spelled as a macro over an ABI-backed
//     accessor so both languages read one scripted value.
//   * `Special.IsFromWChat` (`EXTERNS.H`): same macro treatment.
//   * mono output (`WWLIB32.H`/`MONOC.H`): `WWLIB32_H` is defined (the
//     shipped build includes wwlib32.h), `Mono_Set_Cursor` routes to the
//     ABI inline, and the variadic `Mono_Printf` is declared here and
//     defined in `ipxmgrstub.cpp` (the harness's second TU, not
//     translated), forwarding formatted text to the ABI.
//
// Documented trims: the DOS/DPMI bodies (`#ifndef WIN32` in Service and
// Alloc/Free_RealMode_Mem, the `#if (0)//PG` IPX95 poll in Service) stay
// in ipxmgr.cpp verbatim and are compiled out under the shipped WIN32
// define; `Get_RM_IPX_Address/Size` are declared in ipxmgr.h and never
// referenced live. Win32 `long` is pinned to `int32_t` (Handler).
#ifndef IPXMGRTDSTUB_H
#define IPXMGRTDSTUB_H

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

/* `IPX.H:41-42`. */
typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

/* `IPX.H:51-62`: the packet header. */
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

/* `IPX.H:70-96`: the event control block. */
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

/* `CONNECT.H:118-122`: the packet header prefixed to every packet.
** `PacketID`'s shipped `unsigned long` is pinned to 32 bits (Win32). */
typedef struct {
	unsigned short MagicNumber;
	unsigned char Code;
	uint32_t PacketID;
} CommHeaderType;

/* `COMBUF.H:58-68`: one output queue entry. Shipped 1-bit fields widened. */
typedef struct {
	unsigned int IsActive;
	unsigned int IsACK;
	cnc_ulong FirstTime;
	cnc_ulong LastTime;
	cnc_ulong SendCount;
	int BufLen;
	char *Buffer;
	int ExtraLen;
	char *ExtraBuffer;
} SendQueueType;

/* `SESSION.H:117-127`: `GAME_INTERNET` is the 5th enumerator (value 4). */
#define GAME_INTERNET 4

/* The stub ABI: the external world the module reaches. The Rust
** translation defines these; the C++ extraction calls the same symbols,
** so both halves of the differential harness read one scripted state. */
#ifdef __cplusplus
extern "C" {
#endif
int cnc_ipxmgr_td_ipx_spx_installed(void);
int cnc_ipxmgr_td_ipx_get_connection_number(void);
int cnc_ipxmgr_td_queue_slot_create(void);
void cnc_ipxmgr_td_conn_create_record(int slot, int id, const char *name,
                                   int has_address, int is_broadcast,
                                   unsigned short magic, int maxlen);
void cnc_ipxmgr_td_conn_init_record(int slot);
int cnc_ipxmgr_td_conn_send_packet(int slot, void *buf, int buflen, int ack_req);
int cnc_ipxmgr_td_conn_get_packet(int slot, void *buf, int *buflen);
int cnc_ipxmgr_td_conn_receive_packet(int slot, void *buf, int buflen);
int cnc_ipxmgr_td_conn_service(int slot);
int cnc_ipxmgr_td_global_send_packet(int slot, void *buf, int buflen,
                                  void *address, int ack_req);
int cnc_ipxmgr_td_global_receive_packet(int slot, void *buf, int buflen,
                                     void *address);
int cnc_ipxmgr_td_global_get_packet(int slot, void *buf, int *buflen,
                                 void *address, unsigned short *product_id);
void cnc_ipxmgr_td_global_set_bridge_record(int slot, unsigned char *bridge);
void cnc_ipxmgr_td_conn_configure_record(unsigned short socket, int conn_num,
                                      int handler, int packetlen,
                                      int ptrmask);
int cnc_ipxmgr_td_conn_start_listening(void);
int cnc_ipxmgr_td_conn_stop_listening(void);
int cnc_ipxmgr_td_queue_num_send(int slot);
int cnc_ipxmgr_td_queue_max_send(int slot);
int cnc_ipxmgr_td_queue_num_receive(int slot);
cnc_ulong cnc_ipxmgr_td_queue_avg_response_time(int slot);
void cnc_ipxmgr_td_queue_reset_response_time(int slot);
void cnc_ipxmgr_td_queue_configure_debug(int slot, int type_offset,
                                      int type_size, const char *first_name,
                                      int maxnames);
int cnc_ipxmgr_td_ipx_get_outstanding_buffer95(unsigned char *buf);
void cnc_ipxmgr_td_queue_mono_debug_print(int slot, int refresh);
void cnc_ipxmgr_td_queue_unqueue_send(int slot);
void *cnc_ipxmgr_td_queue_get_send(int slot, int index);
int cnc_ipxmgr_td_winsock_connected(void);
int cnc_ipxmgr_td_winsock_read(void *buf, int len);
int cnc_ipxmgr_td_game_to_play_abi(void);
int cnc_ipxmgr_td_special_from_wchat_abi(void);
void cnc_ipxmgr_td_mono_set_cursor(int x, int y);
int cnc_ipxmgr_td_mono_printf_text(const char *text);
#ifdef __cplusplus
}
#endif

/* `IPX.CPP`/`IPX95.CPP` shipped spellings over the stub ABI. */
static inline int IPX_SPX_Installed(void) {
	return cnc_ipxmgr_td_ipx_spx_installed();
}
static inline int IPX_Get_Connection_Number(void) {
	return cnc_ipxmgr_td_ipx_get_connection_number();
}
static inline int IPX_Get_Outstanding_Buffer95(unsigned char *buf) {
	return cnc_ipxmgr_td_ipx_get_outstanding_buffer95(buf);
}

/* `CONNMGR.H`'s `ConnManClass`, reduced to the reached enumerator. */
class ConnManClass
{
	public:
		enum IPXConnTag {
			CONNECTION_NONE = -1
		};
		ConnManClass(void) {}
		~ConnManClass(void) {}
};

/* `IPXADDR.H`'s `IPXAddressClass`, with the shipped bodies this unit
** reaches (`IPXADDR.CPP`). */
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

		void Set_Address(IPXHeaderType *header) {
			if (header) {
				memcpy(NetworkNumber, header->SourceNetworkNumber, 4);
				memcpy(NodeAddress, header->SourceNetworkNode, 6);
			} else {
				memset(NetworkNumber, 1, 4);
				memset(NodeAddress, 1, 6);
			}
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

		int operator==(IPXAddressClass &addr) {
			if ((NetworkNumber[0] == 0 && NetworkNumber[1] == 0 &&
			     NetworkNumber[2] == 0 && NetworkNumber[3] == 0) ||
			    (addr.NetworkNumber[0] == 0 && addr.NetworkNumber[1] == 0 &&
			     addr.NetworkNumber[2] == 0 && addr.NetworkNumber[3] == 0)) {
				return (memcmp(NodeAddress, addr.NodeAddress, 6) == 0) ? 1 : 0;
			} else {
				return (memcmp(NodeAddress, addr.NodeAddress, 6) == 0 &&
				        memcmp(NetworkNumber, addr.NetworkNumber, 4) == 0) ? 1 : 0;
			}
		}

	private:
		NetNumType NetworkNumber;
		NetNodeType NodeAddress;
};

/* `COMBUF.H`'s `CommBufferClass`, reduced to the reached methods, each
** routed to the stub ABI by construction slot. `ScriptSlot` is a
** stub-only field; the shipped queue arrays are not carried. */
class CommBufferClass
{
	public:
		CommBufferClass(int numsend, int numrecieve, int maxlen,
		                int extralen = 0) {
			(void)numsend;
			(void)numrecieve;
			(void)maxlen;
			(void)extralen;
			ScriptSlot = cnc_ipxmgr_td_queue_slot_create();
		}
		~CommBufferClass(void) {}

		int Num_Send(void) { return cnc_ipxmgr_td_queue_num_send(ScriptSlot); }
		int Max_Send(void) { return cnc_ipxmgr_td_queue_max_send(ScriptSlot); }
		int Num_Receive(void) { return cnc_ipxmgr_td_queue_num_receive(ScriptSlot); }
		cnc_ulong Avg_Response_Time(void) {
			return cnc_ipxmgr_td_queue_avg_response_time(ScriptSlot);
		}
		void Reset_Response_Time(void) {
			cnc_ipxmgr_td_queue_reset_response_time(ScriptSlot);
		}
		void Configure_Debug(int type_offset, int type_size, char **names,
		                     int maxnames) {
			cnc_ipxmgr_td_queue_configure_debug(ScriptSlot, type_offset, type_size,
			                                 names ? names[0] : (const char *)0,
			                                 maxnames);
		}
		void Mono_Debug_Print(int refresh) {
			cnc_ipxmgr_td_queue_mono_debug_print(ScriptSlot, refresh);
		}
		void UnQueue_Send(void *buf, int *buflen, int index) {
			(void)buf;
			(void)buflen;
			(void)index;
			cnc_ipxmgr_td_queue_unqueue_send(ScriptSlot);
		}
		SendQueueType *Get_Send(int index) {
			return (SendQueueType *)cnc_ipxmgr_td_queue_get_send(ScriptSlot, index);
		}

		int ScriptSlot;
};

/* `CONNECT.H`'s `ConnectionClass` enumerator, reached as
** `ConnectionClass::PACKET_DATA_ACK`. The class itself is flattened into
** `IPXConnClass` below (the cpp2rust inheritance shape the shipped
** `cnc_ipxgconn` translation uses), so only the enum is carried here. */
class ConnectionClass
{
	public:
		enum ConnectionEnum {
			PACKET_DATA_ACK,
			PACKET_DATA_NOACK,
			PACKET_ACK,
			PACKET_COUNT
		};
};

/* `IPXCONN.H`'s `IPXConnClass` over `CONNECT.H`'s `ConnectionClass`,
** flattened: the base's reached fields (Queue, MagicNum, timing) first,
** then the shipped IPXConn fields. Methods route to the stub ABI by
** queue slot; the timing setters and `Magic_Num` keep their shipped
** inline bodies. */
class IPXConnClass
{
	public:
		enum IPXConnTag {
			CONN_NAME_MAX = 40,
			CONNECTION_NONE = -1
		};

		IPXConnClass(int numsend, int numrecieve, int maxlen,
		             unsigned short magicnum, IPXAddressClass *address,
		             int id, char *name, int extralen = 0) {
			MagicNum = magicnum;
			RetryDelta = 2;
			MaxRetries = (cnc_ulong)-1;
			Timeout = 60;
			Queue = new CommBufferClass(numrecieve, numsend, maxlen, extralen);
			if (address)
				Address = (*address);
			ID = id;
			strcpy(Name, name);
			ConnSlot = Queue->ScriptSlot;
			cnc_ipxmgr_td_conn_create_record(ConnSlot, ID, Name,
			                              address ? 1 : 0,
			                              Address.Is_Broadcast(), MagicNum, maxlen);
		}
		~IPXConnClass(void) {
			delete Queue;
		}

		void Init(void) { cnc_ipxmgr_td_conn_init_record(ConnSlot); }

		int Send_Packet(void *buf, int buflen, int ack_req) {
			return cnc_ipxmgr_td_conn_send_packet(ConnSlot, buf, buflen, ack_req);
		}
		int Get_Packet(void *buf, int *buflen) {
			return cnc_ipxmgr_td_conn_get_packet(ConnSlot, buf, buflen);
		}
		int Receive_Packet(void *buf, int buflen) {
			return cnc_ipxmgr_td_conn_receive_packet(ConnSlot, buf, buflen);
		}
		int Service(void) { return cnc_ipxmgr_td_conn_service(ConnSlot); }

		unsigned short Magic_Num(void) { return (MagicNum); }
		void Set_Retry_Delta(cnc_ulong delta) { RetryDelta = delta; }
		void Set_Max_Retries(cnc_ulong retries) { MaxRetries = retries; }
		void Set_TimeOut(cnc_ulong t) { Timeout = t; }

		static void Configure(unsigned short socket, int conn_num,
		                      ECBType *listen_ecb, ECBType *send_ecb,
		                      IPXHeaderType *listen_header,
		                      IPXHeaderType *send_header, char *listen_buf,
		                      char *send_buf, int32_t handler_rm_ptr,
		                      int maxpacketlen) {
			int mask = 0;
			if (listen_ecb) mask |= 1;
			if (send_ecb) mask |= 2;
			if (listen_header) mask |= 4;
			if (send_header) mask |= 8;
			if (listen_buf) mask |= 16;
			if (send_buf) mask |= 32;
			cnc_ipxmgr_td_conn_configure_record(socket, conn_num,
			                                 (int)handler_rm_ptr, maxpacketlen, mask);
		}
		static int Start_Listening(void) {
			return cnc_ipxmgr_td_conn_start_listening();
		}
		static int Stop_Listening(void) {
			return cnc_ipxmgr_td_conn_stop_listening();
		}

		CommBufferClass *Queue;
		unsigned short MagicNum;
		cnc_ulong RetryDelta;
		cnc_ulong MaxRetries;
		cnc_ulong Timeout;

		IPXAddressClass Address;
		NetNodeType ImmediateAddress;
		int Immed_Set;
		int ID;
		char Name[CONN_NAME_MAX];
		int ConnSlot;
};

/* `IPXGCONN.H`'s global header and `IPXGlobalConnClass`, flattened the
** same way: IPXConn fields first, then the global's own. The ctor
** assigns `GLOBAL_MAGICNUM` exactly as the shipped chaining ctor does. */
typedef struct {
	CommHeaderType Header;
	unsigned short ProductID;
} GlobalHeaderType;

class IPXGlobalConnClass
{
	public:
		enum GlobalConnectionEnum {
			GLOBAL_MAGICNUM = 0x1235,
			COMMAND_AND_CONQUER = 0xaa01,
			COMMAND_AND_CONQUER0 = 0xaa00
		};

		IPXGlobalConnClass(int numsend, int numrecieve, int maxlen,
		                   unsigned short product_id) {
			MagicNum = GLOBAL_MAGICNUM;
			RetryDelta = 2;
			MaxRetries = (cnc_ulong)-1;
			Timeout = 60;
			Queue = new CommBufferClass(numrecieve, numsend,
			                            maxlen + (int)sizeof(GlobalHeaderType) - (int)sizeof(CommHeaderType),
			                            (int)sizeof(IPXAddressClass));
			ID = 0;
			strcpy(Name, "");
			ConnSlot = Queue->ScriptSlot;
			cnc_ipxmgr_td_conn_create_record(ConnSlot, ID, Name, 0,
			                              Address.Is_Broadcast(), MagicNum,
			                              maxlen + (int)sizeof(GlobalHeaderType) - (int)sizeof(CommHeaderType));
			ProductID = product_id;
			IsBridge = 0;
		}
		~IPXGlobalConnClass(void) {
			delete Queue;
		}

		int Send_Packet(void *buf, int buflen, IPXAddressClass *address,
		                int ack_req) {
			return cnc_ipxmgr_td_global_send_packet(ConnSlot, buf, buflen,
			                                     (void *)address, ack_req);
		}
		int Receive_Packet(void *buf, int buflen, IPXAddressClass *address) {
			return cnc_ipxmgr_td_global_receive_packet(ConnSlot, buf, buflen,
			                                        (void *)address);
		}
		int Get_Packet(void *buf, int *buflen, IPXAddressClass *address,
		               unsigned short *product_id) {
			return cnc_ipxmgr_td_global_get_packet(ConnSlot, buf, buflen,
			                                    (void *)address, product_id);
		}
		void Set_Bridge(NetNumType bridge) {
			memcpy(BridgeNet, bridge, 4);
			memset(BridgeNode, 0xff, 6);
			IsBridge = 1;
			cnc_ipxmgr_td_global_set_bridge_record(ConnSlot, BridgeNet);
		}
		unsigned short Magic_Num(void) { return (MagicNum); }
		void Set_Retry_Delta(cnc_ulong delta) { RetryDelta = delta; }
		void Set_Max_Retries(cnc_ulong retries) { MaxRetries = retries; }
		void Set_TimeOut(cnc_ulong t) { Timeout = t; }
		void Init(void) { cnc_ipxmgr_td_conn_init_record(ConnSlot); }
		int Service(void) { return cnc_ipxmgr_td_conn_service(ConnSlot); }

		CommBufferClass *Queue;
		unsigned short MagicNum;
		cnc_ulong RetryDelta;
		cnc_ulong MaxRetries;
		cnc_ulong Timeout;

		IPXAddressClass Address;
		NetNodeType ImmediateAddress;
		int Immed_Set;
		int ID;
		char Name[40];
		int ConnSlot;

		unsigned short ProductID;
		NetNumType BridgeNet;
		NetNodeType BridgeNode;
		int IsBridge;
};

/* `TCPIP.H`'s `TcpipManagerClass`, reduced to the two reached members. */
class TcpipManagerClass
{
	public:
		int Get_Connected(void) { return cnc_ipxmgr_td_winsock_connected(); }
		int Read(void *buffer, int buffer_len) {
			return cnc_ipxmgr_td_winsock_read(buffer, buffer_len);
		}
};

/* `TCPIP.H:177`. Defined by the extraction's second TU. */
extern TcpipManagerClass Winsock;

/* `EXTERNS.H:216`'s `GameToPlay` (`SESSION.H` GameType): read compared
** against `GAME_INTERNET` (4). Macro over an ABI-backed accessor. */
static inline int &cnc_ipxmgr_td_game_to_play_obj(void) {
	static int game_to_play;
	game_to_play = cnc_ipxmgr_td_game_to_play_abi();
	return game_to_play;
}
#define GameToPlay (cnc_ipxmgr_td_game_to_play_obj())

/* `EXTERNS.H`'s `Special`: only `.IsFromWChat` is read by this unit. */
class SpecialStub
{
	public:
		int IsFromWChat;
};
static inline SpecialStub &cnc_ipxmgr_td_special_obj(void) {
	static SpecialStub special;
	special.IsFromWChat = cnc_ipxmgr_td_special_from_wchat_abi();
	return special;
}
#define Special (cnc_ipxmgr_td_special_obj())

/* Mono output (`WWLIB32.H` defines `WWLIB32_H`; `MONOC.H` decls). */
#define WWLIB32_H 1
static inline void Mono_Set_Cursor(int x, int y) {
	cnc_ipxmgr_td_mono_set_cursor(x, y);
}
extern "C" int Mono_Printf(const char *fmt, ...);

#endif
