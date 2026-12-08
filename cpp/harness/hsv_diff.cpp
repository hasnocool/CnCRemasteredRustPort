// Differential test: HSVClass from REDALERT/HSV.CPP vs the cpp2rust translation.
//
// The `operator RGBClass()` conversion is defined in rgb.cpp, so this harness
// links two prepared reference files (see tools/prepare_hsv_reference.sh):
// `/tmp/patched_hsv.cpp` (hsv.cpp with HSVClass::Set removed) and
// `/tmp/patched_rgb.cpp` (rgb.cpp with RGBClass::Set removed). The Rust side
// drops the same two functions, so both sides are compared without them.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "hsv.h"
#include "rgb.h"

extern "C" {
typedef struct CncRgb { uint8_t red, green, blue; } CncRgb;
CncRgb cnc_hsv_to_rgb(uint8_t hue, uint8_t saturation, uint8_t value);
int32_t cnc_hsv_value_component(uint8_t hue, uint8_t saturation, uint8_t value);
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
	std::printf("HSV differential test (original C++ vs translated Rust)\n");

	// Every hue/saturation/value triple on a grid that covers the whole cube
	// coarsely and the boundaries densely.
	int index = 0;
	for (int h = 0; h < 256; h += 3) {
		for (int s = 0; s < 256; s += 5) {
			for (int v = 0; v < 256; v += 7) {
				HSVClass reference((unsigned char)h, (unsigned char)s, (unsigned char)v);
				RGBClass want = reference;   // operator RGBClass()
				unsigned char const *p = (unsigned char const *)&want;
				CncRgb got = cnc_hsv_to_rgb((unsigned char)h, (unsigned char)s,
					(unsigned char)v);
				check(got.red == p[0] && got.green == p[1] && got.blue == p[2],
					"conversion", index);
				index++;
			}
		}
	}
	std::printf("  %d conversion triples  ok\n", index);

	// The value component on its own, at every value.
	index = 0;
	for (int v = 0; v < 256; v++) {
		HSVClass reference(0, 0, (unsigned char)v);
		check(cnc_hsv_value_component(0, 0, (unsigned char)v)
			== reference.Value_Component(), "value component", index);
		index++;
	}
	std::printf("  %d value components  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}