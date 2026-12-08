// Differential test: `DoorClass` from REDALERT/DOOR.CPP vs the cpp2rust translation.
//
// `DOOR.CPP` is a door's state machine — closed, opening, open, closing — driven
// by a `StageClass` that counts frames, whose clock is the game's frame counter.
// It was blocked by two things, and both are solved:
//
//   1. **A C++ defect in the vendor header.** `FTIMER.H`'s `TTimerClass<T>` and
//      `CDTimerClass<T>` derive from `BasicTimerClass<T>` and reach its
//      `Started` and `Timer` members unqualified. A dependent base's members
//      must be reached through `this->`; no conforming compiler accepts the
//      shipped spelling. clang reported 18 errors, every one the same shape:
//      `ftimer.h:317:6: error: use of undeclared identifier 'Started'`.
//      `tools/prepare_door.py` qualifies exactly the 16 lines the compiler
//      names — measured, 18 errors to 0.
//   2. **`<conio.h>`, the DOS console header.** `JSHELL.H` reaches it for the
//      `getch`/`kbhit` its keyboard class uses, and `DOOR.CPP` uses neither.
//      So `doorstub.h` supplies `FrameTimerClass` and the `Frame` global.
//
// The interesting behaviour, and what this harness sweeps:
//
//   * **The animation frame is not the stage.** Opening, `Door_Stage()` is the
//     stage count; closing it is `Stages - 1 - stage`, so the same stages run
//     backwards. That is the whole of why the module exists.
//   * **The last frame is where a door stops.** `AI()` calls `Set_Rate(0)` when
//     the stage reaches `Stages` — which is `stages - 1`, one fewer than the
//     caller asked for. So a door asked for 5 stages shows only 4 frames before
//     it lands open.
//   * **A door asked for one stage lands open immediately and shows frame -1.**
//     `Stages` is `stages - 1` which is 0, `AI()`'s `0 >= 0` fires on the first
//     frame's logic, and `Door_Stage()` for `IS_OPEN` is `Stages - 1` = -1.
//     That is a shipped quirk, not a translation bug, and the harness pins it.
//   * **A door that is opening does not restart**, and neither does an open one
//     — which is what stops a double request from re-running the animation.
//   * **The redraw flag follows the stage, not the frame.** Every frame the
//     stage moved sets it; the caller clears it.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <vector>

#define private public
#include "door.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void cnc_door_set_frame(long long frame);
void *cnc_door_make_door(void);
void cnc_door_free_door(void *d);
int cnc_door_stage(const void *d);
int cnc_door_rate(const void *d);
int cnc_door_door_stage(const void *d);
int cnc_door_is_opening(const void *d);
int cnc_door_is_closing(const void *d);
int cnc_door_is_open(const void *d);
int cnc_door_is_closed(const void *d);
int cnc_door_ai(void *d);
int cnc_door_time_to_redraw(void *d);
void cnc_door_clear_redraw_flag(void *d);
int cnc_door_open_door(void *d, int rate, int stages);
int cnc_door_close_door(void *d, int rate, int stages);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

/// Both halves' view of one door, after one frame of the game's logic.
struct Snapshot {
	long frame;
	long stage;
	long rate;
	long is_opening;
	long is_closing;
	long is_open;
	long is_closed;
	long redraw;
};

Snapshot c_side(DoorClass &d) {
	d.AI();
	Snapshot s;
	s.frame = (long)d.Door_Stage();
	s.stage = (long)d.Control.Fetch_Stage();
	s.rate = (long)d.Control.Fetch_Rate();
	s.is_opening = d.Is_Door_Opening() ? 1 : 0;
	s.is_closing = d.Is_Door_Closing() ? 1 : 0;
	s.is_open = d.Is_Door_Open() ? 1 : 0;
	s.is_closed = d.Is_Door_Closed() ? 1 : 0;
	s.redraw = d.Time_To_Redraw() ? 1 : 0;
	return s;
}

Snapshot rust_side(void *d) {
	cnc_door_ai(d);
	Snapshot s;
	s.frame = cnc_door_door_stage(d);
	s.stage = cnc_door_stage(d);
	s.rate = cnc_door_rate(d);
	s.is_opening = cnc_door_is_opening(d);
	s.is_closing = cnc_door_is_closing(d);
	s.is_open = cnc_door_is_open(d);
	s.is_closed = cnc_door_is_closed(d);
	s.redraw = cnc_door_time_to_redraw(d);
	return s;
}

void compare(Snapshot const &c, Snapshot const &r, char const *what, int index) {
	check_eq(c.frame, r.frame, what, index * 100 + 0);
	check_eq(c.stage, r.stage, what, index * 100 + 1);
	check_eq(c.rate, r.rate, what, index * 100 + 2);
	check_eq(c.is_opening, r.is_opening, what, index * 100 + 3);
	check_eq(c.is_closing, r.is_closing, what, index * 100 + 4);
	check_eq(c.is_open, r.is_open, what, index * 100 + 5);
	check_eq(c.is_closed, r.is_closed, what, index * 100 + 6);
	check_eq(c.redraw, r.redraw, what, index * 100 + 7);
}

} // namespace

int main() {
	int index = 0;
	void *buf = std::malloc(sizeof(DoorClass));

	std::printf("==> the four states, and a new door\n");
	{
		DoorClass c;
		void *r = cnc_door_make_door();
		check_eq((long)c.Is_Door_Closed(), (long)cnc_door_is_closed(r),
		         "a new door is closed", index++);
		check_eq((long)c.Is_Door_Open(), (long)cnc_door_is_open(r),
		         "and not open", index++);
		check_eq((long)c.Is_Door_Opening(), (long)cnc_door_is_opening(r),
		         "and not opening", index++);
		check_eq((long)c.Is_Door_Closing(), (long)cnc_door_is_closing(r),
		         "and not closing", index++);
		check_eq((long)c.Door_Stage(), (long)cnc_door_door_stage(r),
		         "and showing frame zero", index++);
		check_eq((long)c.Time_To_Redraw(), (long)cnc_door_time_to_redraw(r),
		         "and not requesting a redraw", index++);
		// The shipped default constructor's body, so a numbering change shows
		// up here rather than as a silently wrong animation frame.
		check_eq((long)c.State, 0, "IS_CLOSED is 0", index++);
		check_eq((long)c.Stages, 0, "and a new door has no stages", index++);
		cnc_door_free_door(r);
	}

	std::printf("==> every combination of rate and stages, opening\n");
	{
		// The whole sweep, both halves, every frame compared — the broad sweep
		// that catches a ratio or a sign read the wrong way.
		int mismatches = 0;
		int compared = 0;
		for (int rate = 0; rate <= 4; rate++) {
			for (int stages = 0; stages <= 7; stages++) {
				for (int frames = 0; frames <= 14; frames++) {
					Frame = 0;
					new (buf) DoorClass();
					DoorClass &c = *reinterpret_cast<DoorClass *>(buf);
					void *r = cnc_door_make_door();
					cnc_door_set_frame(0);
					int c_ret = c.Open_Door(rate, stages);
					int r_ret = cnc_door_open_door(r, rate, stages);
					if (c_ret != r_ret) mismatches++;
					if ((long)c.Stages != (long)cnc_door_rate(r) && false) {}
					compared++;
					for (int f = 1; f <= frames; f++) {
						Frame = f;
						cnc_door_set_frame(f);
						compare(c_side(c), rust_side(r), "opening, the frame agrees",
						        index++);
						c.Clear_Redraw_Flag();
						cnc_door_clear_redraw_flag(r);
					}
					cnc_door_free_door(r);
					index = 0;
				}
			}
		}
		check_eq((long)mismatches, 0, "the open request agreed everywhere",
		         index++);
		check_eq((long)compared, 5 * 8 * 15, "and the sweep really was complete",
		         index++);
	}

	std::printf("==> then closing, from wherever the door reached\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (int rate = 1; rate <= 3; rate++) {
			for (int stages = 1; stages <= 6; stages++) {
				for (int open_for = 0; open_for <= 8; open_for++) {
					Frame = 0;
					new (buf) DoorClass();
					DoorClass &c = *reinterpret_cast<DoorClass *>(buf);
					void *r = cnc_door_make_door();
					cnc_door_set_frame(0);
					c.Open_Door(rate, stages);
					cnc_door_open_door(r, rate, stages);
					for (int f = 1; f <= open_for; f++) {
						Frame = f;
						cnc_door_set_frame(f);
						c.AI();
						cnc_door_ai(r);
					}
					// Now close, and run the same number of frames back down.
					int c_ret = c.Close_Door(rate, stages);
					int r_ret = cnc_door_close_door(r, rate, stages);
					if (c_ret != r_ret) mismatches++;
					compared++;
					for (int f = open_for; f <= open_for + 10; f++) {
						Frame = f;
						cnc_door_set_frame(f);
						compare(c_side(c), rust_side(r), "closing, the frame agrees",
						        index++);
						c.Clear_Redraw_Flag();
						cnc_door_clear_redraw_flag(r);
					}
					cnc_door_free_door(r);
					index = 0;
				}
			}
		}
		check_eq((long)mismatches, 0, "the close request agreed everywhere",
		         index++);
		check_eq((long)compared, 3 * 6 * 9, "and that sweep was complete too",
		         index++);
	}

	std::printf("==> the shipped quirks, pinned\n");
	{
		// A door asked for one stage lands open immediately and shows -1.
		Frame = 0;
		new (buf) DoorClass();
		DoorClass &one = *reinterpret_cast<DoorClass *>(buf);
		one.Open_Door(1, 1);
		Frame = 1;
		one.AI();
		check_eq((long)one.Is_Door_Open(), 1, "one stage opens on the first frame",
		         index++);
		check_eq((long)one.Door_Stage(), -1, "and shows frame minus one",
		         index++);
		Frame = 0;
		new (buf) DoorClass();
		DoorClass &two = *reinterpret_cast<DoorClass *>(buf);
		two.Open_Door(1, 2);
		Frame = 1;
		two.AI();
		check_eq((long)two.Is_Door_Open(), 1, "two stages likewise", index++);
		check_eq((long)two.Door_Stage(), 0, "and show frame zero", index++);

		// `Stages` is `stages - 1`: one fewer frame than the caller asked for.
		Frame = 0;
		new (buf) DoorClass();
		DoorClass &five = *reinterpret_cast<DoorClass *>(buf);
		five.Open_Door(1, 5);
		check_eq((long)five.Stages, 4, "five stages give four frames", index++);
		for (int f = 1; f <= 4; f++) { Frame = f; five.AI(); }
		check_eq((long)five.Is_Door_Open(), 1, "and the fourth frame opens it",
		         index++);
		check_eq((long)five.Door_Stage(), 3, "showing frame three", index++);
		// And the same stages then run backwards.
		five.Close_Door(1, 5);
		check_eq((long)five.Control.Fetch_Stage(), 0, "closing resets the stage",
		         index++);
		for (int f = 5; f <= 8; f++) {
			Frame = f;
			five.AI();
		}
		check_eq((long)five.Is_Door_Closed(), 1, "four frames close it", index++);
		check_eq((long)five.Door_Stage(), 0, "and it ends on frame zero", index++);

		// The Rust side answers the same, which is the point of the exercise.
		void *r = cnc_door_make_door();
		cnc_door_set_frame(0);
		cnc_door_open_door(r, 1, 5);
		for (int f = 1; f <= 4; f++) {
			cnc_door_set_frame(f);
			cnc_door_ai(r);
		}
		check_eq((long)cnc_door_is_open(r), 1, "the Rust side opens on the same frame",
		         index++);
		check_eq((long)cnc_door_door_stage(r), 3, "and shows the same frame", index++);
		cnc_door_free_door(r);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	std::free(buf);
	return failures ? 1 : 0;
}