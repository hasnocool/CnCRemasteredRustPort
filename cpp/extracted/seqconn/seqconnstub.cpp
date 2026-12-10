// The harness-driven hardware surface for the seqconn extraction: the
// clock `ConnectionClass::Time` reads, and the recording `Send` the
// shipped body calls. The Rust side spells the same two functions in
// `rust/cnc_seqconn/src/lib.rs`, so the differential harness drives one
// semantics on both sides.
#include "seqconnstub.h"

#include <string.h>

namespace {

uint32_t stub_time = 0;
int send_count = 0;
int last_send_len = 0;
char last_send[65536];

} // namespace

uint32_t SeqconnStubTime(void)
{
	return stub_time;
}

int ConnectionClass::Send(char *buf, int buflen)
{
	if (buflen > 0) {
		if (buflen > (int)sizeof(last_send)) {
			buflen = (int)sizeof(last_send);
		}
		memcpy(last_send, buf, buflen);
	}
	last_send_len = buflen;
	send_count++;
	return 1;
}

extern "C" {

void cnc_seqconn_stub_set_time(uint32_t value)
{
	stub_time = value;
}

void cnc_seqconn_stub_reset_send(void)
{
	send_count = 0;
	last_send_len = 0;
	memset(last_send, 0, sizeof(last_send));
}

int cnc_seqconn_stub_send_count(void)
{
	return send_count;
}

int cnc_seqconn_stub_last_send_len(void)
{
	return last_send_len;
}

char const *cnc_seqconn_stub_last_send(void)
{
	return last_send;
}

} // extern "C"
