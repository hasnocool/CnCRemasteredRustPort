// Differential test: REDALERT/_WSPROTO.CPP vs the cpp2rust translation.
//
// The unit has 1 own live line under shipped defines: the definition
// `WinsockInterfaceClass *PacketTransport = 0;`. The header only
// forward-declares the class, so the harness compares pointer identity
// only and never dereferences.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/_wsproto -isystem cpp/win32shim \
//     cpp/harness/_wsproto_diff.cpp cpp/extracted/_wsproto/_wsproto.cpp \
//     rust/target/release/libcnc__wsproto.a -lpthread -ldl -lm \
//     -o /tmp/cnc__wsproto_diff
#include <cstdio>
#include <cstdint>

class WinsockInterfaceClass;
extern WinsockInterfaceClass *PacketTransport;

extern "C" {
void *cnc__wsproto_packet_transport_get();
void cnc__wsproto_packet_transport_set(void *ptr);
int cnc__wsproto_packet_transport_is_null();
}

namespace {
int failures = 0;
int checks = 0;
void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}
} // namespace

int main() {
	int index = 0;
	// Shipped initialiser: PacketTransport = 0 on both sides.
	check(PacketTransport == nullptr, "C++ PacketTransport starts null", index++);
	check(cnc__wsproto_packet_transport_get() == nullptr,
	      "Rust packet_transport starts null", index++);
	check(cnc__wsproto_packet_transport_is_null() == 1,
	      "Rust is_null reports shipped state", index++);

	// Assignment stores the pointer verbatim on both sides. Sentinel
	// addresses are compared, never dereferenced.
	void *sentinel = (void *)(uintptr_t)0x1234;
	PacketTransport = (WinsockInterfaceClass *)sentinel;
	cnc__wsproto_packet_transport_set(sentinel);
	check((void *)PacketTransport == sentinel, "C++ stores sentinel", index++);
	check(cnc__wsproto_packet_transport_get() == sentinel,
	      "Rust stores sentinel", index++);
	check(cnc__wsproto_packet_transport_is_null() == 0,
	      "Rust is_null clears after set", index++);

	PacketTransport = nullptr;
	cnc__wsproto_packet_transport_set(nullptr);
	check(PacketTransport == nullptr, "C++ back to null", index++);
	check(cnc__wsproto_packet_transport_get() == nullptr,
	      "Rust back to null", index++);

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
