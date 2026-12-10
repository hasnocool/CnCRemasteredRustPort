// Differential test: the nine MGen register wrappers from
// REDALERT/MPLIB.CPP vs the cpp2rust translation.
//
// The C++ side is the shipped `MPLIB.CPP` over the closure stub in
// `cpp/extracted/mplib` (the `int386` recorder); the Rust side is
// `rust/cnc_mplib`. Both are driven with the same arguments and the
// same configured VxD replies, and both record the interrupt number
// and the input registers. The harness compares returns and recorder
// snapshots, then pins the shipped behaviour on the C++ side:
//
//   `Yield` calls int 0x2f with `w.ax = 0x1680`; the other eight call
//   `CHUNNEL_INT` (0x48) with `x.eax = ORD << 16 | MGENVXD_DEVICE_ID`,
//   write `ebx`/`ecx` from their arguments (zero for
//   `PostWindowsMessage`), and return `eax` -- except
//   `MGenGetMasterNode`, which also writes `*size = ecx` and returns
//   `(RTQ_NODE *)eax` (`MPLIB.CPP:29-126`).
//
// The `MGENVXD_*` constant values are the stub's (the vendor
// `mgenord.h` is absent from the shipped tree; see `mplibstub.h`);
// both sides compile the same stub header.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/mplib -isystem cpp/win32shim \
//     cpp/harness/mplib_diff.cpp cpp/extracted/mplib/mplib.cpp \
//     cpp/extracted/mplib/mplibstub.cpp \
//     rust/target/release/libcnc_mplib.a -lpthread -ldl -lm \
//     -o /tmp/cnc_mplib_diff && /tmp/cnc_mplib_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "mplibstub.h"

/* `CHUNNEL_INT` (`MPLIB.CPP:25`), defined in the unit itself. */
#define CHUNNEL_INT 0x48

/* The shipped entry points, defined in MPLIB.CPP. */
void Yield(void);
void PostWindowsMessage(void);
int MGenGetQueueCtr(int qNo);
RTQ_NODE *MGenMoveTo(int qFrom, int qTo);
RTQ_NODE *MGenGetNode(int q);
RTQ_NODE *MGenGetMasterNode(unsigned *size);
int MGenFlushNodes(int qFrom, int qTo);
int MGenMCount(unsigned lowerOrderBits, unsigned upperOrderBits);
int MGenSanityCheck(void);

extern "C" {
void cnc_mplib_yield(void);
void cnc_mplib_post_windows_message(void);
int cnc_mplib_get_queue_ctr(int q_no);
void *cnc_mplib_move_to(int q_from, int q_to);
void *cnc_mplib_get_node(int q);
void *cnc_mplib_get_master_node(unsigned *size);
int cnc_mplib_flush_nodes(int q_from, int q_to);
int cnc_mplib_m_count(unsigned lower, unsigned upper);
int cnc_mplib_sanity_check(void);
const CNC_MPLIB_Record *cnc_mplib_record_get(void);
void cnc_mplib_record_reset(void);
void cnc_mplib_out_eax_set(uint32_t value);
void cnc_mplib_out_ebx_set(uint32_t value);
void cnc_mplib_out_ecx_set(uint32_t value);
void cnc_mplib_out_edx_set(uint32_t value);
}

static int Failures;
static int Checks;

#define CHECK(cond, ...) \
	do { \
		Checks++; \
		if (!(cond)) { \
			Failures++; \
			std::printf("FAIL %s:%d: ", __FILE__, __LINE__); \
			std::printf(__VA_ARGS__); \
			std::printf("\n"); \
		} \
	} while (0)

static uint32_t Framed(unsigned ord)
{
	return (static_cast<uint32_t>(ord) << 16) | MGENVXD_DEVICE_ID;
}

/* Field mask for CompareRecorders: the shipped bodies write only a
** subset of the register union and never initialise the rest, so the
** C++ side's unwritten slots hold stack garbage while the Rust side's
** zero-initialised storage holds zero. Only the written slots are
** comparable -- which is exactly the shipped contract. */
enum RegField { RF_EAX = 1, RF_EBX = 2, RF_ECX = 4, RF_EDX = 8, RF_AX = 16 };

static void CompareRecorders(const char *where, const CNC_MPLIB_Record *cpp_rec, int mask)
{
	const CNC_MPLIB_Record *rs_rec = cnc_mplib_record_get();
	CHECK(cpp_rec->Int386Calls == rs_rec->Int386Calls,
		"%s Int386Calls cpp=%d rs=%d", where, cpp_rec->Int386Calls, rs_rec->Int386Calls);
	CHECK(cpp_rec->LastInt == rs_rec->LastInt,
		"%s LastInt cpp=%d rs=%d", where, cpp_rec->LastInt, rs_rec->LastInt);
	if (mask & RF_EAX)
		CHECK(cpp_rec->InEax == rs_rec->InEax,
			"%s InEax cpp=%u rs=%u", where, cpp_rec->InEax, rs_rec->InEax);
	if (mask & RF_EBX)
		CHECK(cpp_rec->InEbx == rs_rec->InEbx,
			"%s InEbx cpp=%u rs=%u", where, cpp_rec->InEbx, rs_rec->InEbx);
	if (mask & RF_ECX)
		CHECK(cpp_rec->InEcx == rs_rec->InEcx,
			"%s InEcx cpp=%u rs=%u", where, cpp_rec->InEcx, rs_rec->InEcx);
	if (mask & RF_EDX)
		CHECK(cpp_rec->InEdx == rs_rec->InEdx,
			"%s InEdx cpp=%u rs=%u", where, cpp_rec->InEdx, rs_rec->InEdx);
	if (mask & RF_AX)
		CHECK(cpp_rec->InAx == rs_rec->InAx,
			"%s InAx cpp=%u rs=%u", where, cpp_rec->InAx, rs_rec->InAx);
}

static void Snapshot(CNC_MPLIB_Record *dst)
{
	std::memcpy(dst, CNC_MPLIB_Record_Get(), sizeof(*dst));
}

/* Run one scenario on the C++ side, snapshot, reset, run on Rust,
** compare. `configure` sets the VxD replies on whichever side. */
template <typename FC, typename FR>
static void RunBoth(const char *where, int mask, FC cpp_fn, FR rs_fn)
{
	CNC_MPLIB_Record cpp_snap;
	CNC_MPLIB_Record_Reset();
	cpp_fn();
	Snapshot(&cpp_snap);
	cnc_mplib_record_reset();
	rs_fn();
	CompareRecorders(where, &cpp_snap, mask);
}

int main()
{
	/* Yield */
	RunBoth("Yield", RF_AX, []() { Yield(); }, []() { cnc_mplib_yield(); });
	{
		const CNC_MPLIB_Record *rec = CNC_MPLIB_Record_Get();
		CHECK(rec->LastInt == 0x2f, "Yield int cpp=%d want 0x2f", rec->LastInt);
		CHECK(rec->InAx == 0x1680, "Yield ax cpp=%u want 0x1680", rec->InAx);
	}

	/* PostWindowsMessage */
	RunBoth("PostWindowsMessage", RF_EAX | RF_EBX | RF_ECX, []() { PostWindowsMessage(); },
		[]() { cnc_mplib_post_windows_message(); });
	{
		const CNC_MPLIB_Record *rec = CNC_MPLIB_Record_Get();
		CHECK(rec->LastInt == CHUNNEL_INT, "PostWindowsMessage int cpp=%d", rec->LastInt);
		CHECK(rec->InEax == Framed(DPMIAPI_POST_WINDOWS_ORD),
			"PostWindowsMessage eax cpp=%u", rec->InEax);
		CHECK(rec->InEbx == 0 && rec->InEcx == 0,
			"PostWindowsMessage ebx/ecx cpp=%u/%u", rec->InEbx, rec->InEcx);
	}

	/* MGenGetQueueCtr */
	{
		int cpp_ret, rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x11112222u);
		cpp_ret = MGenGetQueueCtr(7);
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x11112222u);
		rs_ret = cnc_mplib_get_queue_ctr(7);
		CHECK(cpp_ret == rs_ret, "GetQueueCtr ret cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(cpp_ret == static_cast<int>(0x11112222u), "GetQueueCtr ret cpp=%d", cpp_ret);
		CompareRecorders("GetQueueCtr", &cpp_snap, RF_EAX | RF_EBX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_GETQUEUECTR_ORD) && cpp_snap.InEbx == 7,
			"GetQueueCtr eax/ebx cpp=%u/%u", cpp_snap.InEax, cpp_snap.InEbx);
	}

	/* MGenMoveTo */
	{
		void *cpp_ret, *rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x3344u);
		cpp_ret = reinterpret_cast<void *>(reinterpret_cast<uintptr_t>(MGenMoveTo(3, 9)));
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x3344u);
		rs_ret = cnc_mplib_move_to(3, 9);
		CHECK(cpp_ret == rs_ret, "MoveTo ret cpp=%p rs=%p", cpp_ret, rs_ret);
		CompareRecorders("MoveTo", &cpp_snap, RF_EAX | RF_EBX | RF_ECX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_MOVENODE_ORD) && cpp_snap.InEbx == 3 &&
				cpp_snap.InEcx == 9,
			"MoveTo regs cpp=%u/%u/%u", cpp_snap.InEax, cpp_snap.InEbx, cpp_snap.InEcx);
	}

	/* MGenGetNode */
	{
		void *cpp_ret, *rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x5566u);
		cpp_ret = reinterpret_cast<void *>(reinterpret_cast<uintptr_t>(MGenGetNode(5)));
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x5566u);
		rs_ret = cnc_mplib_get_node(5);
		CHECK(cpp_ret == rs_ret, "GetNode ret cpp=%p rs=%p", cpp_ret, rs_ret);
		CompareRecorders("GetNode", &cpp_snap, RF_EAX | RF_EBX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_GETNODE_ORD) && cpp_snap.InEbx == 5,
			"GetNode regs cpp=%u/%u", cpp_snap.InEax, cpp_snap.InEbx);
	}

	/* MGenGetMasterNode */
	{
		unsigned cpp_size = 0, rs_size = 0;
		void *cpp_ret, *rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x7788u);
		CNC_MPLIB_Int386_OutEcx_Set(0x99AAu);
		cpp_ret = reinterpret_cast<void *>(reinterpret_cast<uintptr_t>(MGenGetMasterNode(&cpp_size)));
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x7788u);
		cnc_mplib_out_ecx_set(0x99AAu);
		rs_ret = cnc_mplib_get_master_node(&rs_size);
		CHECK(cpp_ret == rs_ret, "GetMasterNode ret cpp=%p rs=%p", cpp_ret, rs_ret);
		CHECK(cpp_size == rs_size && cpp_size == 0x99AAu,
			"GetMasterNode size cpp=%u rs=%u", cpp_size, rs_size);
		CompareRecorders("GetMasterNode", &cpp_snap, RF_EAX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_MASTERNODE_ORD),
			"GetMasterNode eax cpp=%u", cpp_snap.InEax);
	}

	/* MGenFlushNodes */
	{
		int cpp_ret, rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x1357u);
		cpp_ret = MGenFlushNodes(2, 4);
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x1357u);
		rs_ret = cnc_mplib_flush_nodes(2, 4);
		CHECK(cpp_ret == rs_ret, "FlushNodes ret cpp=%d rs=%d", cpp_ret, rs_ret);
		CompareRecorders("FlushNodes", &cpp_snap, RF_EAX | RF_EBX | RF_ECX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_FLUSHNODE_ORD) && cpp_snap.InEbx == 2 &&
				cpp_snap.InEcx == 4,
			"FlushNodes regs cpp=%u/%u/%u", cpp_snap.InEax, cpp_snap.InEbx, cpp_snap.InEcx);
	}

	/* MGenMCount */
	{
		int cpp_ret, rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x2468u);
		cpp_ret = MGenMCount(0xAAAAu, 0xBBBBu);
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x2468u);
		rs_ret = cnc_mplib_m_count(0xAAAAu, 0xBBBBu);
		CHECK(cpp_ret == rs_ret, "MCount ret cpp=%d rs=%d", cpp_ret, rs_ret);
		CompareRecorders("MCount", &cpp_snap, RF_EAX | RF_EBX | RF_ECX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_MCOUNT_ORD) && cpp_snap.InEbx == 0xAAAAu &&
				cpp_snap.InEcx == 0xBBBBu,
			"MCount regs cpp=%u/%u/%u", cpp_snap.InEax, cpp_snap.InEbx, cpp_snap.InEcx);
	}

	/* MGenSanityCheck */
	{
		int cpp_ret, rs_ret;
		CNC_MPLIB_Record cpp_snap;
		CNC_MPLIB_Record_Reset();
		CNC_MPLIB_Int386_OutEax_Set(0x0BADu);
		cpp_ret = MGenSanityCheck();
		Snapshot(&cpp_snap);
		cnc_mplib_record_reset();
		cnc_mplib_out_eax_set(0x0BADu);
		rs_ret = cnc_mplib_sanity_check();
		CHECK(cpp_ret == rs_ret, "SanityCheck ret cpp=%d rs=%d", cpp_ret, rs_ret);
		CompareRecorders("SanityCheck", &cpp_snap, RF_EAX);
		CHECK(cpp_snap.InEax == Framed(MGENVXD_SANITYCHECK_ORD),
			"SanityCheck eax cpp=%u", cpp_snap.InEax);
	}

	std::printf("%s: %d checks, %d failures\n", Failures ? "FAIL" : "PASS", Checks, Failures);
	return Failures ? 1 : 0;
}
