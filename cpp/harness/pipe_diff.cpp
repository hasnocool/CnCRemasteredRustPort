/// Differential test: Pipe base class from REDALERT/PIPE.CPP vs the cpp2rust
/// translation (cnc_pipe).
///
/// Pipe is the write-side twin of Straw: every encoder (LCWPipe, Base64Pipe,
/// SHAPipe, ...) derives from it, and chains are wired with Put_To. This
/// harness tests the three core Pipe methods:
///   - Pipe::Put_To  (chain linking / relinking / detaching / stealing)
///   - Pipe::Put     (forward downstream; end-of-chain accepts all bytes)
///   - Pipe::Flush   (forward downstream; end-of-chain returns 0)
///
/// Pipe-only split of straw_pipe_diff.cpp (which covers Straw+Pipe); the
/// Straw half lives in straw_diff.cpp. Destructor unlinking is C++-only
/// (no Rust counterpart exposed) and is not exercised here.
///
/// Build/run (from repository root, after `cargo build --release -p cnc_pipe`):
///   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
///     -Icpp/extracted/pipe -isystem cpp/win32shim \
///     cpp/harness/pipe_diff.cpp cpp/extracted/pipe/pipe.cpp \
///     rust/target/release/libcnc_pipe.a -lpthread -ldl -lm -o /tmp/cnc_pipe_diff
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

#include "pipe.h"

// The Rust translation, C ABI. The wrapper struct is repr(C) with the
// generated class as its only field, so a pointer to one is a pointer to
// the other.
typedef struct RawPipe { void *chain_to, *chain_from; } RawPipe;

extern "C" {
void cnc_pipe_put_to(void *self_, void *to);
int cnc_pipe_put(void *self_, void const *buffer, int32_t slen);
int cnc_pipe_flush(void *self_);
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
	std::printf("Pipe differential test (original C++ vs translated Rust)\n");

	// --- Pipe::Put_To: link, relink, detach -------------------------------
	{
		Pipe cpp_head, cpp_tail, cpp_other;
		RawPipe rs_head{}, rs_tail{}, rs_other{};

		cpp_head.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_head, &rs_tail);
		check(cpp_head.ChainTo == &cpp_tail, "cpp pipe chain to", 0);
		check(rs_head.chain_to == &rs_tail, "rust pipe chain to", 0);
		check(cpp_tail.ChainFrom == &cpp_head, "cpp pipe chain from", 0);
		check(rs_tail.chain_from == &rs_head, "rust pipe chain from", 0);

		// Re-link head to a third link; old tail must detach both ways.
		cpp_head.Put_To(&cpp_other);
		cnc_pipe_put_to(&rs_head, &rs_other);
		check(cpp_head.ChainTo == &cpp_other, "cpp pipe relink", 0);
		check(rs_head.chain_to == &rs_other, "rust pipe relink", 0);
		check(cpp_tail.ChainFrom == nullptr, "cpp pipe old detached", 0);
		check(rs_tail.chain_from == nullptr, "rust pipe old detached", 0);
		check(cpp_other.ChainFrom == &cpp_head, "cpp pipe new from", 0);
		check(rs_other.chain_from == &rs_head, "rust pipe new from", 0);

		// Detach with null.
		cpp_head.Put_To(nullptr);
		cnc_pipe_put_to(&rs_head, nullptr);
		check(cpp_head.ChainTo == nullptr, "cpp pipe detach", 0);
		check(rs_head.chain_to == nullptr, "rust pipe detach", 0);
		check(cpp_other.ChainFrom == nullptr, "cpp pipe detach clears from", 0);
		check(rs_other.chain_from == nullptr, "rust pipe detach clears from", 0);
		std::printf("  Pipe::Put_To link/relink/detach  ok\n");
	}

	// --- Pipe::Put_To: same target is a no-op (guard in shipped code) -----
	{
		Pipe cpp_head, cpp_tail;
		RawPipe rs_head{}, rs_tail{};

		cpp_head.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_head, &rs_tail);
		cpp_head.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_head, &rs_tail);
		check(cpp_head.ChainTo == &cpp_tail, "cpp pipe same-target noop", 1);
		check(rs_head.chain_to == &rs_tail, "rust pipe same-target noop", 1);
		check(cpp_tail.ChainFrom == &cpp_head, "cpp pipe same-target from", 1);
		check(rs_tail.chain_from == &rs_head, "rust pipe same-target from", 1);
		std::printf("  Pipe::Put_To same-target no-op  ok\n");
	}

	// --- Pipe::Put_To: stealing a link detaches its previous head ---------
	// Shipped code: if pipe->ChainFrom != NULL, pipe->ChainFrom->Put_To(NULL).
	{
		Pipe cpp_a, cpp_b, cpp_tail;
		RawPipe rs_a{}, rs_b{}, rs_tail{};

		cpp_a.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_a, &rs_tail);
		cpp_b.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_b, &rs_tail);
		check(cpp_a.ChainTo == nullptr, "cpp pipe steal detaches old head", 2);
		check(rs_a.chain_to == nullptr, "rust pipe steal detaches old head", 2);
		check(cpp_b.ChainTo == &cpp_tail, "cpp pipe steal links new head", 2);
		check(rs_b.chain_to == &rs_tail, "rust pipe steal links new head", 2);
		check(cpp_tail.ChainFrom == &cpp_b, "cpp pipe steal from", 2);
		check(rs_tail.chain_from == &rs_b, "rust pipe steal from", 2);
		std::printf("  Pipe::Put_To steal target  ok\n");
	}

	// --- Pipe::Put: end-of-chain accepts everything -----------------------
	{
		Pipe cpp_end;
		RawPipe rs_end{};
		unsigned char data[17] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17};
		int const lengths[] = {0, 1, 8, 17};
		for (int i = 0; i < 4; i++) {
			int cpp_n = cpp_end.Put(data, lengths[i]);
			int rs_n = cnc_pipe_put(&rs_end, data, lengths[i]);
			check(cpp_n == lengths[i], "cpp Put at end returns length", i);
			check(rs_n == lengths[i], "rust Put at end returns length", i);
			check(cpp_n == rs_n, "Put at end of chain", i);
		}
		std::printf("  Pipe::Put at end of chain (0/1/8/17 bytes)  ok\n");
	}

	// --- Pipe::Put: forwards through a chain to the end -------------------
	{
		Pipe cpp_head, cpp_mid, cpp_end;
		RawPipe rs_head{}, rs_mid{}, rs_end{};

		cpp_head.Put_To(&cpp_mid);
		cpp_mid.Put_To(&cpp_end);
		cnc_pipe_put_to(&rs_head, &rs_mid);
		cnc_pipe_put_to(&rs_mid, &rs_end);

		unsigned char data[8] = {1, 2, 3, 4, 5, 6, 7, 8};
		int cpp_n = cpp_head.Put(data, (int)sizeof(data));
		int rs_n = cnc_pipe_put(&rs_head, data, (int)sizeof(data));
		check(cpp_n == (int)sizeof(data), "cpp Put through chain", 3);
		check(rs_n == (int)sizeof(data), "rust Put through chain", 3);
		check(cpp_n == rs_n, "Put through chain", 3);
		std::printf("  Pipe::Put through chain  ok\n");
	}

	// --- Pipe::Flush: end-of-chain and through-chain both return 0 --------
	{
		Pipe cpp_head, cpp_tail;
		RawPipe rs_head{}, rs_tail{};

		check(cpp_head.Flush() == 0, "cpp Flush at end", 4);
		check(cnc_pipe_flush(&rs_head) == 0, "rust Flush at end", 4);

		cpp_head.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_head, &rs_tail);
		int cpp_f = cpp_head.Flush();
		int rs_f = cnc_pipe_flush(&rs_head);
		check(cpp_f == 0, "cpp Flush through chain", 4);
		check(rs_f == 0, "rust Flush through chain", 4);
		check(cpp_f == rs_f, "Flush", 4);
		std::printf("  Pipe::Flush  ok\n");
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
