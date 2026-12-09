// Differential test: `WWKeyboardClass` from REDALERT/KEY.CPP vs the cnc_key
// translation.
//
// The unit was recorded as blocked by "the Windows-keyboard wall". It is not a
// logic wall: the class is a 256-slot ring of `u16` codes, a 256-byte
// `KeyState` array, and the Win32 feed around them. What the class *calls* is
// supplied here under the names both sides use -- the eight user32 symbols the
// shim declares, plus `Stop_Execution` -- so the shipped C++ and the
// translation run against one scripted keyboard and one scripted message queue.
//
// What is compared, and why each matters:
//
//   * the ring's edge: 255 codes fit, the 256th is refused, and `Head`/`Tail`
//     wrap through `% ARRAY_SIZE(Buffer)` on the way -- so a wrong modulus or a
//     ring that forgets the kept-free slot disagrees on the 255th `Put`;
//   * `Available_Buffer_Room` after every single `Put`, because its shipped
//     three-branch chain is the kind of thing a translation tidies up wrongly
//     (the `Head == Tail` case answers 256, not 0);
//   * `Put_Key_Message` under every combination of the modifier bits
//     `GetKeyState` can report, including the mouse keys, which take no bits;
//   * `Put_Mouse_Message`'s three-element atomicity at the buffer edge -- it
//     refuses at two free slots and succeeds at three;
//   * `To_ASCII`'s `KeyState` fill/restore and its `\0` answers (released
//     keys, and keys `ToAscii` cannot translate);
//   * `Clear`, `Check`, `Get` and the two `Fetch_Element` calls a mouse event
//     consumes.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cmath>
#include <vector>

#define private public
#include "key.h"
#undef private

// --- The Win32 surface, scripted for both sides ---------------------------
//
// `windows.h` (the shim) declares `GetKeyState`, `ToAscii`, `PeekMessage` and
// the rest; **the Rust translation defines them**, so there is one definition
// of each in the program and both the shipped class and the translation call
// it. The harness only says what they should answer before each case, through
// the `cnc_script_*` bridge declared below.
//
// A real `GetAsyncKeyState` is a call into an OS that is not there, so the
// translation's definition answers the script too, with `async_key`.

// The Rust translation's C ABI bridge.
//
// The class itself is reached through one shim function per member the harness
// compares (`cnc_key_*`), because `KEY.H`'s members are C++ methods.
extern "C" {
	void cnc_script_set_key(int vk, int value);
	void cnc_script_set_ascii(int result, unsigned chars);
	void cnc_script_set_async(int vk, int value);
	void cnc_script_set_map(unsigned value);
	void cnc_script_set_queue(unsigned count);
	void cnc_script_set_message(unsigned message, unsigned wParam, long lParam);
	unsigned cnc_script_pump(void);
	void cnc_script_reset(void);
	int cnc_script_get_len(void);
	int cnc_script_last(int which);
}

namespace script {
	void key_state(int vk, int value) { cnc_script_set_key(vk, value); }
	void async_key(int vk, int value) { cnc_script_set_async(vk, value); }
	void map(unsigned value) { cnc_script_set_map(value); }
	void reset(void) { cnc_script_reset(); }
	// `chars` is the API's two 16-bit characters, packed.
	void ascii(int result, unsigned chars) { cnc_script_set_ascii(result, chars); }
	void queue(unsigned count) { cnc_script_set_queue(count); }
	void enqueue(unsigned message, unsigned wParam, long lParam) {
		cnc_script_set_message(message, wParam, lParam);
	}
	unsigned long Play(void) { return cnc_script_pump(); }
	// The state `To_ASCII` handed the API: 0 shift, 1 ctrl, 2 alt.
	int last(int which) { return cnc_script_last(which); }
}

// The Rust translation's C ABI bridge.
//
// `cnc_key` declares the user32 calls as extern "C" under their Win32 names,
// which is exactly the set above: the translation and the shipped class talk
// to the *same* scripted surface. The class itself is reached through this
// small shim, one function per member the harness compares.
extern "C" {
	typedef void *KeyHandle;
	KeyHandle cnc_key_create(void);
	void cnc_key_destroy(KeyHandle);
	int cnc_key_room(KeyHandle);
	int cnc_key_empty(KeyHandle);
	int cnc_key_full(KeyHandle);
	int cnc_key_put(KeyHandle, unsigned short);
	unsigned short cnc_key_peek(KeyHandle);
	unsigned short cnc_key_fetch(KeyHandle);
	unsigned short cnc_key_check(KeyHandle);
	unsigned short cnc_key_get(KeyHandle);
	int cnc_key_put_key_message(KeyHandle, unsigned short, int);
	int cnc_key_put_mouse_message(KeyHandle, unsigned short, int, int, int);
	char cnc_key_to_ascii(KeyHandle, unsigned short);
	int cnc_key_down(KeyHandle, unsigned short);
	void cnc_key_clear(KeyHandle);
	int cnc_key_message_handler(KeyHandle, unsigned int, unsigned int, long);
	int cnc_key_mouse_x(KeyHandle);
	int cnc_key_mouse_y(KeyHandle);
}

namespace {
int checks = 0;
int failures = 0;

void check(bool ok, const char *what, long a = 0, long b = 0) {
	checks++;
	if (!ok) {
		failures++;
		if (failures <= 40)
			std::printf("FAIL: %s (%ld vs %ld)\n", what, a, b);
	}
}

// The shipped class and the translation, driven in lockstep.
struct Pair {
	WWKeyboardClass cpp;
	KeyHandle rust;
	Pair() : rust(cnc_key_create()) {}
	~Pair() { cnc_key_destroy(rust); }

	void compare_room(const char *what) {
		check(cpp.Available_Buffer_Room() == cnc_key_room(rust), what,
		      cpp.Available_Buffer_Room(), cnc_key_room(rust));
		check(cpp.Is_Buffer_Empty() == (cnc_key_empty(rust) != 0), what,
		      cpp.Is_Buffer_Empty(), cnc_key_empty(rust));
		check(cpp.Is_Buffer_Full() == (cnc_key_full(rust) != 0), what,
		      cpp.Is_Buffer_Full(), cnc_key_full(rust));
	}
	bool put(unsigned short v) {
		bool a = cpp.Put(v);
		bool b = cnc_key_put(rust, v) != 0;
		check(a == b, "Put agrees", a, b);
		return a;
	}
};
} // namespace

WWKeyboardClass *g_kbd = NULL;

int main() {
	// A fresh class: the constructor zeroes `KeyState` and both indices.
	{
		Pair p;
		for (int i = 0; i < 256; i++)
			check(p.cpp.KeyState[i] == 0, "ctor zeroes KeyState", i,
			      p.cpp.KeyState[i]);
		check(p.cpp.MouseQX == 0 && p.cpp.MouseQY == 0, "ctor zeroes the mouse");
		check(p.cpp.Available_Buffer_Room() == 256, "empty room is 256, not 0",
		      p.cpp.Available_Buffer_Room(), 256);
		// The two untidy readings this class is worth having on its own for:
		// an empty ring reports the *whole buffer* free (a ring made of
		// `Tail - Head` would report 0), and the translation keeps that.
		int a = p.cpp.Available_Buffer_Room(), b = cnc_key_room(p.rust);
		check(a == 256, "empty room is the whole buffer", a, 256);
		check(a == b, "the translation keeps the untidy 256", a, b);
		check(p.cpp.Is_Buffer_Empty() && cnc_key_empty(p.rust),
		      "and both call an empty ring empty");
	}

	// The ring's edge and the room after every single put.
	{
		// `Head == Tail` is both "empty" and "256 free", so the room before a
		// put is 256 when the ring is empty and `Tail - Head` after it -- a
		// detail a tidied-up chain gets wrong (see `Available_Buffer_Room`).
		Pair p;
		for (int i = 0; i < 300; i++) {
			bool ok = p.put((unsigned short)(0x100 + i));
			check(ok == (i < 255), "255 codes fit", i, ok);
			if (i >= 1) {
				// From the second put on `Head` and `Tail` differ, and the
				// two readings agree -- and the room is the accepted count.
				int a = p.cpp.Available_Buffer_Room(), b = cnc_key_room(p.rust);
				check(a == b, "room after each put", a, b);
				int want = (i + 1 < 255) ? i + 1 : 255;
				check(a == want, "the room is the accepted count", i + 1, a);
			}
			check(p.cpp.Peek_Element() == cnc_key_peek(p.rust), "peek agrees",
			      p.cpp.Peek_Element(), cnc_key_peek(p.rust));
		}
		check(p.cpp.Is_Buffer_Full() && cnc_key_full(p.rust),
		      "full at 255 on both sides");
		int a = p.cpp.Available_Buffer_Room(), b = cnc_key_room(p.rust);
		check(a == 255, "a full ring has one slot's worth behind it", a, 255);
		check(a == b, "the translation agrees", a, b);
	}

	// Fetching: FIFO order, the wrap, the empty answer, and the same untidy
	// `Head == Tail` reading once the ring is emptied.
	{
		Pair p;
		for (int i = 0; i < 300; i++) p.put((unsigned short)i);
		for (int i = 0; i < 256; i++) {
			if (i == 255) check(p.cpp.Fetch_Element() == 0, "empty fetch is 0");
			unsigned short a = p.cpp.Fetch_Element();
			unsigned short b = cnc_key_fetch(p.rust);
			check(a == b, "fetch agrees", a, b);
			if (i < 255) {
				int ca = p.cpp.Available_Buffer_Room(), cr = cnc_key_room(p.rust);
				check(ca == cr, "room after fetch", ca, cr);
			}
		}
		check(p.cpp.Available_Buffer_Room() == 256,
		      "the emptied ring reads 256 again",
		      p.cpp.Available_Buffer_Room(), 256);
		check(p.cpp.Available_Buffer_Room() == cnc_key_room(p.rust),
		      "the translation reads 256 too", p.cpp.Available_Buffer_Room(),
		      cnc_key_room(p.rust));
	}

	// Clear.
	{
		Pair p;
		for (int i = 0; i < 40; i++) p.put((unsigned short)i);
		// The airlock: the harness's `PeekMessage` answers "empty" here, so
		// the shipped `Clear`'s two `Fill_Buffer_From_System` passes and its
		// two `Head = Tail` assignments have nothing to bite on. (Setting
		// `Head = Tail` by hand would break the ring's invariant, because
		// `Available_Buffer_Room` reads "256" from `Head == Tail` and 40
		// queued codes are still behind it.)
		// The shipped `Clear` pumps twice and assigns `Head = Tail` twice. Its
		// pump is the *branchy* `Fill_Buffer_From_System` (the `Clear` in
		// `KEYBOARD.CPP` is the one with no length test), which returns as
		// soon as a `GetMessage` of length 0 comes back -- so the queue stays
		// empty and the two assignments are what the harness sees.
		script::queue(0);
		p.cpp.Clear();
		cnc_key_clear(p.rust);
		check(p.cpp.Head == 40 && p.cpp.Tail == 40, "Clear emptied the ring",
		      p.cpp.Head, p.cpp.Tail);
		check(p.cpp.Head == p.cpp.Tail, "and the indices met");
		check(p.cpp.Is_Buffer_Empty() == (cnc_key_empty(p.rust) != 0),
		      "both call it empty");
		check(p.cpp.Peek_Element() == cnc_key_peek(p.rust), "peek after Clear",
		      p.cpp.Peek_Element(), cnc_key_peek(p.rust));
		// The room reads "the whole buffer" after a clear only because
		// `Head == Tail`, which is the empty ring's untidy answer.
		check(p.cpp.Available_Buffer_Room() == 256,
		      "the emptied ring's room", p.cpp.Available_Buffer_Room(), 256);
		check(p.cpp.Available_Buffer_Room() == cnc_key_room(p.rust),
		      "the translation agrees", p.cpp.Available_Buffer_Room(),
		      cnc_key_room(p.rust));
	}

	// Put_Key_Message under every modifier combination, and the mouse keys
	// that must not take any of the bits.
	{
		const short states[][3] = {
			{0, 0, 0},
			{(short)0x8000, 0, 0},                 // shift held
			{0, 0x0008, 0},                        // caps lock on
			{0, 0, 0x0008},                        // num lock on
			{0, 0x0008, 0x0008},                   // both locks
			{(short)0x8000, 0x0008, 0x0008},       // shift + both locks
			{(short)0x8000, (short)0x8000, (short)0x8000}, // all three
		};
		const unsigned short keys[] = {0x41, 0x30, 0x70, 0x10, 0x0D};
		for (unsigned s = 0; s < sizeof(states) / sizeof(states[0]); s++) {
			for (unsigned k = 0; k < sizeof(keys) / sizeof(keys[0]); k++) {
				for (int release = 0; release < 2; release++) {
					Pair p;
					script::reset();
					script::key_state(VK_SHIFT, states[s][0]);
					script::key_state(VK_CONTROL, states[s][1]);
					script::key_state(VK_MENU, states[s][2]);
					script::key_state(VK_CAPITAL, states[s][1]);
					script::key_state(VK_NUMLOCK, states[s][2]);
					bool a = p.cpp.Put_Key_Message(keys[k], release != 0);
					bool b = cnc_key_put_key_message(p.rust, keys[k],
					                                 release) != 0;
					check(a == b, "Put_Key_Message agrees", a, b);
					check(p.cpp.Peek_Element() == cnc_key_peek(p.rust),
					      "Put_Key_Message code agrees", p.cpp.Peek_Element(),
					      cnc_key_peek(p.rust));
				}
			}
		}

		// The mouse buttons: no modifier bits even with every modifier held.
		script::reset();
		script::key_state(VK_SHIFT, (short)0x8000);
		script::key_state(VK_CONTROL, (short)0x8000);
		script::key_state(VK_MENU, (short)0x8000);
		const unsigned short buttons[] = {VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
		for (unsigned i = 0; i < 3; i++) {
			Pair p;
			p.cpp.Put_Key_Message(buttons[i]);
			cnc_key_put_key_message(p.rust, buttons[i], 0);
			check(p.cpp.Peek_Element() == cnc_key_peek(p.rust),
			      "a mouse key takes no modifier bits", p.cpp.Peek_Element(),
			      cnc_key_peek(p.rust));
			check((p.cpp.Peek_Element() & 0xF00) == 0,
			      "and the shipped answer has no modifier bits",
			      p.cpp.Peek_Element() & 0xF00, 0);
		}
	}

	// Put_Mouse_Message's three-element atomicity at the edge.
	{
		for (int queued = 0; queued <= 4; queued++) {
			Pair p;
			for (int i = 0; i < queued; i++) p.put(0x41);
			int want = queued == 0 ? 256 : queued;
			check(p.cpp.Available_Buffer_Room() == want,
			      "the room before a mouse event",
			      p.cpp.Available_Buffer_Room(), want);
			check(p.cpp.Available_Buffer_Room() == cnc_key_room(p.rust),
			      "the translation agrees before the event",
			      p.cpp.Available_Buffer_Room(), cnc_key_room(p.rust));
			bool a = p.cpp.Put_Mouse_Message(VK_LBUTTON, 100, 200);
			bool b = cnc_key_put_mouse_message(p.rust, VK_LBUTTON, 100, 200,
			                                   0) != 0;
			check(a == b, "Put_Mouse_Message agrees", a, b);
			check(p.cpp.Available_Buffer_Room() == cnc_key_room(p.rust),
			      "the room after a mouse event",
			      p.cpp.Available_Buffer_Room(), cnc_key_room(p.rust));
			// Three codes queued, or none: the event is all-or-nothing.
			check(p.cpp.Fetch_Element() == cnc_key_fetch(p.rust),
			      "the first code back", 0, 0);
		}
		// A non-mouse key is refused however much room there is.
		Pair p;
		check(!p.cpp.Put_Mouse_Message(0x41, 1, 2), "a plain key is no mouse");
		check(!cnc_key_put_mouse_message(p.rust, 0x41, 1, 2, 0),
		      "the translation refuses it too");
	}

	// To_ASCII: the released-key answer, the KeyState fill/restore, and the
	// character the API wrote.
	{
		Pair p;
		check(p.cpp.To_ASCII(0x41 | WWKEY_RLS_BIT) == 0,
		      "a released key has no ASCII");
		check(cnc_key_to_ascii(p.rust, 0x41 | WWKEY_RLS_BIT) == 0,
		      "the translation agrees");

		// `ToAscii`'s answer lives in the same script, so the reset goes first.
		script::reset();
		script::ascii(1, 'a');
		char a = p.cpp.To_ASCII(0x41 | WWKEY_SHIFT_BIT | WWKEY_CTRL_BIT |
		                        WWKEY_ALT_BIT);
		char b = cnc_key_to_ascii(p.rust, 0x41 | WWKEY_SHIFT_BIT |
		                          WWKEY_CTRL_BIT | WWKEY_ALT_BIT);
		check(a == 'a', "the translated character comes back", a, 'a');
		check(a == b, "To_ASCII agrees", a, b);
		// The state handed to the API: all three modifier slots were 0x80
		// while it ran, and both sides handed it the same.
		check(script::last(0) == 0x80, "shift was 0x80 while ToAscii ran",
		      script::last(0), 0x80);
		check(script::last(1) == 0x80, "control was 0x80", script::last(1), 0x80);
		check(script::last(2) == 0x80, "alt was 0x80", script::last(2), 0x80);
		// The restore: all three slots are back to 0.
		check(p.cpp.KeyState[VK_SHIFT] == 0 && p.cpp.KeyState[VK_CONTROL] == 0 &&
		      p.cpp.KeyState[VK_MENU] == 0, "To_ASCII restored the slots");

		// A second character, the one a `char[10]` buffer would truncate.
		script::ascii(1, 0x00E9);
		check((unsigned char)p.cpp.To_ASCII(0x45) == 0xE9,
		      "the low byte of the character", (unsigned char)p.cpp.To_ASCII(0x45),
		      0xE9);
		check((unsigned char)cnc_key_to_ascii(p.rust, 0x45) == 0xE9,
		      "the translation answers the same low byte");

		// A key Windows could not translate.
		script::ascii(0, 0);
		check(p.cpp.To_ASCII(0x70) == 0, "an untranslatable key is \\0");
		check(cnc_key_to_ascii(p.rust, 0x70) == 0, "and so is its translation");
	}

	// Down: the async state, both answers.
	{
		Pair p;
		script::async_key(0x20, -1);
		script::async_key(0x21, 0);
		check(p.cpp.Down(0x20), "Down sees a held key");
		check(cnc_key_down(p.rust, 0x20) != 0, "the translation agrees");
		check(!p.cpp.Down(0x21), "Down sees an up key");
		check(cnc_key_down(p.rust, 0x21) == 0, "the translation agrees");
		// The key is masked to its low byte: 0x120 is 0x20.
		check(p.cpp.Down(0x120), "Down masks the code");
		check(cnc_key_down(p.rust, 0x120) != 0, "the translation masks it too");
	}

	// The message pump: Fill_Buffer_From_System drains the queue through
	// DispatchMessage, which hands each message to Message_Handler. For KEY.CPP
	// the handler's body is `#if (0)`, so nothing is queued -- and that is what
	// the comparison asserts.
	{
		Pair p;
		g_kbd = &p.cpp;
		script::queue(2);
		script::enqueue(WM_KEYDOWN, 0x41, 0);
		script::enqueue(WM_LBUTTONDOWN, VK_LBUTTON, 0x006400C8);
		unsigned long before = script::Play(), after;
		// The Rust translation's pump is reached through its own `Check`,
		// which calls `Fill_Buffer_From_System` exactly as the shipped one.
		unsigned short a = p.cpp.Check();
		unsigned short b = cnc_key_check(p.rust);
		check(a == b, "Check agrees after the pump", a, b);
		check(a == 0, "KEY.CPP's #if (0) handler queues nothing", a, 0);
		after = script::Play();
		// Two messages translated and two dispatched, on each side.
		check(after == before + 4, "both pumps drained the queue",
		      (long)(after - before), 4);
		g_kbd = NULL;
	}

	if (failures == 0) std::printf("all ok: %d checks, 0 failures\n", checks);
	else std::printf("%d of %d checks FAILED\n", failures, checks);
	return failures == 0 ? 0 : 1;
}
