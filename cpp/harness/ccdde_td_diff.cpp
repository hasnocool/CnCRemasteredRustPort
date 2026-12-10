// Differential test: `DDEServerClass` from TIBERIANDAWN/CCDDE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped `DDEServerClass` over the closure stub
// in `cpp/extracted/ccdde_td` (DDEML recorders, `Instance_Class`'s
// shipped live bodies, flattened `TimerClass`, `CCDebugString`
// recorder); the Rust side is `rust/cnc_ccdde`. Both are driven with
// the same packets, timer ticks and configured DDEML results, and
// both record every debug string and DDEML call. The harness
// compares returns, fields, the globals and the two recorder
// snapshots, then pins the shipped behaviour on the C++ side:
//
//   the constructor nulls `MPlayerGameInfo`, allocates
//   `DDE_Class = new Instance_Class("CONQUER", "WCHAT")`, enables
//   the callback, sets `IsEnabled` and sets `CC95AlreadyRunning`
//   when the trial connect succeeds (`CCDDE.CPP:112-127`);
//   `Callback`: advisories -1/-2 return `TRUE`, other negatives
//   `FALSE`; under two ints is invalid; start-game copies the
//   payload, null-terminates it, records its length and zeroes the
//   heartbeat; heart-beat stamps `GameTimer.Time()` only when
//   `GameTimerInUse`; tickle/unrecognised are debug-only; every
//   well-formed packet returns `TRUE` (`CCDDE.CPP:219-309`);
//   `Delete_MPlayer_Game_Info` nulls the pointer, not the length
//   (`CCDDE.CPP:338-346`);
//   `Send_Data_To_DDE_Server` frames network-order length
//   (`length + 8`) and type ints ahead of the payload and pokes
//   (`CCDDE.CPP:380-417`).
//
// C++ heap objects are placement-constructed over zeroed storage;
// the global `DDEServer` already constructed at startup is compared
// against the Rust global after `cnc_ccdde_td_global_server_init()`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL \
//     -Icpp/extracted/ccdde_td -isystem cpp/win32shim \
//     cpp/harness/ccdde_td_diff.cpp cpp/extracted/ccdde_td/ccdde_td.cpp \
//     cpp/extracted/ccdde_td/ccddestub_td.cpp \
//     rust/target/release/libcnc_ccdde_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ccdde_td_td_diff && /tmp/cnc_ccdde_td_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define private public
#define protected public
#include "ccdde_td.h"
#undef private
#undef protected

/* Defined in CCDDE.CPP without a header declaration. */
extern Instance_Class *DDE_Class;
extern BOOL CC95AlreadyRunning;
BOOL CALLBACK DDE_Callback(unsigned char *data, int32_t length);

extern "C" {
void *cnc_ccdde_td_create(void);
void cnc_ccdde_td_destroy(void *server);
void *cnc_ccdde_td_global_server_init(void);
void *cnc_ccdde_td_global_server(void);
int cnc_ccdde_td_callback(void *server, unsigned char *data, int32_t length);
int cnc_ccdde_td_dde_callback(unsigned char *data, int32_t length);
void cnc_ccdde_td_enable(void *server);
void cnc_ccdde_td_disable(void *server);
char *cnc_ccdde_td_get_mplayer_game_info(void *server);
int cnc_ccdde_td_get_mplayer_game_info_length(void *server);
void cnc_ccdde_td_delete_mplayer_game_info(void *server);
int cnc_ccdde_td_time_since_heartbeat(void *server);
int cnc_ccdde_td_send_data_to_dde_server(char *data, int length, int packet_type);
void *cnc_ccdde_td_instance_create(const char *name1, const char *name2);
void cnc_ccdde_td_instance_destroy(void *instance);
void *cnc_ccdde_td_dde_class_get(void);
void cnc_ccdde_td_dde_class_set(void *value);
int cnc_ccdde_td_cc95_already_running_get(void);
void cnc_ccdde_td_cc95_already_running_set(int value);
void *cnc_ccdde_td_main_window_get(void);
void cnc_ccdde_td_main_window_set(void *value);
int cnc_ccdde_td_game_timer_in_use_get(void);
void cnc_ccdde_td_game_timer_in_use_set(int value);
int32_t cnc_ccdde_td_game_timer_started_get(void);
void cnc_ccdde_td_game_timer_started_set(int32_t value);
int32_t cnc_ccdde_td_game_timer_accumulated_get(void);
void cnc_ccdde_td_game_timer_accumulated_set(int32_t value);
unsigned cnc_ccdde_td_game_timer_tick_type_get(void);
uint32_t cnc_ccdde_td_id_inst_get(void);
void cnc_ccdde_td_id_inst_set(uint32_t value);
int cnc_ccdde_td_process_pokes_get(void);
const char *cnc_ccdde_td_ascii_name_get(void);
const void *cnc_ccdde_td_record_get(void);
void cnc_ccdde_td_record_reset(void);
void cnc_ccdde_td_connect_result_set(void *handle);
void cnc_ccdde_td_transact_result_set(void *result);
void cnc_ccdde_td_disconnect_result_set(int result);
void cnc_ccdde_td_uninit_result_set(int result);
void cnc_ccdde_td_timer_ticks_set(int32_t ticks);
int cnc_ccdde_td_get_is_enabled(void *server);
void cnc_ccdde_td_set_is_enabled(void *server, int value);
int cnc_ccdde_td_get_last_heartbeat(void *server);
void cnc_ccdde_td_set_last_heartbeat(void *server, int value);
int cnc_ccdde_td_get_info_length(void *server);
void cnc_ccdde_td_set_info_length(void *server, int value);
char *cnc_ccdde_td_get_info_ptr(void *server);
void cnc_ccdde_td_set_info_ptr(void *server, char *value);
void *cnc_ccdde_td_instance_get_conv_handle(void *instance);
void cnc_ccdde_td_instance_set_conv_handle(void *instance, void *handle);
void *cnc_ccdde_td_instance_get_poke_topic(void *instance);
void cnc_ccdde_td_instance_set_poke_topic(void *instance, void *topic);
void *cnc_ccdde_td_instance_get_remote_name(void *instance);
void cnc_ccdde_td_instance_set_remote_name(void *instance, void *name);
void *cnc_ccdde_td_instance_get_local_name(void *instance);
void cnc_ccdde_td_instance_set_local_name(void *instance, void *name);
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

static const CNC_CCDDE_TD_Record *RsRecord()
{
	return reinterpret_cast<const CNC_CCDDE_TD_Record *>(cnc_ccdde_td_record_get());
}

static void CompareRecorders(const char *where)
{
	const CNC_CCDDE_TD_Record *cpp_rec = CNC_CCDDE_TD_Record_Get();
	const CNC_CCDDE_TD_Record *rs_rec = RsRecord();
	CHECK(cpp_rec->DebugCalls == rs_rec->DebugCalls,
		"%s DebugCalls cpp=%d rs=%d", where, cpp_rec->DebugCalls, rs_rec->DebugCalls);
	CHECK(std::memcmp(cpp_rec->DebugMsgs, rs_rec->DebugMsgs, sizeof(cpp_rec->DebugMsgs)) == 0,
		"%s DebugMsgs differ", where);
	CHECK(cpp_rec->UninitCalls == rs_rec->UninitCalls,
		"%s UninitCalls cpp=%d rs=%d", where, cpp_rec->UninitCalls, rs_rec->UninitCalls);
	CHECK(cpp_rec->UninitId == rs_rec->UninitId,
		"%s UninitId cpp=%u rs=%u", where, cpp_rec->UninitId, rs_rec->UninitId);
	CHECK(cpp_rec->ConnectCalls == rs_rec->ConnectCalls,
		"%s ConnectCalls cpp=%d rs=%d", where, cpp_rec->ConnectCalls, rs_rec->ConnectCalls);
	CHECK(cpp_rec->ConnectId == rs_rec->ConnectId,
		"%s ConnectId cpp=%u rs=%u", where, cpp_rec->ConnectId, rs_rec->ConnectId);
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
		"%s TransactLen cpp=%u rs=%u", where, cpp_rec->TransactLen, rs_rec->TransactLen);
	CHECK(cpp_rec->TransactConv == rs_rec->TransactConv,
		"%s TransactConv cpp=%p rs=%p", where, cpp_rec->TransactConv, rs_rec->TransactConv);
	CHECK(cpp_rec->TransactTopic == rs_rec->TransactTopic,
		"%s TransactTopic cpp=%p rs=%p", where, cpp_rec->TransactTopic, rs_rec->TransactTopic);
	CHECK(cpp_rec->TransactFormat == rs_rec->TransactFormat,
		"%s TransactFormat cpp=%u rs=%u", where, cpp_rec->TransactFormat, rs_rec->TransactFormat);
	CHECK(cpp_rec->TransactType == rs_rec->TransactType,
		"%s TransactType cpp=%u rs=%u", where, cpp_rec->TransactType, rs_rec->TransactType);
	CHECK(cpp_rec->TransactTimeout == rs_rec->TransactTimeout,
		"%s TransactTimeout cpp=%u rs=%u", where, cpp_rec->TransactTimeout,
		rs_rec->TransactTimeout);
	CHECK(cpp_rec->TransactResult == rs_rec->TransactResult,
		"%s TransactResult cpp=%p rs=%p", where, cpp_rec->TransactResult, rs_rec->TransactResult);
	CHECK(cpp_rec->TransactDataLen == rs_rec->TransactDataLen,
		"%s TransactDataLen cpp=%d rs=%d", where, cpp_rec->TransactDataLen,
		rs_rec->TransactDataLen);
	CHECK(std::memcmp(cpp_rec->TransactData, rs_rec->TransactData,
			sizeof(cpp_rec->TransactData)) == 0,
		"%s TransactData differs", where);
	CHECK(cpp_rec->InstCtorCalls == rs_rec->InstCtorCalls,
		"%s InstCtorCalls cpp=%d rs=%d", where, cpp_rec->InstCtorCalls, rs_rec->InstCtorCalls);
	CHECK(std::memcmp(cpp_rec->InstCtorName1, rs_rec->InstCtorName1,
			sizeof(cpp_rec->InstCtorName1)) == 0,
		"%s InstCtorName1 differs", where);
	CHECK(std::memcmp(cpp_rec->InstCtorName2, rs_rec->InstCtorName2,
			sizeof(cpp_rec->InstCtorName2)) == 0,
		"%s InstCtorName2 differs", where);
	CHECK(cpp_rec->EnableCbCalls == rs_rec->EnableCbCalls,
		"%s EnableCbCalls cpp=%d rs=%d", where, cpp_rec->EnableCbCalls, rs_rec->EnableCbCalls);
	CHECK(cpp_rec->EnableCbLast == rs_rec->EnableCbLast,
		"%s EnableCbLast cpp=%d rs=%d", where, cpp_rec->EnableCbLast, rs_rec->EnableCbLast);
	CHECK(cpp_rec->TimerTicks == rs_rec->TimerTicks,
		"%s TimerTicks cpp=%d rs=%d", where, cpp_rec->TimerTicks, rs_rec->TimerTicks);
}

static void ResetBoth()
{
	CNC_CCDDE_TD_Record_Reset();
	cnc_ccdde_td_record_reset();
}

static void CompareServer(DDEServerClass *cpp_srv, void *rs_srv, const char *where)
{
	CHECK(cpp_srv->IsEnabled == cnc_ccdde_td_get_is_enabled(rs_srv),
		"%s IsEnabled cpp=%d rs=%d", where, cpp_srv->IsEnabled,
		cnc_ccdde_td_get_is_enabled(rs_srv));
	CHECK(cpp_srv->LastHeartbeat == cnc_ccdde_td_get_last_heartbeat(rs_srv),
		"%s LastHeartbeat cpp=%d rs=%d", where, cpp_srv->LastHeartbeat,
		cnc_ccdde_td_get_last_heartbeat(rs_srv));
	CHECK(cpp_srv->MPlayerGameInfoLength == cnc_ccdde_td_get_info_length(rs_srv),
		"%s InfoLength cpp=%d rs=%d", where, cpp_srv->MPlayerGameInfoLength,
		cnc_ccdde_td_get_info_length(rs_srv));
	CHECK(cpp_srv->Get_MPlayer_Game_Info_Length() ==
			cnc_ccdde_td_get_mplayer_game_info_length(rs_srv),
		"%s GetInfoLength cpp=%d rs=%d", where, cpp_srv->Get_MPlayer_Game_Info_Length(),
		cnc_ccdde_td_get_mplayer_game_info_length(rs_srv));
	char *cpp_info = cpp_srv->Get_MPlayer_Game_Info();
	char *rs_info = cnc_ccdde_td_get_mplayer_game_info(rs_srv);
	CHECK((cpp_info == nullptr) == (rs_info == nullptr),
		"%s InfoNull cpp=%p rs=%p", where, cpp_info, rs_info);
	if (cpp_info && rs_info) {
		CHECK(std::memcmp(cpp_info, rs_info,
				cpp_srv->MPlayerGameInfoLength + 1) == 0,
			"%s InfoBytes differ", where);
	}
	CHECK((int)CC95AlreadyRunning == cnc_ccdde_td_cc95_already_running_get(),
		"%s CC95 cpp=%d rs=%d", where, (int)CC95AlreadyRunning,
		cnc_ccdde_td_cc95_already_running_get());
	CHECK((DDE_Class == nullptr) ==
			(cnc_ccdde_td_dde_class_get() == nullptr),
		"%s DDE_Class null differs", where);
	CHECK((int)Instance_Class::process_pokes == cnc_ccdde_td_process_pokes_get(),
		"%s process_pokes cpp=%d rs=%d", where, (int)Instance_Class::process_pokes,
		cnc_ccdde_td_process_pokes_get());
	CHECK((uint32_t)Instance_Class::id_inst == cnc_ccdde_td_id_inst_get(),
		"%s id_inst cpp=%u rs=%u", where, (uint32_t)Instance_Class::id_inst,
		cnc_ccdde_td_id_inst_get());
}

static unsigned long BuildPacket(unsigned char *buf, const unsigned char *payload,
	unsigned long payload_len, unsigned packet_type)
{
	unsigned total = (unsigned)(payload_len + 2 * sizeof(int));
	unsigned *ints = reinterpret_cast<unsigned *>(buf);
	ints[0] = htonl(total);
	ints[1] = htonl(packet_type);
	if (payload_len) {
		std::memcpy(buf + 2 * sizeof(int), payload, payload_len);
	}
	return total;
}

int main()
{
	/* Enum pins from CCDDE.H. */
	CHECK(DDEServerClass::DDE_PACKET_START_MPLAYER_GAME == 0, "START=%d",
		DDEServerClass::DDE_PACKET_START_MPLAYER_GAME);
	CHECK(DDEServerClass::DDE_PACKET_GAME_RESULTS == 1, "RESULTS=%d",
		DDEServerClass::DDE_PACKET_GAME_RESULTS);
	CHECK(DDEServerClass::DDE_PACKET_HEART_BEAT == 2, "HEART=%d",
		DDEServerClass::DDE_PACKET_HEART_BEAT);
	CHECK(DDEServerClass::DDE_TICKLE == 3, "TICKLE=%d", DDEServerClass::DDE_TICKLE);
	CHECK(DDEServerClass::DDE_CONNECTION_FAILED == 4, "FAILED=%d",
		DDEServerClass::DDE_CONNECTION_FAILED);
	CHECK(DDE_ADVISE_CONNECT == -1 && DDE_ADVISE_DISCONNECT == -2, "advise consts");

	/* --- global server: shipped startup ctor vs Rust global init --- */
	ResetBoth();
	CC95AlreadyRunning = FALSE;
	cnc_ccdde_td_cc95_already_running_set(FALSE);
	Instance_Class::id_inst = 0x77;
	cnc_ccdde_td_id_inst_set(0x77);
	{
		void *rs_global = cnc_ccdde_td_global_server_init();
		CHECK(rs_global == cnc_ccdde_td_global_server(), "global ptr differs");
		CHECK(DDEServer.IsEnabled == TRUE, "shipped global IsEnabled=%d",
			DDEServer.IsEnabled);
		CHECK(DDEServer.MPlayerGameInfo == nullptr, "shipped global info");
		CHECK(DDE_Class != nullptr, "shipped global DDE_Class null");
		const CNC_CCDDE_TD_Record *rec = CNC_CCDDE_TD_Record_Get();
		/* The shipped global constructed before main() with a zeroed
		** recorder, so its ctor tap is already spent; only the Rust
		** init is observable now. Compare fields, not the tap. */
		(void)rec;
		CompareServer(&DDEServer, rs_global, "global-init");
		const CNC_CCDDE_TD_Record *rs_rec = RsRecord();
		CHECK(std::strcmp(rs_rec->InstCtorName1, "CONQUER") == 0,
			"rs ctor name1=%s", rs_rec->InstCtorName1);
		CHECK(std::strcmp(rs_rec->InstCtorName2, "WCHAT") == 0,
			"rs ctor name2=%s", rs_rec->InstCtorName2);
		CHECK(rs_rec->EnableCbLast == TRUE, "rs ctor enable cb=%d", rs_rec->EnableCbLast);
	}

	/* --- heap server construction, trial connect fails --- */
	alignas(DDEServerClass) unsigned char cpp_storage[sizeof(DDEServerClass)];
	std::memset(cpp_storage, 0, sizeof(cpp_storage));
	ResetBoth();
	CC95AlreadyRunning = FALSE;
	cnc_ccdde_td_cc95_already_running_set(FALSE);
	Instance_Class::id_inst = 0x77;
	cnc_ccdde_td_id_inst_set(0x77);
	DDEServerClass *cpp_srv = new (cpp_storage) DDEServerClass();
	void *rs_srv = cnc_ccdde_td_create();
	CHECK(cpp_srv->MPlayerGameInfo == nullptr && cpp_srv->IsEnabled == TRUE,
		"shipped ctor info/enabled");
	CHECK(CC95AlreadyRunning == FALSE, "shipped ctor CC95 on failed connect");
	{
		const CNC_CCDDE_TD_Record *rec = CNC_CCDDE_TD_Record_Get();
		CHECK(rec->InstCtorCalls == 1 &&
				std::strcmp(rec->InstCtorName1, "CONQUER") == 0 &&
				std::strcmp(rec->InstCtorName2, "WCHAT") == 0 &&
				rec->EnableCbLast == TRUE && rec->ConnectCalls == 1,
			"shipped ctor tap calls=%d name1=%s name2=%s enable=%d connect=%d",
			rec->InstCtorCalls, rec->InstCtorName1, rec->InstCtorName2,
			rec->EnableCbLast, rec->ConnectCalls);
	}
	CompareServer(cpp_srv, rs_srv, "ctor-fail");
	CompareRecorders("ctor-fail");

	/* --- heap server construction, trial connect succeeds --- */
	{
		alignas(DDEServerClass) unsigned char storage2[sizeof(DDEServerClass)];
		std::memset(storage2, 0, sizeof(storage2));
		ResetBoth();
		CNC_CCDDE_TD_Connect_Result_Set(Sentinel(0xC1));
		cnc_ccdde_td_connect_result_set(Sentinel(0xC1));
		CNC_CCDDE_TD_Disconnect_Result_Set(TRUE);
		cnc_ccdde_td_disconnect_result_set(TRUE);
		CC95AlreadyRunning = FALSE;
		cnc_ccdde_td_cc95_already_running_set(FALSE);
		DDEServerClass *cpp2 = new (storage2) DDEServerClass();
		void *rs2 = cnc_ccdde_td_create();
		CHECK(CC95AlreadyRunning == TRUE, "shipped ctor CC95 on good connect");
		CompareServer(cpp2, rs2, "ctor-ok");
		CompareRecorders("ctor-ok");
		/* destroy the second pair: deletes info + global DDE_Class */
		ResetBoth();
		Instance_Class::id_inst = 0x99;
		cnc_ccdde_td_id_inst_set(0x99);
		cpp2->~DDEServerClass();
		cnc_ccdde_td_destroy(rs2);
		const CNC_CCDDE_TD_Record *rec = CNC_CCDDE_TD_Record_Get();
		CHECK(rec->UninitCalls == 1 && rec->UninitId == 0x99,
			"shipped destroy uninit calls=%d id=%u", rec->UninitCalls, rec->UninitId);
		CompareRecorders("destroy2");
		/* Re-point both globals at fresh instances for what follows:
		** the shipped dtor deleted DDE_Class on both sides. */
		DDE_Class = new Instance_Class(
			reinterpret_cast<LPSTR>(const_cast<char *>("CONQUER")),
			reinterpret_cast<LPSTR>(const_cast<char *>("WCHAT")));
		cnc_ccdde_td_dde_class_set(cnc_ccdde_td_instance_create("CONQUER", "WCHAT"));
		(void)storage2;
	}

	/* --- Enable/Disable --- */
	ResetBoth();
	cpp_srv->Disable();
	cnc_ccdde_td_disable(rs_srv);
	CHECK(cpp_srv->IsEnabled == FALSE, "shipped disable");
	CompareServer(cpp_srv, rs_srv, "disable");
	CompareRecorders("disable");
	ResetBoth();
	cpp_srv->Enable();
	cnc_ccdde_td_enable(rs_srv);
	CHECK(cpp_srv->IsEnabled == TRUE, "shipped enable");
	CompareServer(cpp_srv, rs_srv, "enable");
	CompareRecorders("enable");
	ResetBoth();
	cpp_srv->Enable();
	cnc_ccdde_td_enable(rs_srv);
	CHECK(CNC_CCDDE_TD_Record_Get()->EnableCbCalls == 0, "shipped re-enable not a no-op");
	CompareRecorders("enable-again");

	/* --- advisories --- */
	ResetBoth();
	{
		int cpp_r = cpp_srv->Callback(nullptr, DDE_ADVISE_CONNECT);
		int rs_r = cnc_ccdde_td_callback(rs_srv, nullptr, DDE_ADVISE_CONNECT);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "advise-connect cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - DDE advisory: client connect detected.") == 0,
			"shipped advise-connect msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareRecorders("advise-connect");
	}
	ResetBoth();
	{
		int cpp_r = cpp_srv->Callback(nullptr, DDE_ADVISE_DISCONNECT);
		int rs_r = cnc_ccdde_td_callback(rs_srv, nullptr, DDE_ADVISE_DISCONNECT);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "advise-disconnect cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - DDE advisory: client disconnect detected.") == 0,
			"shipped advise-disconnect msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareRecorders("advise-disconnect");
	}
	ResetBoth();
	{
		int cpp_r = cpp_srv->Callback(nullptr, -3);
		int rs_r = cnc_ccdde_td_callback(rs_srv, nullptr, -3);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "advise-unknown cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - DDE advisory: Unknown DDE advise type.") == 0,
			"shipped advise-unknown msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareRecorders("advise-unknown");
	}

	/* --- short packet --- */
	ResetBoth();
	{
		unsigned char buf[7] = {0};
		int cpp_r = cpp_srv->Callback(buf, 7);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, 7);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "short cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Received invalid packet.") == 0,
			"shipped short msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareRecorders("short");
	}

	/* --- start-game packet --- */
	{
		const unsigned char *payload =
			reinterpret_cast<const unsigned char *>("[MultiPlayer]\nSide=USSR\n");
		unsigned long plen = std::strlen(reinterpret_cast<const char *>(payload));
		unsigned char buf[64];
		unsigned long total = BuildPacket(buf, payload, plen,
			DDEServerClass::DDE_PACKET_START_MPLAYER_GAME);
		cpp_srv->LastHeartbeat = 999;
		cnc_ccdde_td_set_last_heartbeat(rs_srv, 999);
		ResetBoth();
		int cpp_r = cpp_srv->Callback(buf, (int32_t)total);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, (int32_t)total);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "start cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Received start game packet.") == 0,
			"shipped start msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CHECK(cpp_srv->MPlayerGameInfo != nullptr &&
				std::memcmp(cpp_srv->MPlayerGameInfo, payload, plen) == 0 &&
				cpp_srv->MPlayerGameInfo[plen] == 0 &&
				cpp_srv->MPlayerGameInfoLength == (int)plen &&
				cpp_srv->LastHeartbeat == 0,
			"shipped start state len=%d heartbeat=%d",
			cpp_srv->MPlayerGameInfoLength, cpp_srv->LastHeartbeat);
		CompareServer(cpp_srv, rs_srv, "start");
		CompareRecorders("start");
	}

	/* --- tickle --- */
	ResetBoth();
	{
		unsigned char buf[16];
		unsigned long total = BuildPacket(buf, nullptr, 0, DDEServerClass::DDE_TICKLE);
		int cpp_r = cpp_srv->Callback(buf, (int32_t)total);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, (int32_t)total);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "tickle cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Received 'tickle' packet.") == 0,
			"shipped tickle msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareServer(cpp_srv, rs_srv, "tickle");
		CompareRecorders("tickle");
	}

	/* --- heart-beat, timer in use --- */
	{
		unsigned char buf[16];
		unsigned long total = BuildPacket(buf, nullptr, 0,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		GameTimerInUse = true;
		cnc_ccdde_td_game_timer_in_use_set(TRUE);
		GameTimer.Accumulated = 0;
		GameTimer.Started = 1;
		cnc_ccdde_td_game_timer_accumulated_set(0);
		cnc_ccdde_td_game_timer_started_set(1);
		ResetBoth();
		CNC_CCDDE_TD_Timer_Ticks_Set(5000);
		cnc_ccdde_td_timer_ticks_set(5000);
		int cpp_r = cpp_srv->Callback(buf, (int32_t)total);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, (int32_t)total);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "beat cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Received heart beat packet.") == 0,
			"shipped beat msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CHECK(cpp_srv->LastHeartbeat == 5000, "shipped beat stamp=%d",
			cpp_srv->LastHeartbeat);
		CHECK(GameTimer.Accumulated == cnc_ccdde_td_game_timer_accumulated_get(),
			"beat accumulated cpp=%d rs=%d", GameTimer.Accumulated,
			cnc_ccdde_td_game_timer_accumulated_get());
		CHECK(GameTimer.Started == cnc_ccdde_td_game_timer_started_get(),
			"beat started cpp=%d rs=%d", GameTimer.Started,
			cnc_ccdde_td_game_timer_started_get());
		CompareServer(cpp_srv, rs_srv, "beat-inuse");
		CompareRecorders("beat-inuse");
		CNC_CCDDE_TD_Timer_Ticks_Set(5100);
		cnc_ccdde_td_timer_ticks_set(5100);
		int cpp_since = cpp_srv->Time_Since_Heartbeat();
		int rs_since = cnc_ccdde_td_time_since_heartbeat(rs_srv);
		CHECK(cpp_since == 100 && rs_since == 100, "since cpp=%d rs=%d",
			cpp_since, rs_since);
		CHECK(GameTimer.Accumulated == cnc_ccdde_td_game_timer_accumulated_get(),
			"since accumulated cpp=%d rs=%d", GameTimer.Accumulated,
			cnc_ccdde_td_game_timer_accumulated_get());
	}

	/* --- heart-beat, timer not in use --- */
	{
		unsigned char buf[16];
		unsigned long total = BuildPacket(buf, nullptr, 0,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		GameTimerInUse = false;
		cnc_ccdde_td_game_timer_in_use_set(FALSE);
		ResetBoth();
		int cpp_r = cpp_srv->Callback(buf, (int32_t)total);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, (int32_t)total);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "beat-off cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(cpp_srv->LastHeartbeat == 0, "shipped beat-off stamp=%d",
			cpp_srv->LastHeartbeat);
		CompareServer(cpp_srv, rs_srv, "beat-off");
		CompareRecorders("beat-off");
	}

	/* --- unrecognised packet --- */
	ResetBoth();
	{
		unsigned char buf[16];
		unsigned long total = BuildPacket(buf,
			reinterpret_cast<const unsigned char *>("\x01\x02\x03"), 3, 99);
		int cpp_r = cpp_srv->Callback(buf, (int32_t)total);
		int rs_r = cnc_ccdde_td_callback(rs_srv, buf, (int32_t)total);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "unknown cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Received unrecognised packet.") == 0,
			"shipped unknown msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CompareServer(cpp_srv, rs_srv, "unknown");
		CompareRecorders("unknown");
	}

	/* --- delete clears the pointer, not the length --- */
	cpp_srv->Delete_MPlayer_Game_Info();
	cnc_ccdde_td_delete_mplayer_game_info(rs_srv);
	CHECK(cpp_srv->MPlayerGameInfo == nullptr, "shipped delete null");
	CHECK(cpp_srv->MPlayerGameInfoLength == 24, "shipped delete length=%d",
		cpp_srv->MPlayerGameInfoLength);
	CompareServer(cpp_srv, rs_srv, "delete");

	/* --- Send_Data_To_DDE_Server: connect failure --- */
	DDE_Class->remote_name = Sentinel(0xE1);
	DDE_Class->poke_topic = Sentinel(0xE0);
	cnc_ccdde_td_instance_set_remote_name(cnc_ccdde_td_dde_class_get(), Sentinel(0xE1));
	cnc_ccdde_td_instance_set_poke_topic(cnc_ccdde_td_dde_class_get(), Sentinel(0xE0));
	ResetBoth();
	{
		char out_data[4] = {'P', 'I', 'N', 'G'};
		int cpp_r = Send_Data_To_DDE_Server(out_data, 4, DDEServerClass::DDE_PACKET_HEART_BEAT);
		int rs_r = cnc_ccdde_td_send_data_to_dde_server(out_data, 4,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "send-connect cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - Failed to connect for POKE!") == 0,
			"shipped send-connect msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CHECK(CNC_CCDDE_TD_Record_Get()->TransactCalls == 0, "send-connect poked");
		CompareRecorders("send-connect");
	}

	/* --- Send_Data_To_DDE_Server: success frames length + type --- */
	ResetBoth();
	CNC_CCDDE_TD_Connect_Result_Set(Sentinel(0xC2));
	cnc_ccdde_td_connect_result_set(Sentinel(0xC2));
	CNC_CCDDE_TD_Transact_Result_Set(Sentinel(0xD0));
	cnc_ccdde_td_transact_result_set(Sentinel(0xD0));
	CNC_CCDDE_TD_Disconnect_Result_Set(TRUE);
	cnc_ccdde_td_disconnect_result_set(TRUE);
	{
		char out_data[4] = {'P', 'I', 'N', 'G'};
		int cpp_r = Send_Data_To_DDE_Server(out_data, 4, DDEServerClass::DDE_PACKET_HEART_BEAT);
		int rs_r = cnc_ccdde_td_send_data_to_dde_server(out_data, 4,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "send-ok cpp=%d rs=%d", cpp_r, rs_r);
		unsigned char framed[16];
		unsigned long framed_len = BuildPacket(framed,
			reinterpret_cast<const unsigned char *>("PING"), 4,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		const CNC_CCDDE_TD_Record *rec = CNC_CCDDE_TD_Record_Get();
		CHECK(rec->ConnectName == Sentinel(0xE1) && rec->TransactCalls == 1 &&
				rec->TransactLen == framed_len &&
				rec->TransactConv == Sentinel(0xC2) &&
				rec->TransactTopic == Sentinel(0xE0) &&
				rec->TransactFormat == (unsigned)CF_TEXT &&
				rec->TransactType == (unsigned)XTYP_POKE &&
				rec->TransactTimeout == 60000u &&
				std::memcmp(rec->TransactData, framed, framed_len) == 0 &&
				rec->DisconnectCalls == 1 && rec->DisconnectHandle == Sentinel(0xC2),
			"shipped send-ok len=%u conv=%p topic=%p fmt=%u type=%u timeout=%u disc=%d",
			rec->TransactLen, rec->TransactConv, rec->TransactTopic, rec->TransactFormat,
			rec->TransactType, rec->TransactTimeout, rec->DisconnectCalls);
		CompareRecorders("send-ok");
	}

	/* --- Send_Data_To_DDE_Server: poke failure --- */
	ResetBoth();
	CNC_CCDDE_TD_Connect_Result_Set(Sentinel(0xC3));
	cnc_ccdde_td_connect_result_set(Sentinel(0xC3));
	CNC_CCDDE_TD_Disconnect_Result_Set(TRUE);
	cnc_ccdde_td_disconnect_result_set(TRUE);
	{
		char out_data[4] = {'P', 'I', 'N', 'G'};
		int cpp_r = Send_Data_To_DDE_Server(out_data, 4, DDEServerClass::DDE_PACKET_HEART_BEAT);
		int rs_r = cnc_ccdde_td_send_data_to_dde_server(out_data, 4,
			DDEServerClass::DDE_PACKET_HEART_BEAT);
		CHECK(cpp_r == FALSE && rs_r == FALSE, "send-poke cpp=%d rs=%d", cpp_r, rs_r);
		CHECK(std::strcmp(CNC_CCDDE_TD_Record_Get()->DebugMsgs[0],
				"C&C95 - POKE failed!\n") == 0,
			"shipped send-poke msg=%s", CNC_CCDDE_TD_Record_Get()->DebugMsgs[0]);
		CHECK(CNC_CCDDE_TD_Record_Get()->DisconnectCalls == 1, "send-poke disconnects");
		CompareRecorders("send-poke");
	}

	/* --- DDE_Callback wrapper over the global --- */
	ResetBoth();
	{
		int cpp_r = DDE_Callback(nullptr, DDE_ADVISE_CONNECT);
		int rs_r = cnc_ccdde_td_dde_callback(nullptr, DDE_ADVISE_CONNECT);
		CHECK(cpp_r == TRUE && rs_r == TRUE, "wrapper cpp=%d rs=%d", cpp_r, rs_r);
		CompareRecorders("wrapper");
	}

	/* --- destroy the heap pair --- */
	ResetBoth();
	Instance_Class::id_inst = 0x99;
	cnc_ccdde_td_id_inst_set(0x99);
	cpp_srv->~DDEServerClass();
	cnc_ccdde_td_destroy(rs_srv);
	{
		const CNC_CCDDE_TD_Record *rec = CNC_CCDDE_TD_Record_Get();
		CHECK(rec->UninitCalls == 1 && rec->UninitId == 0x99,
			"shipped final destroy uninit calls=%d id=%u", rec->UninitCalls, rec->UninitId);
		CompareRecorders("destroy-final");
	}

	/* The shipped global `DDEServer` destructor runs at exit and
	** deletes `DDE_Class` again; the heap destroys above already
	** freed it on both sides, so null the globals first. */
	DDE_Class = nullptr;
	cnc_ccdde_td_dde_class_set(nullptr);

	std::printf("ccdde_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
