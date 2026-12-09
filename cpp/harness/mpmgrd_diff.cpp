// Differential harness: the Red Alert `MPlayerManClass` from
// `REDALERT/MPMGRD.CPP` vs the `cnc_mpmgrd` Rust translation.
//
// The unit is the multiplayer connection manager: the private/global packet
// queues over the MGen VxD, the connection tables and the queue counters. The
// C++ side is the shipped `mpmgrd.cpp` over the synthetic queue in
// `mpmgrdstub.cpp`; the Rust side implements the same synthetic queue in
// `rust/cnc_mpmgrd/src/lib.rs`. Both sides are driven through the same inputs
// and every value is compared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#define protected public
#include "mpmgrd.h"
#undef protected
#undef private

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_mpmgrd_new();
void cnc_mpmgrd_free(void *conn);
int32_t cnc_mpmgrd_my_addr(void *conn);
int32_t cnc_mpmgrd_num_connections(void *conn);
int32_t cnc_mpmgrd_connection_id(void *conn, int32_t index);
int32_t cnc_mpmgrd_connection_index(void *conn, int32_t id);
int32_t cnc_mpmgrd_create_connection(void *conn, int32_t id, const char *name,
                                     int32_t address);
int32_t cnc_mpmgrd_delete_connection(void *conn, int32_t id);
const char *cnc_mpmgrd_connection_name(void *conn, int32_t id);
int32_t cnc_mpmgrd_connection_address(void *conn, int32_t id);
int32_t cnc_mpmgrd_send_private(void *conn, void *buf, int32_t buflen,
                                int32_t ack_req, int32_t conn_id);
int32_t cnc_mpmgrd_get_private(void *conn, void *buf, int32_t *buflen,
                               int32_t *conn_id);
int32_t cnc_mpmgrd_send_global(void *conn, void *buf, int32_t buflen,
                               int32_t ack_req, int32_t address);
int32_t cnc_mpmgrd_get_global(void *conn, void *buf, int32_t *buflen,
                              int32_t *address);
int32_t cnc_mpmgrd_service(void *conn);
int32_t cnc_mpmgrd_init(void *conn);
int32_t cnc_mpmgrd_find_num_connections(void *conn);
int32_t cnc_mpmgrd_global_num_send(void *conn);
int32_t cnc_mpmgrd_global_num_receive(void *conn);
int32_t cnc_mpmgrd_private_num_send(void *conn, int32_t id);
int32_t cnc_mpmgrd_private_num_receive(void *conn, int32_t id);
uint32_t cnc_mpmgrd_response_time(void *conn);
void cnc_mpmgrd_reset_response_time(void *conn);
void cnc_mpmgrd_set_timing(void *conn, uint32_t retrydelta, uint32_t maxretries,
                           uint32_t timeout);
void cnc_mpmgrd_flush_all(void *conn);
void cnc_mpmgrd_reset(int32_t count);
void cnc_mpmgrd_set_addr(int32_t addr);
void cnc_mpmgrd_set_players(int32_t players);
int32_t cnc_mpmgrd_queue_count(int32_t q);
int32_t cnc_mpmgrd_post_count();
int32_t cnc_mpmgrd_yield_count();
int32_t cnc_mpmgrd_push_packet(int32_t q_to, uint32_t address,
                               const void *data, int32_t len);
int32_t cnc_mpmgrd_peek_packet(int32_t q, uint32_t *address, void *data,
                               int32_t *len);
}

// --- the C++ side's synthetic queue --------------------------------------

extern "C" {
void MpmgrdStubReset(int count);
void MpmgrdStubSetAddr(int addr);
void MpmgrdStubSetPlayers(int players);
int MpmgrdStubQueueCount(int q);
int MpmgrdStubPostCount();
int MpmgrdStubYieldCount();
int MpmgrdStubPushPacket(int qTo, unsigned address, const void *data, int len);
int MpmgrdStubPeekPacket(int q, unsigned *address, void *data, int *len);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void begin(char const *what)
{
	case_index++;
	std::printf("case %d: %s\n", case_index, what);
}

template <typename A, typename B>
void check_eq(A const &a, B const &b, char const *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s (case %d): cpp=%lld rust=%lld\n", what, case_index,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

void check_text(char const *a, char const *b, char const *what)
{
	checks++;
	if (std::strcmp(a, b) != 0) {
		std::printf("FAIL %s (case %d): cpp=%s rust=%s\n", what, case_index, a, b);
		failures++;
	}
}

enum {
	FREE = 0,
	WINSEND = 3,
	DOSPENDING = 4,
	GWINSEND = 16,
	GDOSPENDING = 17
};

struct Result {
	int my_addr;
	int num_connections;
	int service;
	int init;
	int response_time;
	int global_send;
	int private_send;
	int id[3];
	int index20;
	int index99;
	int addr30;
	int addr99;
	int name20_valid;
	int name99_valid;
	char name20[16];
	char name30[16];
	int free_count;
	int winsend_count;
	int pending_count;
	int g_pending_count;
	int post;
	int yield;
	uint32_t pkt1_addr;
	uint32_t pkt2_addr;
	int pkt1_len;
	int pkt2_len;
	char pkt1[16];
	char pkt2[16];
	int get_rc;
	int get_len;
	int get_id;
	char get_data[16];
	int get2_rc;
	int get2_len;
	int get2_id;
	int gget_rc;
	int gget_len;
	int gget_addr;
	int gget2_addr;
	int gget3_rc;
	int priv_count;
	int glob_count;
	int players;
};

void zero(Result &r)
{
	std::memset(&r, 0, sizeof(r));
}

void copy_name(char *dest, char const *src)
{
	if (src == nullptr) {
		dest[0] = '\0';
		return;
	}
	std::strncpy(dest, src, 15);
	dest[15] = '\0';
}

// --- the C++ scenarios ----------------------------------------------------

Result run_cpp(int scenario)
{
	Result r;
	zero(r);
	unsigned char payload[8] = {1, 2, 3, 4, 5, 6, 7, 8};
	char buf[64];

	switch (scenario) {
	case 0: {
		MpmgrdStubReset(8);
		MpmgrdStubSetAddr(0x1234);
		MpmgrdStubSetPlayers(5);
		MPlayerManClass man;
		r.my_addr = man._myAddr;
		r.num_connections = man.Num_Connections();
		r.service = man.Service();
		r.init = man.Init();
		r.response_time = (int)man.Response_Time();
		r.global_send = man.Global_Num_Send();
		r.private_send = man.Private_Num_Send();
		man.Create_Connection(10, (char *)"alpha", 100);
		man.Create_Connection(20, (char *)"beta", 200);
		man.Create_Connection(30, (char *)"gamma", 300);
		r.id[0] = man.Connection_ID(0);
		r.id[1] = man.Connection_ID(1);
		r.id[2] = man.Connection_ID(2);
		r.index20 = man.Connection_Index(20);
		r.index99 = man.Connection_Index(99);
		r.addr30 = man.Connection_Address(30);
		r.addr99 = man.Connection_Address(99);
		r.name20_valid = man.Connection_Name(20) != nullptr;
		r.name99_valid = man.Connection_Name(99) != nullptr;
		copy_name(r.name20, man.Connection_Name(20));
		man.Delete_Connection(20);
		r.num_connections = man.Num_Connections();
		r.id[0] = man.Connection_ID(1);
		r.addr30 = man.Connection_Address(30);
		copy_name(r.name30, man.Connection_Name(30));
		r.players = man.Find_Num_Connections();
		break;
	}
	case 1: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		man.Create_Connection(10, (char *)"a", 100);
		man.Create_Connection(20, (char *)"b", 200);
		r.get_rc = man.Send_Private_Message(payload, 5, 1, 20);
		r.free_count = MpmgrdStubQueueCount(FREE);
		r.winsend_count = MpmgrdStubQueueCount(WINSEND);
		r.post = MpmgrdStubPostCount();
		r.yield = MpmgrdStubYieldCount();
		int len = 0;
		unsigned addr = 0;
		if (MpmgrdStubPeekPacket(WINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		break;
	}
	case 2: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		man.Create_Connection(10, (char *)"a", 100);
		r.get_rc = man.Send_Private_Message(payload, 4, 0, -1);
		int len = 0;
		unsigned addr = 0;
		if (MpmgrdStubPeekPacket(WINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		break;
	}
	case 3: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		r.get_rc = man.Send_Private_Message(payload, 4, 1, -1);
		r.free_count = MpmgrdStubQueueCount(FREE);
		r.winsend_count = MpmgrdStubQueueCount(WINSEND);
		r.post = MpmgrdStubPostCount();
		r.yield = MpmgrdStubYieldCount();
		break;
	}
	case 4: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		man.Create_Connection(10, (char *)"a", 100);
		man.Create_Connection(20, (char *)"b", 200);
		MpmgrdStubPushPacket(DOSPENDING, 200, payload, 3);
		int len = 0;
		int id = 0;
		r.get_rc = man.Get_Private_Message(buf, &len, &id);
		r.get_len = len;
		r.get_id = id;
		std::memcpy(r.get_data, buf, len);
		r.free_count = MpmgrdStubQueueCount(FREE);
		r.pending_count = MpmgrdStubQueueCount(DOSPENDING);
		MpmgrdStubPushPacket(DOSPENDING, 999, payload, 1);
		r.get2_rc = man.Get_Private_Message(buf, &len, &id);
		r.get2_len = len;
		r.get2_id = id;
		break;
	}
	case 5: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		r.get_rc = man.Send_Global_Message(payload, 3, 0, 0);
		int len = 0;
		unsigned addr = 0;
		if (MpmgrdStubPeekPacket(GWINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		MpmgrdStubReset(8);
		r.get2_rc = man.Send_Global_Message(payload, 3, 0, 777);
		if (MpmgrdStubPeekPacket(GWINSEND, &addr, buf, &len)) {
			r.pkt2_addr = addr;
			r.pkt2_len = len;
			std::memcpy(r.pkt2, buf, len);
		}
		r.post = MpmgrdStubPostCount();
		r.yield = MpmgrdStubYieldCount();
		break;
	}
	case 6: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		int len = 0;
		int addr = -1;
		MpmgrdStubPushPacket(GDOSPENDING, 0, payload, 2);
		r.gget_rc = man.Get_Global_Message(buf, &len, &addr);
		r.gget_len = len;
		r.gget_addr = addr;
		MpmgrdStubPushPacket(GDOSPENDING, 555, payload, 2);
		r.gget2_addr = -1;
		r.get2_rc = man.Get_Global_Message(buf, &len, nullptr);
		r.get2_len = len;
		r.gget3_rc = man.Get_Global_Message(buf, &len, nullptr);
		r.get2_len = len;
		break;
	}
	case 7: {
		MpmgrdStubReset(8);
		MPlayerManClass man;
		MpmgrdStubPushPacket(DOSPENDING, 1, payload, 1);
		MpmgrdStubPushPacket(GDOSPENDING, 1, payload, 1);
		MpmgrdStubPushPacket(GDOSPENDING, 1, payload, 1);
		r.priv_count = man.Private_Num_Receive();
		r.glob_count = man.Global_Num_Receive();
		man.Flush_All();
		r.pending_count = MpmgrdStubQueueCount(DOSPENDING);
		r.g_pending_count = MpmgrdStubQueueCount(GDOSPENDING);
		r.free_count = MpmgrdStubQueueCount(FREE);
		break;
	}
	case 8: {
		MpmgrdStubReset(8);
		MpmgrdStubSetPlayers(5);
		MPlayerManClass man;
		r.players = man.Find_Num_Connections();
		r.service = man.Service();
		r.init = man.Init();
		r.response_time = (int)man.Response_Time();
		man.Reset_Response_Time();
		man.Set_Timing(1, 2, 3);
		r.response_time = (int)man.Response_Time();
		break;
	}
	default:
		break;
	}
	return r;
}

// --- the Rust scenarios ---------------------------------------------------

Result run_rust(int scenario)
{
	Result r;
	zero(r);
	unsigned char payload[8] = {1, 2, 3, 4, 5, 6, 7, 8};
	char buf[64];

	switch (scenario) {
	case 0: {
		cnc_mpmgrd_reset(8);
		cnc_mpmgrd_set_addr(0x1234);
		cnc_mpmgrd_set_players(5);
		void *man = cnc_mpmgrd_new();
		r.my_addr = cnc_mpmgrd_my_addr(man);
		r.num_connections = cnc_mpmgrd_num_connections(man);
		r.service = cnc_mpmgrd_service(man);
		r.init = cnc_mpmgrd_init(man);
		r.response_time = (int)cnc_mpmgrd_response_time(man);
		r.global_send = cnc_mpmgrd_global_num_send(man);
		r.private_send = cnc_mpmgrd_private_num_send(man, -1);
		cnc_mpmgrd_create_connection(man, 10, "alpha", 100);
		cnc_mpmgrd_create_connection(man, 20, "beta", 200);
		cnc_mpmgrd_create_connection(man, 30, "gamma", 300);
		r.id[0] = cnc_mpmgrd_connection_id(man, 0);
		r.id[1] = cnc_mpmgrd_connection_id(man, 1);
		r.id[2] = cnc_mpmgrd_connection_id(man, 2);
		r.index20 = cnc_mpmgrd_connection_index(man, 20);
		r.index99 = cnc_mpmgrd_connection_index(man, 99);
		r.addr30 = cnc_mpmgrd_connection_address(man, 30);
		r.addr99 = cnc_mpmgrd_connection_address(man, 99);
		r.name20_valid = cnc_mpmgrd_connection_name(man, 20) != nullptr;
		r.name99_valid = cnc_mpmgrd_connection_name(man, 99) != nullptr;
		copy_name(r.name20, cnc_mpmgrd_connection_name(man, 20));
		cnc_mpmgrd_delete_connection(man, 20);
		r.num_connections = cnc_mpmgrd_num_connections(man);
		r.id[0] = cnc_mpmgrd_connection_id(man, 1);
		r.addr30 = cnc_mpmgrd_connection_address(man, 30);
		copy_name(r.name30, cnc_mpmgrd_connection_name(man, 30));
		r.players = cnc_mpmgrd_find_num_connections(man);
		cnc_mpmgrd_free(man);
		break;
	}
	case 1: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		cnc_mpmgrd_create_connection(man, 10, "a", 100);
		cnc_mpmgrd_create_connection(man, 20, "b", 200);
		r.get_rc = cnc_mpmgrd_send_private(man, payload, 5, 1, 20);
		r.free_count = cnc_mpmgrd_queue_count(FREE);
		r.winsend_count = cnc_mpmgrd_queue_count(WINSEND);
		r.post = cnc_mpmgrd_post_count();
		r.yield = cnc_mpmgrd_yield_count();
		int len = 0;
		uint32_t addr = 0;
		if (cnc_mpmgrd_peek_packet(WINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		cnc_mpmgrd_free(man);
		break;
	}
	case 2: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		cnc_mpmgrd_create_connection(man, 10, "a", 100);
		r.get_rc = cnc_mpmgrd_send_private(man, payload, 4, 0, -1);
		int len = 0;
		uint32_t addr = 0;
		if (cnc_mpmgrd_peek_packet(WINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		cnc_mpmgrd_free(man);
		break;
	}
	case 3: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		r.get_rc = cnc_mpmgrd_send_private(man, payload, 4, 1, -1);
		r.free_count = cnc_mpmgrd_queue_count(FREE);
		r.winsend_count = cnc_mpmgrd_queue_count(WINSEND);
		r.post = cnc_mpmgrd_post_count();
		r.yield = cnc_mpmgrd_yield_count();
		cnc_mpmgrd_free(man);
		break;
	}
	case 4: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		cnc_mpmgrd_create_connection(man, 10, "a", 100);
		cnc_mpmgrd_create_connection(man, 20, "b", 200);
		cnc_mpmgrd_push_packet(DOSPENDING, 200, payload, 3);
		int len = 0;
		int id = 0;
		r.get_rc = cnc_mpmgrd_get_private(man, buf, &len, &id);
		r.get_len = len;
		r.get_id = id;
		std::memcpy(r.get_data, buf, len);
		r.free_count = cnc_mpmgrd_queue_count(FREE);
		r.pending_count = cnc_mpmgrd_queue_count(DOSPENDING);
		cnc_mpmgrd_push_packet(DOSPENDING, 999, payload, 1);
		r.get2_rc = cnc_mpmgrd_get_private(man, buf, &len, &id);
		r.get2_len = len;
		r.get2_id = id;
		cnc_mpmgrd_free(man);
		break;
	}
	case 5: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		r.get_rc = cnc_mpmgrd_send_global(man, payload, 3, 0, 0);
		int len = 0;
		uint32_t addr = 0;
		if (cnc_mpmgrd_peek_packet(GWINSEND, &addr, buf, &len)) {
			r.pkt1_addr = addr;
			r.pkt1_len = len;
			std::memcpy(r.pkt1, buf, len);
		}
		cnc_mpmgrd_reset(8);
		r.get2_rc = cnc_mpmgrd_send_global(man, payload, 3, 0, 777);
		if (cnc_mpmgrd_peek_packet(GWINSEND, &addr, buf, &len)) {
			r.pkt2_addr = addr;
			r.pkt2_len = len;
			std::memcpy(r.pkt2, buf, len);
		}
		r.post = cnc_mpmgrd_post_count();
		r.yield = cnc_mpmgrd_yield_count();
		cnc_mpmgrd_free(man);
		break;
	}
	case 6: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		int len = 0;
		int addr = -1;
		cnc_mpmgrd_push_packet(GDOSPENDING, 0, payload, 2);
		r.gget_rc = cnc_mpmgrd_get_global(man, buf, &len, &addr);
		r.gget_len = len;
		r.gget_addr = addr;
		cnc_mpmgrd_push_packet(GDOSPENDING, 555, payload, 2);
		r.gget2_addr = -1;
		r.get2_rc = cnc_mpmgrd_get_global(man, buf, &len, nullptr);
		r.get2_len = len;
		r.gget3_rc = cnc_mpmgrd_get_global(man, buf, &len, nullptr);
		r.get2_len = len;
		cnc_mpmgrd_free(man);
		break;
	}
	case 7: {
		cnc_mpmgrd_reset(8);
		void *man = cnc_mpmgrd_new();
		cnc_mpmgrd_push_packet(DOSPENDING, 1, payload, 1);
		cnc_mpmgrd_push_packet(GDOSPENDING, 1, payload, 1);
		cnc_mpmgrd_push_packet(GDOSPENDING, 1, payload, 1);
		r.priv_count = cnc_mpmgrd_private_num_receive(man, -1);
		r.glob_count = cnc_mpmgrd_global_num_receive(man);
		cnc_mpmgrd_flush_all(man);
		r.pending_count = cnc_mpmgrd_queue_count(DOSPENDING);
		r.g_pending_count = cnc_mpmgrd_queue_count(GDOSPENDING);
		r.free_count = cnc_mpmgrd_queue_count(FREE);
		cnc_mpmgrd_free(man);
		break;
	}
	case 8: {
		cnc_mpmgrd_reset(8);
		cnc_mpmgrd_set_players(5);
		void *man = cnc_mpmgrd_new();
		r.players = cnc_mpmgrd_find_num_connections(man);
		r.service = cnc_mpmgrd_service(man);
		r.init = cnc_mpmgrd_init(man);
		r.response_time = (int)cnc_mpmgrd_response_time(man);
		cnc_mpmgrd_reset_response_time(man);
		cnc_mpmgrd_set_timing(man, 1, 2, 3);
		r.response_time = (int)cnc_mpmgrd_response_time(man);
		cnc_mpmgrd_free(man);
		break;
	}
	default:
		break;
	}
	return r;
}

void compare(Result const &cpp, Result const &rust)
{
#define CHECK(field) check_eq(cpp.field, rust.field, #field)
	CHECK(my_addr);
	CHECK(num_connections);
	CHECK(service);
	CHECK(init);
	CHECK(response_time);
	CHECK(global_send);
	CHECK(private_send);
	for (int i = 0; i < 3; i++) check_eq(cpp.id[i], rust.id[i], "id");
	CHECK(index20);
	CHECK(index99);
	CHECK(addr30);
	CHECK(addr99);
	CHECK(name20_valid);
	CHECK(name99_valid);
	check_text(cpp.name20, rust.name20, "name20");
	check_text(cpp.name30, rust.name30, "name30");
	CHECK(free_count);
	CHECK(winsend_count);
	CHECK(pending_count);
	CHECK(g_pending_count);
	CHECK(post);
	CHECK(yield);
	CHECK(pkt1_addr);
	CHECK(pkt2_addr);
	CHECK(pkt1_len);
	CHECK(pkt2_len);
	checks++;
	if (std::memcmp(cpp.pkt1, rust.pkt1, sizeof(cpp.pkt1)) != 0) {
		std::printf("FAIL pkt1 (case %d)\n", case_index);
		failures++;
	}
	checks++;
	if (std::memcmp(cpp.pkt2, rust.pkt2, sizeof(cpp.pkt2)) != 0) {
		std::printf("FAIL pkt2 (case %d)\n", case_index);
		failures++;
	}
	CHECK(get_rc);
	CHECK(get_len);
	CHECK(get_id);
	checks++;
	if (std::memcmp(cpp.get_data, rust.get_data, sizeof(cpp.get_data)) != 0) {
		std::printf("FAIL get_data (case %d)\n", case_index);
		failures++;
	}
	CHECK(get2_rc);
	CHECK(get2_len);
	CHECK(get2_id);
	CHECK(gget_rc);
	CHECK(gget_len);
	CHECK(gget_addr);
	CHECK(gget2_addr);
	CHECK(gget3_rc);
	CHECK(priv_count);
	CHECK(glob_count);
	CHECK(players);
#undef CHECK
}

} // namespace

int main()
{
	for (int scenario = 0; scenario < 9; scenario++) {
		begin("scenario");
		Result cpp = run_cpp(scenario);
		Result rust = run_rust(scenario);
		compare(cpp, rust);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
