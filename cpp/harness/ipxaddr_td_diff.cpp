// Differential test: the shipped `TIBERIANDAWN/IPXADDR.CPP` against the cpp2rust
// translation of the same source.
//
// `IPXAddressClass` is plain data -- two byte arrays, no virtual function, no
// global -- so the two sides are compared byte for byte. Every operation the
// unit defines is driven on both sides and checked:
//
//   * the default constructor (the broadcast address, ten bytes 0xff);
//   * `IPXAddressClass(net, node)` and `IPXAddressClass(header*)`;
//   * both `Set_Address` overloads, including the null-header branch
//     (`memset(..., 1, ...)`);
//   * both `Get_Address` overloads, including the header's Dest fields;
//   * `Is_Broadcast` over broadcast, zero, and one-byte-off addresses;
//   * all six comparison operators, including the "node only when a network
//     number is zero" rule and the ten-byte `memcmp` order.
//
// The C++ side is `cpp/extracted/ipxaddr_td/ipxaddr.cpp` over `ipxaddrstub.h`'s
// `IPX.H` vocabulary -- the exact closure the measurement found.
#include "ipxaddr.h"

#include <cstdio>
#include <cstring>

extern "C" {
	void cnc_ipxaddr_td_default(void *out);
	void cnc_ipxaddr_td_from_network_node(void *out, unsigned char const *net,
		unsigned char const *node);
	void cnc_ipxaddr_td_from_header(void *out, void *header);
	void cnc_ipxaddr_td_set_network_node(void *self, unsigned char const *net,
		unsigned char const *node);
	void cnc_ipxaddr_td_set_header(void *self, void *header);
	void cnc_ipxaddr_td_get_network_node(void *self, unsigned char *net,
		unsigned char *node);
	void cnc_ipxaddr_td_get_header(void *self, void *header);
	int cnc_ipxaddr_td_is_broadcast(void *self);
	int cnc_ipxaddr_td_eq(void *self, void *other);
	int cnc_ipxaddr_td_ne(void *self, void *other);
	int cnc_ipxaddr_td_gt(void *self, void *other);
	int cnc_ipxaddr_td_lt(void *self, void *other);
	int cnc_ipxaddr_td_ge(void *self, void *other);
	int cnc_ipxaddr_td_le(void *self, void *other);
	void cnc_ipxaddr_td_bytes(void const *self, unsigned char *out);
}

static int Checks = 0;
static int Failures = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL %s: %s C++=%lld Rust=%lld\n",
			CurrentStep, field, cpp_value, rust_value);
	}
}

static void CheckBytes(const char *what, void const *cpp, void const *rust,
	long size)
{
	Checks++;
	if (std::memcmp(cpp, rust, size) != 0) {
		Failures++;
		std::printf("FAIL %s: bytes differ\n", what);
	}
}

static void FillHeader(IPXHeaderType &h, unsigned char net,
	unsigned char node_base)
{
	std::memset(&h, 0, sizeof(h));
	h.CheckSum = 0x1234;
	h.Length = 30;
	h.TransportControl = 1;
	h.PacketType = 4;
	for (int i = 0; i < 4; i++) {
		h.DestNetworkNumber[i] = (unsigned char)(0xd0 + i);
		h.SourceNetworkNumber[i] = (unsigned char)(net + i);
	}
	for (int i = 0; i < 6; i++) {
		h.DestNetworkNode[i] = (unsigned char)(0xe0 + i);
		h.SourceNetworkNode[i] = (unsigned char)(node_base + i);
	}
	h.DestNetworkSocket = 0x0666;
	h.SourceNetworkSocket = 0x1234;
}

int main(void)
{
	static_assert(sizeof(IPXAddressClass) == 10, "the address is ten bytes");

	// The default constructor: the shipped body fills all ten bytes 0xff.
	{
		CurrentStep = "default constructor";
		IPXAddressClass cpp;
		unsigned char rust[16];
		std::memset(rust, 0x5a, sizeof(rust));
		cnc_ipxaddr_td_default(rust);
		CheckBytes("default address", &cpp, rust, 10);
		unsigned char via_api[10];
		cnc_ipxaddr_td_bytes(rust, via_api);
		CheckBytes("default address via Get_Address", &cpp, via_api, 10);
		Check("Is_Broadcast(default)", cpp.Is_Broadcast(),
			cnc_ipxaddr_td_is_broadcast(rust));
	}

	// Constructor from network/node.
	unsigned char net1[4] = {1, 2, 3, 4};
	unsigned char node1[6] = {5, 6, 7, 8, 9, 10};
	{
		CurrentStep = "ctor(net, node)";
		IPXAddressClass cpp(net1, node1);
		unsigned char rust[16];
		std::memset(rust, 0x5a, sizeof(rust));
		cnc_ipxaddr_td_from_network_node(rust, net1, node1);
		CheckBytes("ctor(net, node)", &cpp, rust, 10);
		Check("Is_Broadcast(real address)", cpp.Is_Broadcast(),
			cnc_ipxaddr_td_is_broadcast(rust));
	}

	// Constructor from a header: the Source fields.
	{
		CurrentStep = "ctor(header)";
		IPXHeaderType h;
		FillHeader(h, 0x30, 0x40);
		IPXAddressClass cpp(&h);
		unsigned char rust[16];
		std::memset(rust, 0x5a, sizeof(rust));
		cnc_ipxaddr_td_from_header(rust, &h);
		CheckBytes("ctor(header) is Source", &cpp, rust, 10);
	}

	// Set_Address(net, node) over an existing address.
	{
		CurrentStep = "Set_Address(net, node)";
		IPXAddressClass cpp(net1, node1);
		unsigned char rust[16];
		cnc_ipxaddr_td_from_network_node(rust, net1, node1);
		unsigned char net2[4] = {0xaa, 0xbb, 0xcc, 0xdd};
		unsigned char node2[6] = {0x11, 0x22, 0x33, 0x44, 0x55, 0x66};
		cpp.Set_Address(net2, node2);
		cnc_ipxaddr_td_set_network_node(rust, net2, node2);
		CheckBytes("Set_Address(net, node)", &cpp, rust, 10);
	}

	// Set_Address(header*) and the null-header branch.
	{
		CurrentStep = "Set_Address(header)";
		IPXHeaderType h;
		FillHeader(h, 0x70, 0x80);
		IPXAddressClass cpp(net1, node1);
		unsigned char rust[16];
		cnc_ipxaddr_td_from_network_node(rust, net1, node1);
		cpp.Set_Address(&h);
		cnc_ipxaddr_td_set_header(rust, &h);
		CheckBytes("Set_Address(header)", &cpp, rust, 10);

		CurrentStep = "Set_Address(NULL)";
		cpp.Set_Address((IPXHeaderType *)0);
		cnc_ipxaddr_td_set_header(rust, 0);
		CheckBytes("Set_Address(NULL) is memset(1)", &cpp, rust, 10);
		Check("Is_Broadcast(NULL header)", cpp.Is_Broadcast(),
			cnc_ipxaddr_td_is_broadcast(rust));
	}

	// Get_Address(net, node) writes the caller's buffers.
	{
		CurrentStep = "Get_Address(net, node)";
		IPXAddressClass cpp(net1, node1);
		unsigned char rust[16];
		cnc_ipxaddr_td_from_network_node(rust, net1, node1);
		unsigned char cpp_net[8];
		unsigned char cpp_node[8];
		std::memset(cpp_net, 0xee, sizeof(cpp_net));
		std::memset(cpp_node, 0xee, sizeof(cpp_node));
		unsigned char rust_net[8];
		unsigned char rust_node[8];
		std::memset(rust_net, 0xee, sizeof(rust_net));
		std::memset(rust_node, 0xee, sizeof(rust_node));
		cpp.Get_Address(cpp_net, cpp_node);
		cnc_ipxaddr_td_get_network_node(rust, rust_net, rust_node);
		CheckBytes("Get_Address net", cpp_net, rust_net, sizeof(cpp_net));
		CheckBytes("Get_Address node", cpp_node, rust_node, sizeof(cpp_node));
	}

	// Get_Address(header*) writes the Dest fields and leaves the rest alone.
	{
		CurrentStep = "Get_Address(header)";
		IPXAddressClass cpp(net1, node1);
		unsigned char rust[16];
		cnc_ipxaddr_td_from_network_node(rust, net1, node1);
		IPXHeaderType cpp_h;
		IPXHeaderType rust_h;
		FillHeader(cpp_h, 0x90, 0xa0);
		FillHeader(rust_h, 0x90, 0xa0);
		cpp.Get_Address(&cpp_h);
		cnc_ipxaddr_td_get_header(rust, &rust_h);
		CheckBytes("Get_Address(header)", &cpp_h, &rust_h, sizeof(cpp_h));
	}

	// Is_Broadcast: the all-0xff address, the all-zero address, and addresses
	// one byte away from broadcast on each field.
	{
		unsigned char allff_net[4] = {0xff, 0xff, 0xff, 0xff};
		unsigned char allff_node[6] = {0xff, 0xff, 0xff, 0xff, 0xff, 0xff};
		unsigned char zero_net[4] = {0, 0, 0, 0};
		unsigned char zero_node[6] = {0, 0, 0, 0, 0, 0};
		unsigned char near_net[4] = {0xff, 0xff, 0xff, 0xfe};
		unsigned char near_node[6] = {0xff, 0xff, 0xff, 0xff, 0xff, 0xfe};

		struct Case {
			const char *name;
			unsigned char *net;
			unsigned char *node;
		} cases[] = {
			{"broadcast", allff_net, allff_node},
			{"zero", zero_net, zero_node},
			{"near net", near_net, allff_node},
			{"near node", allff_net, near_node},
		};
		for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
			CurrentStep = cases[i].name;
			IPXAddressClass cpp(cases[i].net, cases[i].node);
			unsigned char rust[16];
			cnc_ipxaddr_td_from_network_node(rust, cases[i].net, cases[i].node);
			Check(cases[i].name, cpp.Is_Broadcast(),
				cnc_ipxaddr_td_is_broadcast(rust));
		}
	}

	// The six comparison operators over a table that exercises the zero-network
	// rule and the memcmp order (network number is high order).
	{
		unsigned char net_zero[4] = {0, 0, 0, 0};
		unsigned char net_a[4] = {0, 0, 0, 1};
		unsigned char net_b[4] = {0, 0, 0, 2};
		unsigned char node_x[6] = {1, 2, 3, 4, 5, 6};
		unsigned char node_y[6] = {1, 2, 3, 4, 5, 7};
		unsigned char node_ff[6] = {0xff, 0xff, 0xff, 0xff, 0xff, 0xff};

		struct Address {
			unsigned char *net;
			unsigned char *node;
		} table[] = {
			{net_zero, node_x},
			{net_zero, node_y},
			{net_a, node_ff},
			{net_b, node_x},
			{net_a, node_x},
			{net_a, node_x},
		};
		static const char *names[] = {
			"zero/x", "zero/y", "a/ff", "b/x", "a/x", "a/x copy",
		};
		const int count = (int)(sizeof(table) / sizeof(table[0]));

		IPXAddressClass cpp[6] = {
			IPXAddressClass(table[0].net, table[0].node),
			IPXAddressClass(table[1].net, table[1].node),
			IPXAddressClass(table[2].net, table[2].node),
			IPXAddressClass(table[3].net, table[3].node),
			IPXAddressClass(table[4].net, table[4].node),
			IPXAddressClass(table[5].net, table[5].node),
		};
		unsigned char rust[6][16];
		for (int i = 0; i < count; i++) {
			cnc_ipxaddr_td_from_network_node(rust[i], table[i].net, table[i].node);
		}

		for (int i = 0; i < count; i++) {
			for (int j = 0; j < count; j++) {
				char label[96];
				std::snprintf(label, sizeof(label), "%s vs %s",
					names[i], names[j]);
				CurrentStep = label;
				Check("==", cpp[i] == cpp[j],
					cnc_ipxaddr_td_eq(rust[i], rust[j]));
				Check("!=", cpp[i] != cpp[j],
					cnc_ipxaddr_td_ne(rust[i], rust[j]));
				Check(">", cpp[i] > cpp[j],
					cnc_ipxaddr_td_gt(rust[i], rust[j]));
				Check("<", cpp[i] < cpp[j],
					cnc_ipxaddr_td_lt(rust[i], rust[j]));
				Check(">=", cpp[i] >= cpp[j],
					cnc_ipxaddr_td_ge(rust[i], rust[j]));
				Check("<=", cpp[i] <= cpp[j],
					cnc_ipxaddr_td_le(rust[i], rust[j]));
			}
		}
	}

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
