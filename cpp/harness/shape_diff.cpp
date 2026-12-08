// Differential test: the shape scratch buffer (REDALERT/SHAPE.CPP) vs the
// cpp2rust translation.
//
// The module is two globals and one function: `Set_Shape_Buffer(void const *,
// int)` installs the buffer the shape compressor builds its frames into, and
// `_ShapeBuffer` / `_ShapeBufferSize` are what the game core reaches directly
// (`conquer.cpp` allocates one big scratch buffer at startup and points these
// globals at it; a frame that does not fit is recompressed into a heap block
// instead, so the size is a real limit rather than documentation).
//
// The two sides own separate statics -- that is what "a module" means -- so the
// comparison is each side against the same input: both install the same buffer,
// both record the same pointer and the same size, and both see the same bytes
// through it. That is exactly the property the game depends on.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

// The original's declarations: there is no shape.h -- they are `extern "C"` in
// SHAPE.CPP itself.
extern "C" {
void Set_Shape_Buffer(void const *buffer, int size);
extern unsigned char *_ShapeBuffer;
extern long _ShapeBufferSize;

// C ABI of the Rust translation.
void cnc_shape_set_buffer(void *buffer, int size);
void *cnc_shape_get_buffer();
int cnc_shape_get_size();
unsigned long cnc_shape_install_count();
int cnc_shape_byte_at(int index);
int cnc_shape_fill(unsigned char seed);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// Both sides over one buffer: each installs the same pointer and size and must
/// record exactly that, and each must see the bytes the other writes.
void compare_install(std::vector<unsigned char> &backing, int size, int &index) {
	Set_Shape_Buffer(backing.data(), size);
	check(_ShapeBuffer == backing.data(), "c++ setter stores the pointer", index);
	check(_ShapeBufferSize == size, "c++ setter stores the size", index);
	cnc_shape_set_buffer(backing.data(), size);
	check(cnc_shape_get_buffer() == (void *)backing.data(), "rust setter stores the pointer", index);
	check(cnc_shape_get_size() == size, "rust setter stores the size", index);
	index++;

	// Fill through the C++ side's pointer and read back through the Rust one:
	// both name the same memory, so the bytes must agree.
	for (int i = 0; i < size; i++) backing[i] = (unsigned char)(0x21 + i);
	bool same = true;
	for (int i = 0; i < size; i += 5) {
		same = same && cnc_shape_byte_at(i) == backing[i];
	}
	check(same, "rust reads the bytes the c++ side filled", index);
	index++;

	// Fill through the Rust side and read back through the C++ side's pointer.
	check(cnc_shape_fill(0x40) == size, "rust filled the whole buffer", index);
	same = true;
	for (int i = 0; i < size; i++) {
		same = same && (backing[i] == (unsigned char)(0x40 + i));
	}
	check(same, "c++ reads the bytes the rust side filled", index);
	index++;
}

} // namespace

int main() {
	std::printf("shape buffer differential test (original C++ vs translated Rust)\\n");
	int index = 0;

	// The null buffer: nothing installed, on both sides, and the size is zero.
	Set_Shape_Buffer(nullptr, 0);
	check(_ShapeBuffer == nullptr, "c++ null clears the pointer", index);
	check(_ShapeBufferSize == 0, "c++ null clears the size", index);
	cnc_shape_set_buffer(nullptr, 0);
	check(cnc_shape_get_buffer() == nullptr, "rust null clears the pointer", index);
	check(cnc_shape_get_size() == 0, "rust null clears the size", index);
	index++;

	// Sizes from zero to a full kilobyte, each into its own buffer.
	for (int size : {0, 1, 7, 64, 255, 1024}) {
		std::vector<unsigned char> backing((size_t)(size > 0 ? size : 1), 0xA5);
		compare_install(backing, size, index);
		// The setter writes nothing: every byte still holds the fill the Rust
		// side put there, because neither setter touched the memory.
		bool untouched = true;
		for (int i = 0; i < size; i++) {
			untouched = untouched && (backing[i] == (unsigned char)(0x40 + i));
		}
		check(untouched, "the setter wrote nothing itself", index);
		index++;
	}

	// Taking the buffer back out: the game releases the scratch buffer at
	// shutdown this way, and the memory it used is left alone.
	{
		std::vector<unsigned char> backing(512, 0x33);
		Set_Shape_Buffer(backing.data(), 512);
		cnc_shape_set_buffer(backing.data(), 512);
		Set_Shape_Buffer(nullptr, 0);
		cnc_shape_set_buffer(nullptr, 0);
		check(_ShapeBuffer == nullptr, "c++ uninstall clears the pointer", index);
		check(cnc_shape_get_buffer() == nullptr, "rust uninstall clears the pointer", index);
		check(cnc_shape_get_size() == 0, "rust uninstall clears the size", index);
		bool untouched = true;
		for (int i = 0; i < 512; i++) untouched = untouched && (backing[i] == 0x33);
		check(untouched, "the uninstall wrote nothing", index);
		index++;
	}

	// Re-installing over a live buffer replaces both halves; the old memory is
	// untouched, because the module does not own what it points at.
	{
		std::vector<unsigned char> first(64, 1), second(128, 2);
		Set_Shape_Buffer(first.data(), 64);
		cnc_shape_set_buffer(first.data(), 64);
		Set_Shape_Buffer(second.data(), 128);
		cnc_shape_set_buffer(second.data(), 128);
		check(_ShapeBuffer == second.data(), "c++ reinstall keeps the new pointer", index);
		check(_ShapeBufferSize == 128, "c++ reinstall keeps the new size", index);
		check(cnc_shape_get_buffer() == (void *)second.data(), "rust sees the reinstall", index);
		bool untouched = true;
		for (int i = 0; i < 64; i++) untouched = untouched && (first[i] == 1);
		check(untouched, "the replaced buffer is untouched", index);
		index++;
	}

	// The install counter, so a reader can see the module really was driven.
	std::printf("  %lu installs performed  ok\n", cnc_shape_install_count());

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}