// Differential test: `Instance_Class` from TIBERIANDAWN/DDE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped `Instance_Class` over the DDEML recorder
// stub in `cpp/extracted/dde_td`; the Rust side is `rust/cnc_dde_td_td`. Both
// are driven with the same static `id_inst`, the same handle
// sentinels and the same configured DDEML results, and both record
// every `DdeConnect`/`DdeDisconnect`/`DdeClientTransaction`/
// `DdeUninitialize` call. The harness compares returns, fields, the
// statics and the two recorder snapshots, then pins the shipped
// behaviour on the C++ side:
//
//   the constructor touches no field (`DDE.CPP:81-86`, the real
//   `DdeInitialize` path is `#if (0)`);
//   `Enable_Callback` echoes its flag into static `process_pokes`
//   (`DDE.CPP:170-174`);
//   `Open_Poke_Connection` stores `DdeConnect(id_inst, name,
//   poke_topic, NULL)` and reports non-null (`DDE.CPP:254-268`);
//   `Poke_Server` is one transaction with `CF_TEXT` (1),
//   `XTYP_POKE` (0x0190) and a 60000 ms timeout (`DDE.CPP:317-334`);
//   `Close_Poke_Connection` disconnects and clears, or returns
//   `TRUE` with no handle (`DDE.CPP:286-296`);
//   `Test_Server_Running` is open-then-close (`DDE.CPP:225-234`);
//   `dde_callback`'s live body returns `NULL` (`DDE.CPP:361-373`);
//   the destructor is `DdeUninitialize(id_inst)` (`DDE.CPP:148-151`).
//
// C++ objects are placement-constructed over zeroed storage so
// untouched fields read 0 on both sides.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL \
//     -Icpp/extracted/dde_td -isystem cpp/win32shim \
//     cpp/harness/dde_td_diff.cpp cpp/extracted/dde_td/dde_td.cpp \
//     cpp/extracted/dde_td/ddestub_td.cpp \
//     rust/target/release/libcnc_dde_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_dde_td_td_diff && /tmp/cnc_dde_td_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define protected public
#include "dde_td.h"
#undef protected

extern "C" {
void *cnc_dde_td_create(const char *name1, const char *name2);
void cnc_dde_td_destroy(void *instance);
int cnc_dde_td_enable_callback(void *instance, int flag);
int cnc_dde_td_test_server_running(void *instance, void *name);
int cnc_dde_td_open_poke_connection(void *instance, void *name);
int cnc_dde_td_close_poke_connection(void *instance);
int cnc_dde_td_poke_server(void *instance, unsigned char *data, unsigned long length);
void *cnc_dde_td_dde_callback(unsigned dde_event, unsigned u_fmt, void *hconv,
	void *hsz1, void *hsz2, void *hdata, unsigned long data1,
	unsigned long data2);
unsigned long cnc_dde_td_id_inst_get(void);
void cnc_dde_td_id_inst_set(unsigned long value);
int cnc_dde_td_process_pokes_get(void);
void cnc_dde_td_process_pokes_set(int value);
const char *cnc_dde_td_ascii_name_get(void);
const void *cnc_dde_td_record_get(void);
void cnc_dde_td_record_reset(void);
void cnc_dde_td_connect_result_set(void *handle);
void cnc_dde_td_transact_result_set(void *result);
void cnc_dde_td_disconnect_result_set(int result);
void cnc_dde_td_uninit_result_set(int result);
void *cnc_dde_td_get_conv_handle(void *instance);
void cnc_dde_td_set_conv_handle(void *instance, void *handle);
void *cnc_dde_td_get_poke_topic(void *instance);
void cnc_dde_td_set_poke_topic(void *instance, void *topic);
void *cnc_dde_td_get_poke_item(void *instance);
void cnc_dde_td_set_poke_item(void *instance, void *item);
void *cnc_dde_td_get_local_name(void *instance);
void cnc_dde_td_set_local_name(void *instance, void *name);
void *cnc_dde_td_get_remote_name(void *instance);
void cnc_dde_td_set_remote_name(void *instance, void *name);
void *cnc_dde_td_get_system_topic(void *instance);
void cnc_dde_td_set_system_topic(void *instance, void *topic);
void *cnc_dde_td_get_instance_handle(void *instance);
void cnc_dde_td_set_instance_handle(void *instance, void *handle);
void *cnc_dde_td_get_hwnd(void *instance);
void cnc_dde_td_set_hwnd(void *instance, void *hwnd);
int cnc_dde_td_get_dde_error(void *instance);
void cnc_dde_td_set_dde_error(void *instance, int error);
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

static void *Sentinel(unsigned long v)
{
	return reinterpret_cast<void *>(static_cast<uintptr_t>(v));
}

/* Compare the C++ recorder against the Rust recorder field by field. */
static void CompareRecorders(const char *where)
{
	const CNC_DDE_TD_Record *cpp_rec = CNC_DDE_TD_Record_Get();
	const CNC_DDE_TD_Record *rs_rec =
		reinterpret_cast<const CNC_DDE_TD_Record *>(cnc_dde_td_record_get());
	CHECK(cpp_rec->UninitCalls == rs_rec->UninitCalls,
		"%s UninitCalls cpp=%d rs=%d", where, cpp_rec->UninitCalls, rs_rec->UninitCalls);
	CHECK(cpp_rec->UninitId == rs_rec->UninitId,
		"%s UninitId cpp=%lu rs=%lu", where, cpp_rec->UninitId, rs_rec->UninitId);
	CHECK(cpp_rec->UninitResult == rs_rec->UninitResult,
		"%s UninitResult cpp=%d rs=%d", where, cpp_rec->UninitResult, rs_rec->UninitResult);
	CHECK(cpp_rec->ConnectCalls == rs_rec->ConnectCalls,
		"%s ConnectCalls cpp=%d rs=%d", where, cpp_rec->ConnectCalls, rs_rec->ConnectCalls);
	CHECK(cpp_rec->ConnectId == rs_rec->ConnectId,
		"%s ConnectId cpp=%lu rs=%lu", where, cpp_rec->ConnectId, rs_rec->ConnectId);
	CHECK(cpp_rec->ConnectName == rs_rec->ConnectName,
		"%s ConnectName cpp=%p rs=%p", where, cpp_rec->ConnectName, rs_rec->ConnectName);
	CHECK(cpp_rec->ConnectTopic == rs_rec->ConnectTopic,
		"%s ConnectTopic cpp=%p rs=%p", where, cpp_rec->ConnectTopic, rs_rec->ConnectTopic);
	CHECK(cpp_rec->ConnectContext == rs_rec->ConnectContext,
		"%s ConnectContext cpp=%p rs=%p", where, cpp_rec->ConnectContext, rs_rec->ConnectContext);
	CHECK(cpp_rec->ConnectResult == rs_rec->ConnectResult,
		"%s ConnectResult cpp=%p rs=%p", where, cpp_rec->ConnectResult, rs_rec->ConnectResult);
	CHECK(cpp_rec->DisconnectCalls == rs_rec->DisconnectCalls,
		"%s DisconnectCalls cpp=%d rs=%d", where, cpp_rec->DisconnectCalls,
		rs_rec->DisconnectCalls);
	CHECK(cpp_rec->DisconnectHandle == rs_rec->DisconnectHandle,
		"%s DisconnectHandle cpp=%p rs=%p", where, cpp_rec->DisconnectHandle,
		rs_rec->DisconnectHandle);
	CHECK(cpp_rec->DisconnectResult == rs_rec->DisconnectResult,
		"%s DisconnectResult cpp=%d rs=%d", where, cpp_rec->DisconnectResult,
		rs_rec->DisconnectResult);
	CHECK(cpp_rec->TransactCalls == rs_rec->TransactCalls,
		"%s TransactCalls cpp=%d rs=%d", where, cpp_rec->TransactCalls, rs_rec->TransactCalls);
	CHECK(cpp_rec->TransactLen == rs_rec->TransactLen,
		"%s TransactLen cpp=%lu rs=%lu", where, cpp_rec->TransactLen, rs_rec->TransactLen);
	CHECK(cpp_rec->TransactConv == rs_rec->TransactConv,
		"%s TransactConv cpp=%p rs=%p", where, cpp_rec->TransactConv, rs_rec->TransactConv);
	CHECK(cpp_rec->TransactTopic == rs_rec->TransactTopic,
		"%s TransactTopic cpp=%p rs=%p", where, cpp_rec->TransactTopic, rs_rec->TransactTopic);
	CHECK(cpp_rec->TransactFormat == rs_rec->TransactFormat,
		"%s TransactFormat cpp=%u rs=%u", where, cpp_rec->TransactFormat, rs_rec->TransactFormat);
	CHECK(cpp_rec->TransactType == rs_rec->TransactType,
		"%s TransactType cpp=%u rs=%u", where, cpp_rec->TransactType, rs_rec->TransactType);
	CHECK(cpp_rec->TransactTimeout == rs_rec->TransactTimeout,
		"%s TransactTimeout cpp=%lu rs=%lu", where, cpp_rec->TransactTimeout,
		rs_rec->TransactTimeout);
	CHECK(cpp_rec->TransactResult == rs_rec->TransactResult,
		"%s TransactResult cpp=%p rs=%p", where, cpp_rec->TransactResult, rs_rec->TransactResult);
	CHECK(cpp_rec->TransactDataLen == rs_rec->TransactDataLen,
		"%s TransactDataLen cpp=%d rs=%d", where, cpp_rec->TransactDataLen,
		rs_rec->TransactDataLen);
	CHECK(std::memcmp(cpp_rec->TransactData, rs_rec->TransactData,
			sizeof(cpp_rec->TransactData)) == 0,
		"%s TransactData differs", where);
}

static void ResetBoth(unsigned long id_inst)
{
	CNC_DDE_TD_Record_Reset();
	cnc_dde_td_record_reset();
	Instance_Class::id_inst = id_inst;
	cnc_dde_td_id_inst_set(id_inst);
}

static void CompareFields(Instance_Class *cpp_inst, void *rs_inst, const char *where)
{
	CHECK(cpp_inst->conv_handle == cnc_dde_td_get_conv_handle(rs_inst),
		"%s conv_handle cpp=%p rs=%p", where, cpp_inst->conv_handle,
		cnc_dde_td_get_conv_handle(rs_inst));
	CHECK(cpp_inst->poke_topic == cnc_dde_td_get_poke_topic(rs_inst),
		"%s poke_topic cpp=%p rs=%p", where, cpp_inst->poke_topic,
		cnc_dde_td_get_poke_topic(rs_inst));
	CHECK(cpp_inst->poke_item == cnc_dde_td_get_poke_item(rs_inst),
		"%s poke_item cpp=%p rs=%p", where, cpp_inst->poke_item,
		cnc_dde_td_get_poke_item(rs_inst));
	CHECK(cpp_inst->local_name == cnc_dde_td_get_local_name(rs_inst),
		"%s local_name cpp=%p rs=%p", where, cpp_inst->local_name,
		cnc_dde_td_get_local_name(rs_inst));
	CHECK(cpp_inst->remote_name == cnc_dde_td_get_remote_name(rs_inst),
		"%s remote_name cpp=%p rs=%p", where, cpp_inst->remote_name,
		cnc_dde_td_get_remote_name(rs_inst));
	CHECK(cpp_inst->system_topic == cnc_dde_td_get_system_topic(rs_inst),
		"%s system_topic cpp=%p rs=%p", where, cpp_inst->system_topic,
		cnc_dde_td_get_system_topic(rs_inst));
	CHECK(cpp_inst->instance == cnc_dde_td_get_instance_handle(rs_inst),
		"%s instance cpp=%p rs=%p", where, cpp_inst->instance,
		cnc_dde_td_get_instance_handle(rs_inst));
	CHECK(cpp_inst->hwnd == cnc_dde_td_get_hwnd(rs_inst),
		"%s hwnd cpp=%p rs=%p", where, cpp_inst->hwnd, cnc_dde_td_get_hwnd(rs_inst));
	CHECK(cpp_inst->dde_error == cnc_dde_td_get_dde_error(rs_inst),
		"%s dde_error cpp=%d rs=%d", where, cpp_inst->dde_error,
		cnc_dde_td_get_dde_error(rs_inst));
	CHECK((unsigned long)Instance_Class::id_inst == cnc_dde_td_id_inst_get(),
		"%s id_inst cpp=%lu rs=%lu", where, (unsigned long)Instance_Class::id_inst,
		cnc_dde_td_id_inst_get());
	CHECK((int)Instance_Class::process_pokes == cnc_dde_td_process_pokes_get(),
		"%s process_pokes cpp=%d rs=%d", where, (int)Instance_Class::process_pokes,
		cnc_dde_td_process_pokes_get());
	CHECK(std::memcmp(Instance_Class::ascii_name, cnc_dde_td_ascii_name_get(), 32) == 0,
		"%s ascii_name differs", where);
}

int main()
{
	/* Constants pinned from the shipped headers. */
	CHECK(DDE_ADVISE_CONNECT == -1, "DDE_ADVISE_CONNECT=%d", DDE_ADVISE_CONNECT);
	CHECK(DDE_ADVISE_DISCONNECT == -2, "DDE_ADVISE_DISCONNECT=%d", DDE_ADVISE_DISCONNECT);
	CHECK(CF_TEXT == 1, "CF_TEXT=%d", CF_TEXT);
	CHECK(XTYP_POKE == 0x0190, "XTYP_POKE=%x", XTYP_POKE);

	/* --- construction: the shipped body touches no field --- */
	alignas(Instance_Class) unsigned char cpp_storage[sizeof(Instance_Class)];
	std::memset(cpp_storage, 0, sizeof(cpp_storage));
	Instance_Class *cpp_inst = new (cpp_storage) Instance_Class(
		reinterpret_cast<LPSTR>(const_cast<char *>("REDALERT")),
		reinterpret_cast<LPSTR>(const_cast<char *>("WCHAT")));
	void *rs_inst = cnc_dde_td_create("REDALERT", "WCHAT");
	CHECK(cpp_inst != nullptr && rs_inst != nullptr, "create returned null");
	ResetBoth(0x1234);
	Instance_Class::process_pokes = FALSE;
	cnc_dde_td_process_pokes_set(FALSE);
	CHECK(cpp_inst->conv_handle == nullptr && cpp_inst->dde_error == FALSE &&
			cpp_inst->local_name == nullptr && cpp_inst->remote_name == nullptr &&
			cpp_inst->poke_topic == nullptr && cpp_inst->poke_item == nullptr &&
			cpp_inst->system_topic == nullptr && cpp_inst->instance == nullptr &&
			cpp_inst->hwnd == nullptr,
		"shipped ctor touched a field");
	bool ascii_zero = true;
	for (int i = 0; i < 32; i++) {
		if (Instance_Class::ascii_name[i] != 0) ascii_zero = false;
	}
	CHECK(ascii_zero, "shipped ctor wrote ascii_name");
	CompareFields(cpp_inst, rs_inst, "ctor");

	/* --- Enable_Callback echoes into the static --- */
	{
		int cpp_r = cpp_inst->Enable_Callback(TRUE);
		int rs_r = cnc_dde_td_enable_callback(rs_inst, TRUE);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "enable TRUE cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(Instance_Class::process_pokes == TRUE, "process_pokes not set");
		CompareFields(cpp_inst, rs_inst, "enable-true");
		cpp_r = cpp_inst->Enable_Callback(FALSE);
		rs_r = cnc_dde_td_enable_callback(rs_inst, FALSE);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "enable FALSE cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(Instance_Class::process_pokes == FALSE, "process_pokes not cleared");
		CompareFields(cpp_inst, rs_inst, "enable-false");
	}

	/* --- Open_Poke_Connection success --- */
	cpp_inst->poke_topic = Sentinel(0xB0);
	cnc_dde_td_set_poke_topic(rs_inst, Sentinel(0xB0));
	ResetBoth(0x1234);
	CNC_DDE_TD_Connect_Result_Set(Sentinel(0xC0FFEE));
	cnc_dde_td_connect_result_set(Sentinel(0xC0FFEE));
	{
		int cpp_r = cpp_inst->Open_Poke_Connection(Sentinel(0xB1));
		int rs_r = cnc_dde_td_open_poke_connection(rs_inst, Sentinel(0xB1));
		CHECK(cpp_r == TRUE && rs_r == TRUE, "open cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(cpp_inst->conv_handle == Sentinel(0xC0FFEE), "open stored handle");
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->ConnectCalls == 1 && rec->ConnectId == 0x1234 &&
				rec->ConnectName == Sentinel(0xB1) &&
				rec->ConnectTopic == Sentinel(0xB0) && rec->ConnectContext == nullptr,
			"shipped DdeConnect args id=%lu name=%p topic=%p ctx=%p calls=%d",
			rec->ConnectId, rec->ConnectName, rec->ConnectTopic, rec->ConnectContext,
			rec->ConnectCalls);
		CompareFields(cpp_inst, rs_inst, "open-ok");
		CompareRecorders("open-ok");
	}

	/* --- Poke_Server success and failure --- */
	{
		unsigned char data[6] = {0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02};
		ResetBoth(0x1234);
		CNC_DDE_TD_Transact_Result_Set(Sentinel(0xD0));
		cnc_dde_td_transact_result_set(Sentinel(0xD0));
		int cpp_r = cpp_inst->Poke_Server(data, 6);
		int rs_r = cnc_dde_td_poke_server(rs_inst, data, 6);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "poke cpp=%d rs=%d", cpp_r, rs_r);
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->TransactCalls == 1 && rec->TransactLen == 6 &&
				rec->TransactConv == Sentinel(0xC0FFEE) &&
				rec->TransactTopic == Sentinel(0xB0) &&
				rec->TransactFormat == (unsigned)CF_TEXT &&
				rec->TransactType == (unsigned)XTYP_POKE &&
				rec->TransactTimeout == 60UL * 1000UL &&
				std::memcmp(rec->TransactData, data, 6) == 0,
			"shipped transaction len=%lu conv=%p topic=%p fmt=%u type=%u timeout=%lu",
			rec->TransactLen, rec->TransactConv, rec->TransactTopic, rec->TransactFormat,
			rec->TransactType, rec->TransactTimeout);
		CompareRecorders("poke-ok");
		ResetBoth(0x1234);
		cpp_r = cpp_inst->Poke_Server(data, 6);
		rs_r = cnc_dde_td_poke_server(rs_inst, data, 6);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "poke-fail cpp=%d rs=%d", cpp_r, rs_r);
		CompareRecorders("poke-fail");
	}

	/* --- Close_Poke_Connection with and without a handle --- */
	ResetBoth(0x1234);
	CNC_DDE_TD_Disconnect_Result_Set(TRUE);
	cnc_dde_td_disconnect_result_set(TRUE);
	{
		int cpp_r = cpp_inst->Close_Poke_Connection();
		int rs_r = cnc_dde_td_close_poke_connection(rs_inst);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "close cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(cpp_inst->conv_handle == nullptr, "close did not clear handle");
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->DisconnectCalls == 1 && rec->DisconnectHandle == Sentinel(0xC0FFEE),
			"shipped disconnect handle=%p calls=%d", rec->DisconnectHandle,
			rec->DisconnectCalls);
		CompareFields(cpp_inst, rs_inst, "close-ok");
		CompareRecorders("close-ok");
	}
	ResetBoth(0x1234);
	{
		int cpp_r = cpp_inst->Close_Poke_Connection();
		int rs_r = cnc_dde_td_close_poke_connection(rs_inst);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "close-empty cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(CNC_DDE_TD_Record_Get()->DisconnectCalls == 0, "close-empty disconnected");
		CompareRecorders("close-empty");
	}

	/* --- Test_Server_Running success and failure --- */
	ResetBoth(0x1234);
	CNC_DDE_TD_Connect_Result_Set(Sentinel(0xC1));
	cnc_dde_td_connect_result_set(Sentinel(0xC1));
	CNC_DDE_TD_Disconnect_Result_Set(TRUE);
	cnc_dde_td_disconnect_result_set(TRUE);
	{
		int cpp_r = cpp_inst->Test_Server_Running(Sentinel(0xB2));
		int rs_r = cnc_dde_td_test_server_running(rs_inst, Sentinel(0xB2));
		CHECK(cpp_r == TRUE && rs_r == TRUE, "test-ok cpp=%d rs=%d", cpp_r, rs_r);
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->ConnectCalls == 1 && rec->DisconnectCalls == 1 &&
				rec->DisconnectHandle == Sentinel(0xC1) &&
				cpp_inst->conv_handle == nullptr,
			"shipped test-ok connect=%d disconnect=%d handle=%p conv=%p",
			rec->ConnectCalls, rec->DisconnectCalls, rec->DisconnectHandle,
			cpp_inst->conv_handle);
		CompareFields(cpp_inst, rs_inst, "test-ok");
		CompareRecorders("test-ok");
	}
	ResetBoth(0x1234);
	{
		int cpp_r = cpp_inst->Test_Server_Running(Sentinel(0xB2));
		int rs_r = cnc_dde_td_test_server_running(rs_inst, Sentinel(0xB2));
		CHECK(cpp_r == FALSE && rs_r == FALSE, "test-fail cpp=%d rs=%d", cpp_r, rs_r);
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->ConnectCalls == 1 && rec->DisconnectCalls == 0,
			"shipped test-fail connect=%d disconnect=%d", rec->ConnectCalls,
			rec->DisconnectCalls);
		CompareRecorders("test-fail");
	}

	/* --- Open failure leaves a null handle --- */
	ResetBoth(0x1234);
	{
		int cpp_r = cpp_inst->Open_Poke_Connection(Sentinel(0xB3));
		int rs_r = cnc_dde_td_open_poke_connection(rs_inst, Sentinel(0xB3));
		CHECK(cpp_r == FALSE && rs_r == FALSE, "open-fail cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(cpp_inst->conv_handle == nullptr, "open-fail stored a handle");
		CompareFields(cpp_inst, rs_inst, "open-fail");
		CompareRecorders("open-fail");
	}

	/* --- dde_callback: the live body returns NULL --- */
	{
		unsigned events[] = {0, 1, 0x0190, 0xFFFF};
		for (unsigned i = 0; i < sizeof(events) / sizeof(events[0]); i++) {
			void *cpp_r = Instance_Class::dde_callback(events[i], CF_TEXT,
				Sentinel(0xA1), Sentinel(0xA2), Sentinel(0xA3), Sentinel(0xA4), 111, 222);
			void *rs_r = cnc_dde_td_dde_callback(events[i], CF_TEXT,
				Sentinel(0xA1), Sentinel(0xA2), Sentinel(0xA3), Sentinel(0xA4), 111, 222);
			CHECK(cpp_r == nullptr && rs_r == nullptr,
				"dde_callback event=%u cpp=%p rs=%p", events[i], cpp_r, rs_r);
		}
	}

	/* --- destructor: DdeUninitialize(id_inst) --- */
	ResetBoth(0x5678);
	cpp_inst->~Instance_Class();
	cnc_dde_td_destroy(rs_inst);
	{
		const CNC_DDE_TD_Record *rec = CNC_DDE_TD_Record_Get();
		CHECK(rec->UninitCalls == 1 && rec->UninitId == 0x5678,
			"shipped uninit calls=%d id=%lu", rec->UninitCalls, rec->UninitId);
		CompareRecorders("destroy");
	}

	std::printf("dde_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
