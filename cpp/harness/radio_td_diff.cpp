// Differential test: RadioClass from TIBERIANDAWN/RADIO.CPP vs the cpp2rust
// translation (the Tiberian Dawn twin).
//
// `RADIO.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`: the
// unit is **79 own live lines** and its own lines reach `RadioClass` and the
// base `MissionClass`. The base declares neither `Receive_Message` nor `Limbo`;
// both resolve to `ObjectClass`, whose bodies `radiostub.h` flattens onto the
// reached surface -- `RADIO_REDRAW` marks and answers `ROGER`, every other
// message answers `RADIO_STATIC`, and `Limbo` is the `GameActive` guard that
// sets `IsInLimbo`/`IsToDisplay`.
//
// What is compared is the module's own logic: the message table (35 slots, 33
// strings, the last two null -- the shipped initialiser, not a slip), the
// `HELLO` handshake and its refusal paths, the `OVER_OUT` terminator, the
// `REDRAW` answer of the base, the carrier pass-through, and `Limbo`'s
// contact-before-guard order.
//
// Two constants that a first reading gets wrong:
//
//   * `RADIO_COUNT` is the count of `DEFINES.H:1599-1640`'s enumerators,
//     **35**, not the count of strings in the table (33).
//   * The message values are the shipped enumerators: `RADIO_STATIC` 0,
//     `ROGER` 1, `HELLO` 2, `OVER_OUT` 3, `NEGATIVE` 10, `REDRAW` 13.
//
// The global `LParam`/`GameActive` are process-wide on both sides; every
// scenario sets the ones it reads.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>

#define private public
#include "../extracted/radio_td/radio.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_radio_td_create();
void cnc_radio_td_destroy(void *handle);
int cnc_radio_td_strength(void const *handle);
void cnc_radio_td_set_strength(void *handle, int strength);
int cnc_radio_td_last_message(void const *handle);
int cnc_radio_td_in_radio_contact(void const *handle);
int cnc_radio_td_radio_is(void const *handle, void const *target);
void cnc_radio_td_radio_off(void *handle);
void cnc_radio_td_set_radio(void *handle, void *target);
int cnc_radio_td_is_in_limbo(void const *handle);
int cnc_radio_td_is_to_display(void const *handle);
unsigned cnc_radio_td_mark_calls(void const *handle);
int cnc_radio_td_receive(void *handle, void *from, int message, int64_t *param);
int cnc_radio_td_transmit(void *handle, int message, int64_t *param, void *to);
int cnc_radio_td_transmit_with_lparam(void *handle, int message, void *to);
int cnc_radio_td_limbo(void *handle);
unsigned cnc_radio_td_message_count();
char const *cnc_radio_td_message(int index);
void cnc_radio_td_set_game_active(int active);
void cnc_radio_td_set_lparam(int64_t value);
int64_t cnc_radio_td_lparam();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(unsigned long c, unsigned long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %lu vs Rust %lu\n", what, index, c, r);
		failures++;
	}
}

/// Three radios on each side, so a contact can name its partner by index.
struct Fixture {
	RadioClass cpp[3];
	void *rust[3];

	Fixture() {
		for (int i = 0; i < 3; i++) rust[i] = cnc_radio_td_create();
	}
	~Fixture() {
		for (int i = 0; i < 3; i++) cnc_radio_td_destroy(rust[i]);
	}

	RadioClass *c(int i) { return &cpp[i]; }
	void *r(int i) { return rust[i]; }

	void set_strength(int i, int value) {
		cpp[i].Strength = (short)value;
		cnc_radio_td_set_strength(rust[i], value);
	}

	void wire(int i, int j) {
		cpp[i].Radio = &cpp[j];
		cnc_radio_td_set_radio(rust[i], rust[j]);
	}

	void unwire(int i) {
		cpp[i].Radio = 0;
		cnc_radio_td_radio_off(rust[i]);
	}
};

/// Both halves' view of one radio.
void compare_state(Fixture &f, int i, char const *label, int &index) {
	RadioClass &c = f.cpp[i];
	void *r = f.rust[i];
	check_eq((unsigned long)c.LastMessage, (unsigned long)cnc_radio_td_last_message(r),
	         label, index++);
	check_eq((unsigned long)(unsigned short)c.Strength,
	         (unsigned long)(unsigned short)cnc_radio_td_strength(r), label, index++);
	check_eq((unsigned long)(c.Radio != 0),
	         (unsigned long)cnc_radio_td_in_radio_contact(r), label, index++);
	check_eq((unsigned long)c.IsInLimbo, (unsigned long)cnc_radio_td_is_in_limbo(r),
	         label, index++);
	check_eq((unsigned long)c.IsToDisplay,
	         (unsigned long)cnc_radio_td_is_to_display(r), label, index++);
	check_eq((unsigned long)c.MarkCalls, (unsigned long)cnc_radio_td_mark_calls(r),
	         label, index++);
}

/// Compare radio `i`'s contact with expected partner `expected` (or -1 for
/// none), on both sides.
void compare_contact(Fixture &f, int i, int expected, char const *label,
                     int &index) {
	int found = -1;
	for (int j = 0; j < 3; j++) {
		if (f.cpp[i].Radio == &f.cpp[j]) found = j;
	}
	check_eq((unsigned long)(expected < 0 ? 0u : 1u),
	         (unsigned long)(found < 0 ? 0u : 1u), label, index++);
	if (found >= 0 && expected >= 0) {
		check_eq((unsigned long)expected, (unsigned long)found, label, index++);
		check_eq(1u, (unsigned long)cnc_radio_td_radio_is(f.rust[i], f.rust[expected]),
		         label, index++);
	}
	if (expected < 0) {
		check(f.cpp[i].Radio == 0, label, index++);
		check_eq(0u, (unsigned long)cnc_radio_td_in_radio_contact(f.rust[i]),
		         label, index++);
	}
}

/// One transmit call on both sides, with the parameter compared too.
void compare_transmit(Fixture &f, int from, int to, int message, char const *label,
                      int &index, bool explicit_target = true) {
	long cparam = 0;
	int64_t rparam = 0;
	int c;
	int r;
	if (explicit_target) {
		c = (int)f.cpp[from].Transmit_Message((RadioMessageType)message, cparam,
		                                    (to < 0) ? 0 : f.c(to));
		r = cnc_radio_td_transmit(f.r(from), message, &rparam,
		                          (to < 0) ? 0 : f.r(to));
	} else {
		c = (int)f.cpp[from].Transmit_Message((RadioMessageType)message,
		                                    (to < 0) ? 0 : f.c(to));
		r = cnc_radio_td_transmit_with_lparam(f.r(from), message,
		                                      (to < 0) ? 0 : f.r(to));
	}
	check_eq((unsigned long)c, (unsigned long)r, label, index++);
	check_eq((unsigned long)cparam, (unsigned long)rparam, label, index++);
}

/// One receive call on both sides.
void compare_receive(Fixture &f, int to, int from, int message, char const *label,
                     int &index) {
	long cparam = 0;
	int64_t rparam = 0;
	int c = (int)f.cpp[to].Receive_Message(f.c(from), (RadioMessageType)message,
	                                       cparam);
	int r = cnc_radio_td_receive(f.r(to), f.r(from), message, &rparam);
	check_eq((unsigned long)c, (unsigned long)r, label, index++);
	check_eq((unsigned long)cparam, (unsigned long)rparam, label, index++);
}

/// One limbo call on both sides.
int cpp_limbo_result(Fixture &f, int i) {
	return f.cpp[i].Limbo() ? 1 : 0;
}

void compare_limbo(Fixture &f, int i, char const *label, int &index) {
	int c = cpp_limbo_result(f, i);
	int r = cnc_radio_td_limbo(f.r(i));
	check_eq((unsigned long)c, (unsigned long)r, label, index++);
}

} // namespace

int main() {
	int index = 0;

	// The enumerators are the shipped `DEFINES.H` values.
	std::printf("==> the enumerator values\n");
	{
		index++;
		check_eq(0, (unsigned long)RADIO_STATIC, "RADIO_STATIC", index);
		check_eq(1, (unsigned long)RADIO_ROGER, "RADIO_ROGER", index);
		check_eq(2, (unsigned long)RADIO_HELLO, "RADIO_HELLO", index);
		check_eq(3, (unsigned long)RADIO_OVER_OUT, "RADIO_OVER_OUT", index);
		check_eq(10, (unsigned long)RADIO_NEGATIVE, "RADIO_NEGATIVE", index);
		check_eq(13, (unsigned long)RADIO_REDRAW, "RADIO_REDRAW", index);
		check_eq(35, (unsigned long)RADIO_COUNT, "RADIO_COUNT", index);
		check_eq(35u, cnc_radio_td_message_count(), "Rust RADIO_COUNT", index);
	}

	// The table: 35 slots, 33 strings, the last two null.
	std::printf("==> the message table\n");
	{
		int strings = 0;
		for (int i = 0; i < (int)RADIO_COUNT; i++) {
			char const *c = RadioClass::Messages[i];
			char const *r = cnc_radio_td_message(i);
			index++;
			check_eq((unsigned long)(c == 0), (unsigned long)(r == 0),
			         "slot null-ness", index);
			if (c && r) {
				strings++;
				check(std::strcmp(c, r) == 0, "message text", index);
			}
		}
		check_eq(33, (unsigned long)strings, "the table spells 33 strings", index++);
		check(RadioClass::Messages[33] == 0, "C++ RADIO_NEED_REPAIR is null", index++);
		check(RadioClass::Messages[34] == 0, "C++ RADIO_ON_DEPOT is null", index++);
		check(cnc_radio_td_message(33) == 0, "Rust RADIO_NEED_REPAIR is null", index++);
		check(cnc_radio_td_message(34) == 0, "Rust RADIO_ON_DEPOT is null", index++);
		check(cnc_radio_td_message((int)RADIO_COUNT) == 0,
		      "past the bound is null", index++);
		check_eq((unsigned long)std::strlen(RadioClass::Messages[RADIO_STATIC]),
		         (unsigned long)std::strlen(cnc_radio_td_message(RADIO_STATIC)),
		         "the non-message's text length", index++);
	}

	// A fresh radio.
	std::printf("==> a fresh radio\n");
	{
		Fixture f;
		compare_state(f, 0, "fresh state", index);
		compare_contact(f, 0, -1, "fresh contact", index);
		check_eq(RADIO_STATIC, (unsigned long)f.cpp[0].LastMessage,
		         "fresh LastMessage", index++);
	}

	// No target: RADIO_STATIC and nothing changes.
	std::printf("==> no target\n");
	{
		Fixture f;
		compare_transmit(f, 0, -1, RADIO_HELLO, "no-target hello", index);
		compare_state(f, 0, "untouched by a no-target transmit", index);
		compare_contact(f, 0, -1, "still no contact", index);
	}

	// HELLO to a live receiver establishes both ends.
	std::printf("==> hello to a live receiver\n");
	{
		Fixture f;
		f.set_strength(1, 1);
		compare_transmit(f, 0, 1, RADIO_HELLO, "hello answered", index);
		compare_contact(f, 0, 1, "caller tuned to receiver", index);
		compare_contact(f, 1, 0, "receiver tuned to caller", index);
		compare_state(f, 0, "caller state", index);
		compare_state(f, 1, "receiver state", index);
		check_eq(RADIO_HELLO, (unsigned long)f.cpp[1].LastMessage,
		         "receiver heard the hello", index++);
	}

	// HELLO from a strung caller: contact exists, so the dead receiver's base
	// answers STATIC and the caller reports NEGATIVE.
	std::printf("==> hello to a dead receiver\n");
	{
		Fixture f;
		f.set_strength(0, 1);
		compare_transmit(f, 0, 1, RADIO_HELLO, "dead receiver refuses", index);
		compare_contact(f, 0, -1, "caller not tuned", index);
		compare_contact(f, 1, -1, "receiver not tuned", index);
		compare_state(f, 1, "receiver state", index);
	}

	// HELLO to a receiver already talking to a third object.
	std::printf("==> hello to a busy receiver\n");
	{
		Fixture f;
		f.set_strength(1, 1);
		f.wire(1, 2);
		compare_transmit(f, 0, 1, RADIO_HELLO, "busy receiver refuses", index);
		compare_contact(f, 0, -1, "caller not tuned", index);
		compare_contact(f, 1, 2, "receiver keeps the third", index);
		compare_state(f, 1, "receiver state", index);
	}

	// HELLO over an existing pair: OVER_OUT first, then re-establish.
	std::printf("==> hello over an existing pair\n");
	{
		Fixture f;
		f.wire(0, 1);
		f.wire(1, 0);
		f.set_strength(1, 1);
		compare_transmit(f, 0, 1, RADIO_HELLO, "re-established", index);
		compare_contact(f, 0, 1, "caller re-tuned", index);
		compare_contact(f, 1, 0, "receiver re-tuned", index);
		compare_state(f, 1, "receiver state", index);
	}

	// OVER_OUT from the contact ends the conversation.
	std::printf("==> over out from the contact\n");
	{
		Fixture f;
		f.wire(0, 1);
		f.wire(1, 0);
		compare_receive(f, 1, 0, RADIO_OVER_OUT, "receiver answers roger", index);
		compare_contact(f, 1, -1, "receiver drops the contact", index);
		compare_contact(f, 0, 1, "the sender is untouched", index);
		compare_state(f, 1, "receiver state", index);
	}

	// OVER_OUT from a stranger falls through to the base.
	std::printf("==> over out from a stranger\n");
	{
		Fixture f;
		f.wire(1, 2);
		compare_receive(f, 1, 0, RADIO_OVER_OUT, "stranger is static", index);
		compare_contact(f, 1, 2, "the contact is kept", index);
		compare_state(f, 1, "receiver state", index);
	}

	// REDRAW is the base's one ROGER, and it marks.
	std::printf("==> redraw is the base's roger\n");
	{
		Fixture f;
		compare_receive(f, 1, 0, RADIO_REDRAW, "redraw answered", index);
		compare_state(f, 1, "receiver state", index);
		check_eq(RADIO_REDRAW, (unsigned long)f.cpp[1].LastMessage,
		         "LastMessage recorded the redraw, not the answer", index++);
		check_eq(1u, (unsigned long)f.cpp[1].MarkCalls, "one mark", index++);
	}

	// Every other message is carrier traffic.
	std::printf("==> carrier messages\n");
	{
		Fixture f;
		for (int m = 4; m < 33; m++) {
			if (m == RADIO_HELLO || m == RADIO_OVER_OUT || m == RADIO_REDRAW) {
				continue;
			}
			compare_receive(f, 1, 0, m, "carrier static", index);
			compare_state(f, 1, "receiver state", index);
			check_eq((unsigned long)m, (unsigned long)f.cpp[1].LastMessage,
			         "LastMessage recorded the message", index++);
		}
	}

	// Limbo breaks contact before the base guard.
	std::printf("==> limbo breaks contact before the guard\n");
	{
		Fixture f;
		f.wire(0, 1);
		f.wire(1, 0);
		cnc_radio_td_set_game_active(0);
		GameActive = false;
		compare_limbo(f, 0, "inactive limbo refused", index);
		compare_contact(f, 0, -1, "contact broken anyway", index);
		compare_contact(f, 1, -1, "partner cleared", index);
		compare_state(f, 0, "object state", index);
		compare_state(f, 1, "partner state", index);
	}

	// A live limbo sets both flags once.
	std::printf("==> a live limbo\n");
	{
		Fixture f;
		f.wire(0, 1);
		f.wire(1, 0);
		cnc_radio_td_set_game_active(1);
		GameActive = true;
		compare_limbo(f, 0, "limbo accepted", index);
		compare_state(f, 0, "object state", index);
		compare_contact(f, 0, -1, "contact broken", index);
		compare_state(f, 1, "partner state", index);
		compare_limbo(f, 0, "second limbo refused", index);
		compare_state(f, 0, "object state", index);
		check_eq(1u, (unsigned long)f.cpp[0].MarkCalls, "one mark only", index++);
	}

	// Limbo with no contact still limboes.
	std::printf("==> limbo without contact\n");
	{
		Fixture f;
		cnc_radio_td_set_game_active(1);
		GameActive = true;
		compare_limbo(f, 0, "limbo accepted", index);
		compare_state(f, 0, "object state", index);
		check_eq(1u, (unsigned long)f.cpp[0].MarkCalls, "one mark", index++);
	}

	// The second overload forwards LParam and does not write it.
	std::printf("==> the LParam overload\n");
	{
		Fixture f;
		f.set_strength(1, 1);
		LParam = 0x1234;
		cnc_radio_td_set_lparam(0x1234);
		compare_transmit(f, 0, 1, RADIO_HELLO, "hello through LParam", index, false);
		check_eq((unsigned long)LParam, (unsigned long)cnc_radio_td_lparam(),
		         "LParam unchanged", index++);
		compare_contact(f, 0, 1, "contact established", index);
		compare_state(f, 1, "receiver state", index);
	}

	// A null target uses the recorded contact, through the TechnoClass cast.
	std::printf("==> a null target uses the contact\n");
	{
		Fixture f;
		f.wire(0, 1);
		compare_transmit(f, 0, -1, 4, "to the recorded contact", index);
		compare_state(f, 1, "receiver heard it", index);
		check_eq(4u, (unsigned long)f.cpp[1].LastMessage, "recorded message", index++);
	}

	// Radio_Off drops the contact; the getters round-trip.
	std::printf("==> contact helpers\n");
	{
		Fixture f;
		f.wire(0, 1);
		compare_contact(f, 0, 1, "wired", index);
		f.unwire(0);
		compare_contact(f, 0, -1, "off", index);
		check_eq(0u, (unsigned long)cnc_radio_td_in_radio_contact(f.r(0)),
		         "rust off", index++);
	}

	// The answer to a dead receiver is NEGATIVE, not the base's STATIC: the
	// caller maps a non-ROGER answer to NEGATIVE in the HELLO branch.
	std::printf("==> the hello refusal is negative\n");
	{
		Fixture f;
		long cparam = 0;
		int64_t rparam = 0;
		int c = (int)f.cpp[0].Transmit_Message(RADIO_HELLO, cparam, f.c(1));
		int r = cnc_radio_td_transmit(f.r(0), RADIO_HELLO, &rparam, f.r(1));
		check_eq(RADIO_NEGATIVE, (unsigned long)c, "C++ negative", index++);
		check_eq((unsigned long)c, (unsigned long)r, "both negative", index++);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
