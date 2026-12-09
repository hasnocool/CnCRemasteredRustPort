// The synthetic MGen queue the `mpmgrd` harness drives.
//
// The shipped `MPLIB.CPP` forwards every entry point to the MGen VxD through
// `int386`; none of that is the unit's arithmetic. This translation unit is
// the harness's model of the same surface: a fixed pool of `RTQ_NODE`s, each
// with a 256-byte datum, distributed over the queue numbers the unit names.
// The differential harness seeds packets and inspects queues through the
// `MpmgrdStub*` helpers, and the Rust side implements the same model in
// `rust/cnc_mpmgrd/src/lib.rs`.
#include "mpmgrdstub.h"

#include <string.h>

namespace {

enum {
	QUEUE_COUNT = 19,
	NODE_COUNT = 8,
	DATUM_SIZE = 256
};

struct StubNode {
	RTQ_NODE node;
	unsigned char datum[DATUM_SIZE];
	int queue;
};

struct StubPacket {
	uint32_t address;
	char Data[1];
};

StubNode nodes[NODE_COUNT];
int node_count = 0;
int master_size = (int)sizeof(RTQ_NODE);
int my_addr = 0;
int num_players = 0;
int post_count = 0;
int yield_count = 0;

void reset(int count)
{
	if (count < 0) count = 0;
	if (count > NODE_COUNT) count = NODE_COUNT;
	node_count = count;
	for (int i = 0; i < NODE_COUNT; i++) {
		memset(&nodes[i], 0, sizeof(nodes[i]));
		nodes[i].node.rtqDatum = nodes[i].datum;
		nodes[i].queue = i < count ? 0 : -1;
	}
	master_size = (int)sizeof(RTQ_NODE);
	post_count = 0;
	yield_count = 0;
}

} // namespace

/* The harness's knobs, spelled `extern "C"` so the diff can call them. */
extern "C" {

void MpmgrdStubReset(int count)
{
	reset(count);
}

void MpmgrdStubSetAddr(int addr)
{
	my_addr = addr;
}

void MpmgrdStubSetPlayers(int players)
{
	num_players = players;
}

int MpmgrdStubQueueCount(int q)
{
	int n = 0;
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == q) n++;
	}
	return n;
}

int MpmgrdStubPostCount(void)
{
	return post_count;
}

int MpmgrdStubYieldCount(void)
{
	return yield_count;
}

void * MpmgrdStubNodeDatum(int index)
{
	if (index < 0 || index >= node_count) return 0;
	return nodes[index].datum;
}

/* Move one node to a queue and return its datum, so the harness can seed a
** pending packet exactly as `MGenMoveTo` would hand one back. */
void * MpmgrdStubPushDatum(int qTo)
{
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == 0) {
			nodes[i].queue = qTo;
			return nodes[i].datum;
		}
	}
	return 0;
}

/* Seed a packet exactly as the unit's send path builds one: the address
** dword, the payload, and `rtqUpCtr` = payload + sizeof(DWORD). */
int MpmgrdStubPushPacket(int qTo, unsigned address, void const * data, int len)
{
	void * datum = MpmgrdStubPushDatum(qTo);
	if (datum == 0) return 0;
	StubPacket * p = (StubPacket *)datum;
	p->address = address;
	if (len > 0) memcpy(p->Data, data, (size_t)len);
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].datum == (unsigned char *)datum) {
			nodes[i].node.rtqUpCtr = (WORD)(len + (int)sizeof(uint32_t));
			break;
		}
	}
	return 1;
}

/* Read the first packet in a queue, as the unit's receive path would see it. */
int MpmgrdStubPeekPacket(int q, unsigned * address, void * data, int * len)
{
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == q) {
			StubPacket * p = (StubPacket *)nodes[i].datum;
			if (address) *address = p->address;
			int n = (int)nodes[i].node.rtqUpCtr - (int)sizeof(uint32_t);
			if (n < 0) n = 0;
			if (n > 0 && data) memcpy(data, p->Data, (size_t)n);
			if (len) *len = n;
			return 1;
		}
	}
	return 0;
}

} // extern "C"

void Yield(void)
{
	yield_count++;
}

void PostWindowsMessage(void)
{
	post_count++;
}

int MGenGetQueueCtr(int qNo)
{
	int n = 0;
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == qNo) n++;
	}
	return n;
}

RTQ_NODE * MGenMoveTo(int qFrom, int qTo)
{
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == qFrom) {
			nodes[i].queue = qTo;
			return &nodes[i].node;
		}
	}
	return 0;
}

RTQ_NODE * MGenGetMasterNode(unsigned * size)
{
	if (size) *size = (unsigned)master_size;
	return node_count > 0 ? &nodes[0].node : 0;
}

int MGenFlushNodes(int qFrom, int qTo)
{
	int moved = 0;
	for (int i = 0; i < node_count; i++) {
		if (nodes[i].queue == qFrom) {
			nodes[i].queue = qTo;
			moved++;
		}
	}
	return moved;
}

int LPCGetMPAddr(void)
{
	return my_addr;
}

void GetGameDef(TGAMEDEF * game_def, int * size)
{
	if (game_def) game_def->numPlayers = num_players;
	if (size) *size = (int)sizeof(TGAMEDEF);
}
