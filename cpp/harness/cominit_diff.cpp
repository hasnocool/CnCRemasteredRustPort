// Differential test: ComInit from REDALERT/COMINIT.CPP vs the cpp2rust
// translation.
//
// The unit is nine live lines and its class set is empty, so what is compared is
// not arithmetic but the two *calls* the class makes and the one thing the
// shipped file also does: the file-scope instance `Global_COM_Initializer`,
// whose constructor runs at load and whose destructor runs at unload.
//
// The closure is four SDK spellings -- `HRESULT`, `OleInitialize`,
// `OleUninitialize`, `NULL` -- which the win32shim does not carry (measured) and
// which the measurement protocol stubs `<objbase.h>` for. `cominitstub.h`
// spells them the way the shipped headers put them there (`winerror.h`'s
// `typedef long HRESULT;`, `ole2.h`'s two declarations), and
// `cominitstub.cpp` *defines* the two functions under those exact names,
// counting each call. That is what makes both paths observable on both sides:
//
//   * this file includes the real `cominit.h` and calls the real `ComInit`
//     constructor and destructor, so the C++ side's calls land in the C++
//     stub's counters;
//   * `cpp_extracted_cominitstub.cpp` (the same stub, compiled twice for the two
//     link namespaces) defines the symbols the Rust crate calls, so the Rust
//     side's calls land in its own counters;
//   * the Rust crate's file-scope instance is constructed by
//     `cnc_cominit_construct` and destroyed by `cnc_cominit_destruct`, exactly as
//     the shipped file's global is constructed before `main` and destroyed after
//     it.
//
// The values below are read off the shipped function, not guessed. Two of them
// are worth calling out, because a first reading gets them wrong:
//
//   * `OleInitialize`'s argument is `NULL` -- the parameter is documented as
//     reserved and the shipped call site passes `NULL`, which is the `void *`
//     the stub records.
//   * `OleUninitialize` takes **no** arguments and returns **void**; the
//     shipped destructor's body is that one call and nothing else. The
//     constructor's `HRESULT` is stored in a local the shipped body never reads.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "cominit.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_cominit_construct();
void cnc_cominit_destruct();
int cnc_cominit_hresult_width();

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
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

} // namespace

// Both sides call *one* pair of C symbols -- the stub's `OleInitialize` and
// `OleUninitialize` -- because the Rust crate's declarations carry those link
// names. That is the honest observable: the translation is calling the same C
// entry points the original does. The two sides are told apart by construction:
// the C++ object is a local this file constructs, the Rust object is the crate's
// file-scope instance, and each path is checked against the count before and
// after it runs.

int main() {
	int index = 0;

	std::printf("==> the constants both sides rest on\n");
	// `winerror.h`'s `typedef long HRESULT;`, which the game's Windows target
	// makes 32 bits. This host's `long` is 64, so the host's `sizeof` is not the
	// shipped width; the translation's is pinned to the shipped one.
	std::printf("   (this host's `long` is %d bytes; the shipped Windows target's is 4)\n",
	            (int)sizeof(long));
	check_eq((long)cnc_cominit_hresult_width(), 4,
	         "the translation's HRESULT is the shipped 32-bit long", index++);
	// The C++ file-scope instance has already run its constructor by the time
	// `main` starts -- that is what a file-scope instance *is* -- and its
	// destructor has not run.
	check_eq((long)s_ole_initialize_calls, 1,
	         "the C++ global's constructor ran before main", index++);
	check_eq((long)s_ole_uninitialize_calls, 0,
	         "and its destructor has not run", index++);
	check(s_ole_initialize_last_ppv == nullptr,
	      "the shipped call site passes NULL", index++);

	std::printf("==> the constructor consumes nullptr on both sides\n");
	{
		int c_init;
		{
			ComInit local;
			(void)local;
		}
		check_eq((long)s_ole_initialize_calls, 2,
		         "the C++ constructor called OleInitialize once", index++);
		check(s_ole_initialize_last_ppv == nullptr,
		      "and passed NULL", index++);
		cnc_cominit_construct();
		c_init = s_ole_initialize_calls;
		check_eq((long)c_init, 3,
		         "the Rust constructor called it once more", index++);
		check(s_ole_initialize_last_ppv == nullptr,
		      "and passed NULL too", index++);
	}

	std::printf("==> the destructor calls OleUninitialize() and nothing else\n");
	{
		int c_uninit = s_ole_uninitialize_calls;
		{
			ComInit local;
			(void)local;
		}
		check_eq((long)s_ole_uninitialize_calls, c_uninit + 1,
		         "the C++ destructor called OleUninitialize once", index++);
		cnc_cominit_destruct();
		check_eq((long)s_ole_uninitialize_calls, c_uninit + 2,
		         "the Rust destructor called it once", index++);
	}

	std::printf("==> the two paths are separable\n");
	{
		// The constructor path only ever increments the initialise count, and the
		// destructor path only the uninitialise count. A translation that called
		// the wrong one would leave one of the two unchanged.
		int init = s_ole_initialize_calls;
		int uninit = s_ole_uninitialize_calls;
		ComInit *local = new ComInit();
		check_eq((long)s_ole_initialize_calls, init + 1,
		         "constructing incremented the initialise count", index++);
		check_eq((long)s_ole_uninitialize_calls, uninit,
		         "and not the uninitialise count", index++);
		delete local;
		init = s_ole_initialize_calls;
		uninit = s_ole_uninitialize_calls;
		cnc_cominit_destruct();
		check_eq((long)s_ole_uninitialize_calls, uninit + 1,
		         "destroying incremented the uninitialise count", index++);
		check_eq((long)s_ole_initialize_calls, init,
		         "and not the initialise count", index++);
	}

	std::printf("==> the call counts are the shipped ones\n");
	{
		// The C++ global's one construction, three locals constructed (two
		// scope locals and one heap object), one Rust file-scope construction:
		// five initialise calls, each observed.
		check_eq((long)s_ole_initialize_calls, 5,
		         "exactly the constructors that ran reached OleInitialize", index++);
		// Five destructors: the scope local in the constructor case, the scope
		// local and the heap object in the destructor case, the heap object in
		// the separation case, and the Rust explicit destroy. The C++ global has
		// not been destroyed -- it is at unload -- so it is not counted.
		check_eq((long)s_ole_uninitialize_calls, 5,
		         "exactly the destructors that ran reached OleUninitialize", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
