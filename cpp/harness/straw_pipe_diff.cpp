// Differential test: the Straw and Pipe base classes from REDALERT/STRAW.CPP
// and PIPE.CPP vs their cpp2rust translations.
//
// These are the composition backbone of the asset pipeline. Their own
// translation units need no derived class at all: `Straw` and `Pipe` are
// abstract bases with two pointers and two virtuals, and cpp2rust handles that
// shape without dropping anything.
//
// The derived filter classes (Base64Straw, LCWStraw, ...) are the part that
// needs the flatten-the-base work; they are not part of this slice.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

#include "straw.h"
#include "pipe.h"

// The Rust translations, C ABI. Both wrapper structs are repr(C) with the
// generated class as their only field, so a pointer to one is a pointer to the
// other.
typedef struct RawStraw { void *chain_to, *chain_from; } RawStraw;
typedef struct RawPipe { void *chain_to, *chain_from; } RawPipe;

extern "C" {
void cnc_straw_get_from(void *self_, void *next);
int cnc_straw_get(void *self_, void *buffer, int32_t slen);
bool cnc_straw_has_chain_to(void const *self_);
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
	std::printf("Straw/Pipe differential test (original C++ vs translated Rust)\n");

	// --- Straw::Get_From ------------------------------------------------
	// Two chains, one per implementation, driven through the same sequence so
	// the chain pointers can be compared afterwards.
	{
		Straw cpp_head, cpp_tail, cpp_other;
		RawStraw rs_head{}, rs_tail{}, rs_other{};

		// Link each head to its tail.
		cpp_head.Get_From(&cpp_tail);
		cnc_straw_get_from(&rs_head, &rs_tail);

		check(cpp_head.ChainTo == &cpp_tail, "cpp chain to", 0);
		check(cpp_tail.ChainFrom == &cpp_head, "cpp chain from", 0);
		check(rs_head.chain_to == &rs_tail, "rust chain to", 0);
		check(rs_tail.chain_from == &rs_head, "rust chain from", 0);

		// Re-link each head to a third link; both must detach the old tail the
		// same way.
		cpp_head.Get_From(&cpp_other);
		cnc_straw_get_from(&rs_head, &rs_other);
		check(cpp_head.ChainTo == &cpp_other, "cpp relink", 0);
		check(rs_head.chain_to == &rs_other, "rust relink", 0);
		check(cpp_tail.ChainFrom == nullptr, "cpp old tail detached", 0);
		check(rs_tail.chain_from == nullptr, "rust old tail detached", 0);

		// Detach with null.
		cpp_head.Get_From(nullptr);
		cnc_straw_get_from(&rs_head, nullptr);
		check(cpp_head.ChainTo == nullptr, "cpp detach", 0);
		check(rs_head.chain_to == nullptr, "rust detach", 0);

		// has_chain_to on the reference is a direct null test.
		check(cnc_straw_has_chain_to(&rs_tail) == false, "rust has_chain_to", 0);
		std::printf("  Straw::Get_From: chaining, relinking, detaching  ok\n");
	}

	// --- Straw::Get -----------------------------------------------------
	// Both chains end at a link with nothing downstream: both return 0.
	{
		Straw cpp_end;
		RawStraw rs_end{};
		unsigned char cpp_buf[16] = {0}, rs_buf[16] = {0};
		int cpp_n = cpp_end.Get(cpp_buf, (int)sizeof(cpp_buf));
		int rs_n = cnc_straw_get(&rs_end, rs_buf, (int)sizeof(rs_buf));
		check(cpp_n == rs_n, "Get at end of chain", 0);
		std::printf("  Straw::Get at end of chain  ok\n");
	}

	// --- Pipe: Put_To, Put, Flush ---------------------------------------
	{
		Pipe cpp_head, cpp_tail, cpp_other;
		RawPipe rs_head{}, rs_tail{}, rs_other{};

		cpp_head.Put_To(&cpp_tail);
		cnc_pipe_put_to(&rs_head, &rs_tail);
		check(cpp_head.ChainTo == &cpp_tail, "cpp pipe chain to", 0);
		check(rs_head.chain_to == &rs_tail, "rust pipe chain to", 0);
		check(cpp_tail.ChainFrom == &cpp_head, "cpp pipe chain from", 0);
		check(rs_tail.chain_from == &rs_head, "rust pipe chain from", 0);

		cpp_head.Put_To(&cpp_other);
		cnc_pipe_put_to(&rs_head, &rs_other);
		check(cpp_head.ChainTo == &cpp_other, "cpp pipe relink", 0);
		check(rs_head.chain_to == &rs_other, "rust pipe relink", 0);
		check(cpp_tail.ChainFrom == nullptr, "cpp pipe old detached", 0);
		check(rs_tail.chain_from == nullptr, "rust pipe old detached", 0);

		// Put at the end of the chain accepts everything on both sides.
		unsigned char data[8] = {1, 2, 3, 4, 5, 6, 7, 8};
		int cpp_n = cpp_other.Put(data, (int)sizeof(data));
		int rs_n = cnc_pipe_put(&rs_other, data, (int)sizeof(data));
		check(cpp_n == rs_n, "Put at end of chain", 0);

		// Flush.
		int cpp_f = cpp_head.Flush();
		int rs_f = cnc_pipe_flush(&rs_head);
		check(cpp_f == rs_f, "Flush", 0);
		std::printf("  Pipe::Put_To/Put/Flush  ok\n");
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}