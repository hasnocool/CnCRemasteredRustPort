// Differential test: `WWKeyboardClass` from REDALERT/KEYBOARD.CPP vs the
// cnc_keyboard translation.
//
// `KEYBOARD.CPP` and `KEY.CPP` share every ring body; the differences are the
// ones this harness drives:
//
//   * `Clear` (`KEYBOARD.CPP:375-378`) is `Head = Tail` and does not pump the
//     message queue -- the scripted queue makes that observable;
//   * `Message_Handler` (`KEYBOARD.CPP:381-466`) is live and returns `void`:
//     key messages go through `Put_Key_Message`, and each mouse button queues
//     its code followed by `LOWORD(lParam)` and `HIWORD(lParam)`, with a double
//     click queuing the pair twice.
//
// The Win32 surface is the Rust translation's (`cnc_key`'s scripted
// `GetKeyState`/`PeekMessage`/`ToAscii`/...), so the shipped C++ class and the
// Rust class run against one keyboard and one message queue.
//
// Build/run manually from the repository root:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/key -isystem cpp/win32shim cpp/harness/keyboard_diff.cpp \
//     cpp/extracted/key/key.cpp rust/target/release/libcnc_keyboard.a \
//     -lpthread -ldl -lm -o /tmp/cnc_keyboard_diff && /tmp/cnc_keyboard_diff
#include <cstdio>
#include <cstring>
#include <vector>

#define private public
#include "keyboard.h"
#undef private

extern "C" {
void cnc_script_set_key(int vk, int value);
void cnc_script_set_async(int vk, int value);
void cnc_script_set_ascii(int result, unsigned chars);
void cnc_script_set_map(unsigned value);
void cnc_script_set_queue(unsigned count);
void cnc_script_set_message(unsigned message, unsigned wParam, long lParam);
unsigned cnc_script_pump(void);
void cnc_script_reset(void);
int cnc_script_get_len(void);
int cnc_script_last(int which);

typedef void *KeyboardHandle;
KeyboardHandle cnc_keyboard_create(void);
void cnc_keyboard_destroy(KeyboardHandle);
int cnc_keyboard_empty(KeyboardHandle);
int cnc_keyboard_full(KeyboardHandle);
int cnc_keyboard_put(KeyboardHandle, unsigned short);
unsigned short cnc_keyboard_peek(KeyboardHandle);
unsigned short cnc_keyboard_fetch(KeyboardHandle);
unsigned short cnc_keyboard_check(KeyboardHandle);
int cnc_keyboard_put_key_message(KeyboardHandle, unsigned short, int);
char cnc_keyboard_to_ascii(KeyboardHandle, unsigned short);
int cnc_keyboard_down(KeyboardHandle, unsigned short);
void cnc_keyboard_clear(KeyboardHandle);
void cnc_keyboard_message_handler(KeyboardHandle, unsigned int, unsigned int, long);
int cnc_keyboard_mouse_x(KeyboardHandle);
int cnc_keyboard_mouse_y(KeyboardHandle);
}

namespace script {
void reset(void) { cnc_script_reset(); }
void key_state(int vk, int value) { cnc_script_set_key(vk, value); }
void async_key(int vk, int value) { cnc_script_set_async(vk, value); }
void ascii(int result, unsigned chars) { cnc_script_set_ascii(result, chars); }
void queue(unsigned count) { cnc_script_set_queue(count); }
void enqueue(unsigned message, unsigned wParam, long lParam)
{
	cnc_script_set_message(message, wParam, lParam);
}
unsigned long Play(void) { return cnc_script_pump(); }
int last(int which) { return cnc_script_last(which); }
} // namespace script

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const char *what, long a = 0, long b = 0)
{
	checks++;
	if (!ok) {
		failures++;
		if (failures <= 40)
			std::printf("FAIL: %s (%ld vs %ld)\n", what, a, b);
	}
}

struct Pair {
	WWKeyboardClass cpp;
	KeyboardHandle rust;
	Pair() : rust(cnc_keyboard_create()) {}
	~Pair() { cnc_keyboard_destroy(rust); }

	bool put(unsigned short v)
	{
		bool a = cpp.Put(v);
		bool b = cnc_keyboard_put(rust, v) != 0;
		check(a == b, "Put agrees", a, b);
		return a;
	}

	std::vector<unsigned short> drain_cpp()
	{
		std::vector<unsigned short> out;
		while (!cpp.Is_Buffer_Empty())
			out.push_back(cpp.Fetch_Element());
		return out;
	}

	std::vector<unsigned short> drain_rust()
	{
		std::vector<unsigned short> out;
		while (!cnc_keyboard_empty(rust))
			out.push_back(cnc_keyboard_fetch(rust));
		return out;
	}

	void compare_ring(const char *what)
	{
		check(cpp.Is_Buffer_Empty() == (cnc_keyboard_empty(rust) != 0), what,
		      cpp.Is_Buffer_Empty(), cnc_keyboard_empty(rust));
		check(cpp.Is_Buffer_Full() == (cnc_keyboard_full(rust) != 0), what,
		      cpp.Is_Buffer_Full(), cnc_keyboard_full(rust));
		check(cpp.Peek_Element() == cnc_keyboard_peek(rust), what,
		      cpp.Peek_Element(), cnc_keyboard_peek(rust));
	}

	void handler(unsigned message, unsigned wParam, long lParam)
	{
		cpp.Message_Handler(NULL, message, wParam, lParam);
		cnc_keyboard_message_handler(rust, message, wParam, lParam);
	}
};

} // namespace

int main()
{
	// The constructor: both indices meet, and the ring answers the shared
	// empty readings.
	{
		Pair p;
		check(p.cpp.Is_Buffer_Empty() && cnc_keyboard_empty(p.rust),
		      "a fresh ring is empty");
		check(!p.cpp.Is_Buffer_Full() && !cnc_keyboard_full(p.rust),
		      "a fresh ring is not full");
		check(p.cpp.Peek_Element() == 0 && cnc_keyboard_peek(p.rust) == 0,
		      "an empty peek is 0");
		check(p.cpp.Fetch_Element() == 0 && cnc_keyboard_fetch(p.rust) == 0,
		      "an empty fetch is 0");
	}

	// The ring: FIFO, the wrap, and the same answers on both sides.
	{
		Pair p;
		for (int i = 0; i < 300; i++)
			p.put((unsigned short)(0x100 + i));
		check(p.cpp.Is_Buffer_Full() && cnc_keyboard_full(p.rust),
		      "255 codes fill the ring");
		for (int i = 0; i < 255; i++) {
			unsigned short a = p.cpp.Fetch_Element();
			unsigned short b = cnc_keyboard_fetch(p.rust);
			check(a == b, "fetch agrees", a, b);
			check(a == (unsigned short)(0x100 + i), "FIFO order", a,
			      (unsigned short)(0x100 + i));
		}
		check(p.cpp.Is_Buffer_Empty() && cnc_keyboard_empty(p.rust),
		      "the ring empties");
	}

	// `Clear` (`KEYBOARD.CPP:375-378`): empties the ring and leaves the
	// message queue alone. `KEY.CPP`'s twin pumps twice; the counter would
	// move if this translation carried that body.
	{
		Pair p;
		for (int i = 0; i < 40; i++)
			p.put((unsigned short)i);
		script::reset();
		script::queue(1);
		unsigned long before = script::Play();
		p.cpp.Clear();
		cnc_keyboard_clear(p.rust);
		check(script::Play() == before, "Clear does not pump",
		      (long)(script::Play() - before), 0);
		check(p.cpp.Head == p.cpp.Tail, "the shipped indices meet", p.cpp.Head,
		      p.cpp.Tail);
		p.compare_ring("after Clear");
		check(p.cpp.Is_Buffer_Empty() && cnc_keyboard_empty(p.rust),
		      "Clear emptied the ring");
	}

	// `Message_Handler` key messages (`KEYBOARD.CPP:382-397`).
	{
		const unsigned messages[] = {WM_SYSKEYDOWN, WM_KEYDOWN, WM_SYSKEYUP,
		                             WM_KEYUP};
		for (unsigned i = 0; i < sizeof messages / sizeof messages[0]; i++) {
			for (int shift = 0; shift < 2; shift++) {
				Pair p;
				script::reset();
				if (shift)
					script::key_state(VK_SHIFT, (short)0x8000);
				p.handler(messages[i], 'A', 0);
				std::vector<unsigned short> a = p.drain_cpp();
				std::vector<unsigned short> b = p.drain_rust();
				check(a == b, "a key message agrees");
				if (!a.empty() && !b.empty())
					check(a[0] == b[0], "the queued key code", a[0], b[0]);
			}
		}
	}

	// Every mouse message (`KEYBOARD.CPP:399-465`): the button, then the two
	// coordinate words; a double click queues the pair twice.
	{
		const unsigned messages[] = {
			WM_LBUTTONDOWN, WM_LBUTTONUP, WM_LBUTTONDBLCLK,
			WM_RBUTTONDOWN, WM_RBUTTONUP, WM_RBUTTONDBLCLK,
			WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MBUTTONDBLCLK,
		};
		const long l_param = ((long)0x0012 << 16) | 0x0034;
		for (unsigned i = 0; i < sizeof messages / sizeof messages[0]; i++) {
			Pair p;
			script::reset();
			script::key_state(VK_SHIFT, (short)0x8000);
			script::key_state(VK_CONTROL, (short)0x8000);
			script::key_state(VK_MENU, (short)0x8000);
			p.handler(messages[i], 0, l_param);
			std::vector<unsigned short> a = p.drain_cpp();
			std::vector<unsigned short> b = p.drain_rust();
			check(a == b, "a mouse message agrees");
			check(a.size() == b.size(), "the same code count",
			      (long)a.size(), (long)b.size());
			for (size_t k = 0; k < a.size() && k < b.size(); k++)
				check(a[k] == b[k], "the queued mouse code", a[k], b[k]);
		}
	}

	// An unrecognised message queues nothing.
	{
		Pair p;
		script::reset();
		p.handler(0xFFFF, 0x41, 0x1234);
		p.compare_ring("an unknown message");
		check(p.cpp.Is_Buffer_Empty() && cnc_keyboard_empty(p.rust),
		      "nothing was queued");
	}

	// `Put_Key_Message`'s modifier bits, shared with the twin.
	{
		const short states[][3] = {
			{0, 0, 0},
			{(short)0x8000, 0, 0},
			{0, 0x0008, 0},
			{0, 0, 0x0008},
			{(short)0x8000, (short)0x8000, (short)0x8000},
		};
		for (unsigned s = 0; s < sizeof states / sizeof states[0]; s++) {
			Pair p;
			script::reset();
			script::key_state(VK_SHIFT, states[s][0]);
			script::key_state(VK_CAPITAL, states[s][1]);
			script::key_state(VK_NUMLOCK, states[s][2]);
			script::key_state(VK_CONTROL, states[s][1]);
			script::key_state(VK_MENU, states[s][2]);
			bool a = p.cpp.Put_Key_Message('A', false);
			bool b = cnc_keyboard_put_key_message(p.rust, 'A', 0) != 0;
			check(a == b, "Put_Key_Message agrees", a, b);
			check(p.cpp.Peek_Element() == cnc_keyboard_peek(p.rust),
			      "the modifier bits agree", p.cpp.Peek_Element(),
			      cnc_keyboard_peek(p.rust));
		}
	}

	// `To_ASCII` and `Down`, the shared bodies, on the same script.
	{
		Pair p;
		script::reset();
		script::ascii(1, 'a');
		check(p.cpp.To_ASCII('A' | WWKEY_SHIFT_BIT) ==
		          cnc_keyboard_to_ascii(p.rust, 'A' | WWKEY_SHIFT_BIT),
		      "To_ASCII agrees");
		script::async_key(0x20, -1);
		check(p.cpp.Down(0x20) == (cnc_keyboard_down(p.rust, 0x20) != 0),
		      "Down agrees");
	}

	if (failures == 0)
		std::printf("all ok: %d checks, 0 failures\n", checks);
	else
		std::printf("%d of %d checks FAILED\n", failures, checks);
	return failures == 0 ? 0 : 1;
}
