// Differential test: the IPX-unavailable stub path from REDALERT/IPX95.CPP vs
// the cpp2rust translation.
//
// The Red Alert copy of the unit migrated as `cnc_ipx95` (from
// TIBERIANDAWN/IPX95.CPP). Measured under the shipped build's flags -- the WIN32
// verdict of plan todo 1: RedAlert.vcxproj:71 defines WIN32 on the command line,
// so the file's `#ifdef WIN32` opens -- the unit is 42 own live lines (0 umbrella
// stripped; the whole body is inside that guard). Its only external names are
// `BOOL` and `__stdcall` -- both spellings, not behaviour. So the closure is the
// two words the TD twin needed, and the module is its constant-returning stub
// path, compiled in.
//
// And it is a *complete* unit, not a slice. The shipped source defines exactly
// the ten `extern "C"` stubs that stand in for the Win95 IPX API,
// Load_IPX_Dll/Unload_IPX_Dll, the five `IPX_*` wrappers, and the global
// `bool WindowsNT = false;`; the file's own comment says what it is: "Stub in
// old IPX here ST - 12/20/2018". The dead `#if (0)` blocks name HINSTANCE, the
// IPX*Type typedefs and LoadLibrary -- they are dead, which is what keeps the
// closure two words.
//
// Both halves compile the same extraction, so what is compared is the module's
// own answers. **This is the unit whose whole behaviour is its constants**, and
// the constants are not uniform: the ten `*95` API stubs answer 0/false, while
// the five wrappers answer -1 on open and connection and 0 on close, broadcast
// and local target. A first reading would carry the stub's 0 into
// IPX_Open_Socket, which would make the game believe IPX was available; the
// Snapshot pins the two halves separately.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

// The shipped header is read with `private` public, as every harness in this
// tree does with the module it links.
#define private public
#include "ipx95.h"
#undef private

// `ipx95.h`'s live `#if (1)` block declares the ten API stubs. It declares
// neither the five wrappers nor (in a live block) the DLL lifetime pair, so the
// harness declares them here, which is what a caller of the shipped tree has to
// do.
bool Load_IPX_Dll(void);
void Unload_IPX_Dll(void);
int IPX_Open_Socket(unsigned short socket);
int IPX_Close_Socket(unsigned short socket);
int IPX_Get_Connection_Number(void);
int IPX_Broadcast_Packet(unsigned char *buf, int buflen);
int IPX_Get_Local_Target(unsigned char *dest_network, unsigned char *dest_node,
                         unsigned short dest_socket, unsigned char *bridge_address);

// C ABI of the Rust translation. The ten `extern "C"` API stubs keep the
// linkage the shipped `ipx95.h` declares them with, so the harness can call
// them either side.
extern "C" {
int  cnc_ipx95_ra_initialise();
int  cnc_ipx95_ra_get_outstanding_buffer95(uint8_t *buffer);
void cnc_ipx95_ra_shut_down95();
int  cnc_ipx95_ra_send_packet95(uint8_t *a, uint8_t *b, int c, uint8_t *d,
                               uint8_t *e);
int  cnc_ipx95_ra_broadcast_packet95(uint8_t *a, int b);
int  cnc_ipx95_ra_start_listening95();
int  cnc_ipx95_ra_open_socket95(int socket);
void cnc_ipx95_ra_close_socket95(int socket);
int  cnc_ipx95_ra_get_connection_number95();
int  cnc_ipx95_ra_get_local_target95(uint8_t *a, uint8_t *b, uint16_t c,
                                     uint8_t *d);

int  cnc_ipx95_ra_load_ipx_dll();
void cnc_ipx95_ra_unload_ipx_dll();
int  cnc_ipx95_ra_open_socket(uint16_t socket);
int  cnc_ipx95_ra_close_socket(uint16_t socket);
int  cnc_ipx95_ra_get_connection_number();
int  cnc_ipx95_ra_broadcast_packet(uint8_t *buf, int buflen);
int  cnc_ipx95_ra_get_local_target(uint8_t *dn, uint8_t *dnode, uint16_t ds,
                                   uint8_t *bridge);
int  cnc_ipx95_ra_windowsnt();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
		            what, index, c, r);
		failures++;
	}
}

/// Every recorded answer, in one shape, for whichever side produced it.
struct Snapshot {
	int initialise;       // `IPX_Initialise` -> 0
	int outstanding;      // `IPX_Get_Outstanding_Buffer95` -> 0
	int send;             // `IPX_Send_Packet95` -> 0
	int broadcast95;      // `IPX_Broadcast_Packet95` -> 0
	int start_listening;  // `IPX_Start_Listening95` -> 0
	int open95;           // `IPX_Open_Socket95` -> 0 (the API stub)
	int conn95;           // `IPX_Get_Connection_Number95` -> 0
	int local95;          // `IPX_Get_Local_Target95` -> 0
	int loaded;           // `Load_IPX_Dll` -> false
	int open;             // `IPX_Open_Socket` -> -1 (the wrapper)
	int close;            // `IPX_Close_Socket` -> 0
	int conn;             // `IPX_Get_Connection_Number` -> -1
	int broadcast;        // `IPX_Broadcast_Packet` -> 0
	int local;            // `IPX_Get_Local_Target` -> 0
	int windows_nt;       // `bool WindowsNT` -> false
	int buffers_intact;   // nothing the unit does writes through a caller buffer
};

Snapshot c_side() {
	std::vector<uint8_t> a(16, 0x11), b(16, 0x22);
	Snapshot s;
	std::memset(&s, 0, sizeof s);

	// The ten API stubs, in source order.
	s.initialise = IPX_Initialise();
	s.outstanding = IPX_Get_Outstanding_Buffer95(a.data());
	s.send = IPX_Send_Packet95(a.data(), b.data(), 16, a.data(), b.data());
	s.broadcast95 = IPX_Broadcast_Packet95(a.data(), 16);
	s.start_listening = IPX_Start_Listening95();
	s.open95 = IPX_Open_Socket95(0x0451);
	s.conn95 = IPX_Get_Connection_Number95();
	s.local95 = IPX_Get_Local_Target95(a.data(), a.data(), 0x0451, b.data());
	IPX_Shut_Down95();
	IPX_Close_Socket95(0x0451);

	// The DLL lifetime pair and the five wrappers.
	s.loaded = Load_IPX_Dll();
	Unload_IPX_Dll();
	s.open = IPX_Open_Socket(0x869C);
	s.close = IPX_Close_Socket(0x869C);
	s.conn = IPX_Get_Connection_Number();
	s.broadcast = IPX_Broadcast_Packet(a.data(), 16);
	s.local = IPX_Get_Local_Target(a.data(), a.data(), 0x0451, b.data());
	s.windows_nt = WindowsNT;

	s.buffers_intact = (a == std::vector<uint8_t>(16, 0x11) &&
	                    b == std::vector<uint8_t>(16, 0x22));
	return s;
}

Snapshot rust_side() {
	std::vector<uint8_t> a(16, 0x11), b(16, 0x22);
	Snapshot s;
	std::memset(&s, 0, sizeof s);

	s.initialise = cnc_ipx95_ra_initialise();
	s.outstanding = cnc_ipx95_ra_get_outstanding_buffer95(a.data());
	s.send = cnc_ipx95_ra_send_packet95(a.data(), b.data(), 16, a.data(), b.data());
	s.broadcast95 = cnc_ipx95_ra_broadcast_packet95(a.data(), 16);
	s.start_listening = cnc_ipx95_ra_start_listening95();
	s.open95 = cnc_ipx95_ra_open_socket95(0x0451);
	s.conn95 = cnc_ipx95_ra_get_connection_number95();
	s.local95 = cnc_ipx95_ra_get_local_target95(a.data(), a.data(), 0x0451, b.data());
	cnc_ipx95_ra_shut_down95();
	cnc_ipx95_ra_close_socket95(0x0451);

	s.loaded = cnc_ipx95_ra_load_ipx_dll();
	cnc_ipx95_ra_unload_ipx_dll();
	s.open = cnc_ipx95_ra_open_socket(0x869C);
	s.close = cnc_ipx95_ra_close_socket(0x869C);
	s.conn = cnc_ipx95_ra_get_connection_number();
	s.broadcast = cnc_ipx95_ra_broadcast_packet(a.data(), 16);
	s.local = cnc_ipx95_ra_get_local_target(a.data(), a.data(), 0x0451, b.data());
	s.windows_nt = cnc_ipx95_ra_windowsnt();

	s.buffers_intact = (a == std::vector<uint8_t>(16, 0x11) &&
	                    b == std::vector<uint8_t>(16, 0x22));
	return s;
}

/// Every field: the two sides agree, and each answers the shipped constant.
void compare(Snapshot c, Snapshot r, int &index) {
	struct Field { int c, r; long shipped; char const *what; };
	const Field fields[] = {
		{c.initialise,      r.initialise,      0, "IPX_Initialise answers 0"},
		{c.outstanding,     r.outstanding,     0, "IPX_Get_Outstanding_Buffer95 answers 0"},
		{c.send,            r.send,            0, "IPX_Send_Packet95 answers 0"},
		{c.broadcast95,     r.broadcast95,     0, "IPX_Broadcast_Packet95 answers 0"},
		{c.start_listening, r.start_listening, 0, "IPX_Start_Listening95 answers 0"},
		{c.open95,          r.open95,          0, "IPX_Open_Socket95 answers 0"},
		{c.conn95,          r.conn95,          0, "IPX_Get_Connection_Number95 answers 0"},
		{c.local95,         r.local95,         0, "IPX_Get_Local_Target95 answers 0"},
		{c.loaded,          r.loaded,          0, "Load_IPX_Dll answers false"},
		{c.open,            r.open,           -1, "IPX_Open_Socket answers -1"},
		{c.close,           r.close,           0, "IPX_Close_Socket answers 0"},
		{c.conn,            r.conn,           -1, "IPX_Get_Connection_Number answers -1"},
		{c.broadcast,       r.broadcast,       0, "IPX_Broadcast_Packet answers 0"},
		{c.local,           r.local,           0, "IPX_Get_Local_Target answers 0"},
		{c.windows_nt,      r.windows_nt,      0, "WindowsNT starts false"},
		{c.buffers_intact,  r.buffers_intact,  1, "no caller buffer is written"},
	};
	for (std::size_t i = 0; i < sizeof fields / sizeof fields[0]; i++) {
		check_eq((long)fields[i].c, (long)fields[i].r, fields[i].what, index++);
		check_eq((long)fields[i].c, fields[i].shipped,
		         "C++ answer is the shipped constant", index++);
		check_eq((long)fields[i].r, fields[i].shipped,
		         "Rust answer is the shipped constant", index++);
	}
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the whole constant surface, both sides\n");
	Snapshot cs = c_side();
	Snapshot rs = rust_side();
	compare(cs, rs, index);

	std::printf("==> the two halves disagree, as the shipped source does\n");
	// A first reading would expect the wrapper to answer what the API stub
	// answers. It does not: the stub path answers 0, the game's entry point
	// answers -1, and a caller branches on the difference.
	check_eq((long)cs.open95, 0, "the `*95` open stub answers 0", index++);
	check_eq((long)cs.open, -1, "while IPX_Open_Socket answers -1", index++);
	check((long)cs.open != (long)cs.open95,
	      "so the two open answers differ", index++);
	check_eq((long)cs.conn95, 0, "the `*95` connection stub answers 0", index++);
	check_eq((long)cs.conn, -1, "while IPX_Get_Connection_Number answers -1",
	         index++);
	check_eq((long)cs.close, 0,
	         "and close is the one place both halves answer 0", index++);

	std::printf("==> every socket number, both halves\n");
	{
		// The stubs ignore their argument, so any socket number gets the same
		// answer -- worth checking over a range rather than one value, because
		// it is the only claim these functions make.
		long mismatches = 0;
		long compared = 0;
		for (int socket = 0; socket < 0x10000; socket += 977) {
			compared++;
			if (IPX_Open_Socket(socket) != cnc_ipx95_ra_open_socket(socket) ||
			    IPX_Close_Socket(socket) != cnc_ipx95_ra_close_socket(socket) ||
			    IPX_Open_Socket95(socket) != cnc_ipx95_ra_open_socket95(socket)) {
				mismatches++;
			}
		}
		check_eq(mismatches, 0, "both agree on every socket number", index++);
		check_eq(compared, 68, "and it was 68 socket numbers", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
