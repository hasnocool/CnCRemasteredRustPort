// Differential test: `DoorClass` from TIBERIANDAWN/DOOR.CPP vs the cpp2rust translation.
//
// This is the Tiberian Dawn twin, and its stage clock is **not** Red Alert's:
//
//   * TD's `STAGE.H` carries `unsigned short Stage`, `unsigned char StageTimer`
//     and `unsigned char Rate`, and `Graphic_Logic()` decrements `StageTimer`
//     once per frame. Red Alert's stage drives a
//     `CDTimerClass<FrameTimerClass>` whose clock is the game-wide `Frame`.
//     The translation is checked against the byte clock, not the frame timer.
//   * `FTIMER.H`'s dependent-base defect -- Red Alert's 16 qualification sites
//     and its 19-to-0 repair -- has no site in the 88-line TD copy. Measured:
//     0 compile errors before and after, 0 sites in range.
//
// What this harness sweeps, and where the interesting behaviour is:
//
//   * **The animation frame is not the stage.** Opening, `Door_Stage()` is the
//     stage count; closing it is `Stages - 1 - stage`, so the same stages run
//     backwards.
//   * **The last frame is where a door stops.** `AI()` calls `Set_Rate(0)` when
//     the stage reaches `Stages` -- which is `stages - 1`, one fewer than the
//     caller asked for. So a door asked for 5 stages shows only 4 frames.
//   * **A door asked for one stage lands open immediately and shows frame -1.**
//     `Stages` is 0, `AI()`'s `0 >= 0` fires on the first rate-1 frame, and
//     `Door_Stage()` for `IS_OPEN` is `Stages - 1` = -1.
//   * **`Close_Door()` re-arms the byte countdown**, because `Set_Rate` assigns
//     `Rate` and `StageTimer` together; at rate 2 and 3 the descent's first
//     frame does not advance the stage.
//   * **The widths are shipped constants.** `Stage` is `unsigned short`
//     (wraps at 65535) and `StageTimer`/`Rate`/`Stages` are `unsigned char`, so
//     `Open_Door(256, 5)` never advances and `Open_Door(1, 258)` stores
//     `Stages == 1`. Both are compared on both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <new>

#define private public
#include "door.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_door_td_make_door(void);
void cnc_door_td_free_door(void *d);
int cnc_door_td_stage(const void *d);
int cnc_door_td_stage_timer(const void *d);
int cnc_door_td_rate(const void *d);
int cnc_door_td_stages(const void *d);
int cnc_door_td_door_stage(const void *d);
int cnc_door_td_is_opening(void *d);
int cnc_door_td_is_closing(void *d);
int cnc_door_td_is_open(void *d);
int cnc_door_td_is_closed(void *d);
void cnc_door_td_ai(void *d);
int cnc_door_td_time_to_redraw(void *d);
void cnc_door_td_clear_redraw_flag(void *d);
int cnc_door_td_open_door(void *d, int rate, int stages);
int cnc_door_td_close_door(void *d, int rate, int stages);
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
	long stages;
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
	s.stages = (long)d.Stages;
	s.is_opening = d.Is_Door_Opening() ? 1 : 0;
	s.is_closing = d.Is_Door_Closing() ? 1 : 0;
	s.is_open = d.Is_Door_Open() ? 1 : 0;
	s.is_closed = d.Is_Door_Closed() ? 1 : 0;
	s.redraw = d.Time_To_Redraw() ? 1 : 0;
	return s;
}

Snapshot rust_side(void *d) {
	cnc_door_td_ai(d);
	Snapshot s;
	s.frame = cnc_door_td_door_stage(d);
	s.stage = cnc_door_td_stage(d);
	s.rate = cnc_door_td_rate(d);
	s.stages = cnc_door_td_stages(d);
	s.is_opening = cnc_door_td_is_opening(d);
	s.is_closing = cnc_door_td_is_closing(d);
	s.is_open = cnc_door_td_is_open(d);
	s.is_closed = cnc_door_td_is_closed(d);
	s.redraw = cnc_door_td_time_to_redraw(d);
	return s;
}

/// Compare every recorded value, one monotonic case index per check.
void compare(Snapshot const &c, Snapshot const &r, char const *what, int &index) {
	check_eq(c.frame, r.frame, what, index++);
	check_eq(c.stage, r.stage, what, index++);
	check_eq(c.rate, r.rate, what, index++);
	check_eq(c.stages, r.stages, what, index++);
	check_eq(c.is_opening, r.is_opening, what, index++);
	check_eq(c.is_closing, r.is_closing, what, index++);
	check_eq(c.is_open, r.is_open, what, index++);
	check_eq(c.is_closed, r.is_closed, what, index++);
	check_eq(c.redraw, r.redraw, what, index++);
}

} // namespace

int main() {
	int index = 0;
	void *buf = std::malloc(sizeof(DoorClass));

	std::printf("==> the four states, and a new door\n");
	{
		new (buf) DoorClass();
		DoorClass &c = *reinterpret_cast<DoorClass *>(buf);
		void *r = cnc_door_td_make_door();
		check_eq((long)c.State, 0, "IS_CLOSED is 0", index++);
		check_eq((long)c.Stages, 0, "and a new door has no stages", index++);
		check_eq((long)c.Door_Stage(), 0, "and shows frame zero", index++);
		check_eq((long)c.Is_Door_Closed(), (long)cnc_door_td_is_closed(r),
		         "a new door is closed", index++);
		check_eq((long)c.Is_Door_Open(), (long)cnc_door_td_is_open(r),
		         "and not open", index++);
		check_eq((long)c.Is_Door_Opening(), (long)cnc_door_td_is_opening(r),
		         "and not opening", index++);
		check_eq((long)c.Is_Door_Closing(), (long)cnc_door_td_is_closing(r),
		         "and not closing", index++);
		check_eq((long)c.Time_To_Redraw(), (long)cnc_door_td_time_to_redraw(r),
		         "and not requesting a redraw", index++);
		check_eq((long)c.Control.Fetch_Stage(), cnc_door_td_stage(r),
		         "and the stage driver is at zero", index++);
		check_eq((long)c.Control.Fetch_Rate(), cnc_door_td_rate(r),
		         "and the rate is zero", index++);
		cnc_door_td_free_door(r);
	}

	std::printf("==> every rate/stage pair, opening frame by frame\n");
	{
		int mismatches = 0;
		long compared = 0;
		for (int rate = 0; rate <= 5; rate++) {
			for (int stages = 0; stages <= 8; stages++) {
				for (int open_for = 0; open_for <= 16; open_for++) {
					new (buf) DoorClass();
					DoorClass &c = *reinterpret_cast<DoorClass *>(buf);
					void *r = cnc_door_td_make_door();
					int c_ret = c.Open_Door(rate, stages);
					int r_ret = cnc_door_td_open_door(r, rate, stages);
					if (c_ret != r_ret) mismatches++;
					check_eq((long)c.Stages, cnc_door_td_stages(r),
					         "Stages after the open request", index++);
					compared++;
					for (int f = 0; f < open_for; f++) {
						compare(c_side(c), rust_side(r),
						        "opening, every frame agrees", index);
						c.Clear_Redraw_Flag();
						cnc_door_td_clear_redraw_flag(r);
					}
					cnc_door_td_free_door(r);
				}
			}
		}
		check(mismatches == 0, "the open request agreed everywhere", index++);
		check_eq(compared, 6L * 9 * 17, "and the sweep really was complete",
		         index++);
	}

	std::printf("==> then closing, from wherever the door reached\n");
	{
		int mismatches = 0;
		long compared = 0;
		for (int rate = 0; rate <= 5; rate++) {
			for (int stages = 0; stages <= 8; stages++) {
				for (int open_for = 0; open_for <= 16; open_for++) {
					new (buf) DoorClass();
					DoorClass &c = *reinterpret_cast<DoorClass *>(buf);
					void *r = cnc_door_td_make_door();
					c.Open_Door(rate, stages);
					cnc_door_td_open_door(r, rate, stages);
					for (int f = 0; f < open_for; f++) {
						c.AI();
						cnc_door_td_ai(r);
					}
					int c_ret = c.Close_Door(rate, stages);
					int r_ret = cnc_door_td_close_door(r, rate, stages);
					if (c_ret != r_ret) mismatches++;
					check_eq((long)c.Stages, cnc_door_td_stages(r),
					         "Stages after the close request", index++);
					compared++;
					for (int f = 0; f <= 16; f++) {
						compare(c_side(c), rust_side(r),
						        "closing, every frame agrees", index);
					}
					cnc_door_td_free_door(r);
				}
			}
		}
		check(mismatches == 0, "the close request agreed everywhere", index++);
		check_eq(compared, 6L * 9 * 17, "and that sweep was complete too",
		         index++);
	}

	std::printf("==> the shipped quirks, pinned on both sides\n");
	{
		// A door asked for one stage lands open immediately and shows -1.
		new (buf) DoorClass();
		DoorClass &one = *reinterpret_cast<DoorClass *>(buf);
		void *r = cnc_door_td_make_door();
		one.Open_Door(1, 1);
		cnc_door_td_open_door(r, 1, 1);
		one.AI();
		cnc_door_td_ai(r);
		check_eq((long)one.Is_Door_Open(), (long)cnc_door_td_is_open(r),
		         "one stage opens on the first frame", index++);
		check_eq((long)one.Door_Stage(), -1, "and shows frame minus one", index++);
		check_eq(cnc_door_td_door_stage(r), -1,
		         "the Rust side shows minus one too", index++);
		cnc_door_td_free_door(r);

		// Two stages: the same logic one frame later.
		new (buf) DoorClass();
		DoorClass &two = *reinterpret_cast<DoorClass *>(buf);
		r = cnc_door_td_make_door();
		two.Open_Door(1, 2);
		cnc_door_td_open_door(r, 1, 2);
		two.AI();
		cnc_door_td_ai(r);
		check_eq((long)two.Is_Door_Open(), 1, "two stages likewise", index++);
		check_eq((long)two.Door_Stage(), 0, "and show frame zero", index++);
		check_eq(cnc_door_td_is_open(r), 1, "the Rust door opens too", index++);
		check_eq(cnc_door_td_door_stage(r), 0, "on frame zero too", index++);
		cnc_door_td_free_door(r);

		// `Stages` is `stages - 1`: one fewer frame than the caller asked for.
		new (buf) DoorClass();
		DoorClass &five = *reinterpret_cast<DoorClass *>(buf);
		r = cnc_door_td_make_door();
		five.Open_Door(1, 5);
		cnc_door_td_open_door(r, 1, 5);
		check_eq((long)five.Stages, 4, "five stages give four frames", index++);
		check_eq(cnc_door_td_stages(r), 4, "and the Rust side agrees", index++);
		for (int f = 1; f <= 4; f++) {
			five.AI();
			cnc_door_td_ai(r);
		}
		check_eq((long)five.Is_Door_Open(), 1, "the fourth frame opens it", index++);
		check_eq((long)five.Door_Stage(), 3, "showing frame three", index++);
		check_eq(cnc_door_td_is_open(r), 1, "the Rust door is open", index++);
		check_eq(cnc_door_td_door_stage(r), 3, "showing frame three too", index++);
		cnc_door_td_free_door(r);

		// `Close_Door` re-arms the byte countdown: at rate 3 the stage first
		// moves on the third closing frame.
		new (buf) DoorClass();
		DoorClass &slow = *reinterpret_cast<DoorClass *>(buf);
		r = cnc_door_td_make_door();
		slow.Open_Door(3, 6);
		cnc_door_td_open_door(r, 3, 6);
		for (int f = 0; f < 15; f++) {
			slow.AI();
			cnc_door_td_ai(r);
		}
		check_eq((long)slow.Is_Door_Open(), 1, "rate 3 opens in fifteen frames",
		         index++);
		check_eq(cnc_door_td_is_open(r), 1, "Rust opens on the same frame", index++);
		slow.Close_Door(3, 6);
		cnc_door_td_close_door(r, 3, 6);
		for (int f = 1; f <= 3; f++) {
			Snapshot c = c_side(slow);
			Snapshot s = rust_side(r);
			compare(c, s, "the re-armed descent agrees", index);
			if (f == 2) {
				check_eq(c.stage, 0, "two closing frames have not advanced", index++);
				check_eq(c.frame, 4, "and the frame is still Stages - 1", index++);
			}
			if (f == 3) {
				check_eq(c.stage, 1, "the third frame advances", index++);
				check_eq(c.frame, 3, "and the frame descends", index++);
			}
		}
		cnc_door_td_free_door(r);
	}

	std::printf("==> the TD widths, where a Red Alert copy goes wrong\n");
	{
		// 256 as `unsigned char` is 0: the door is opening forever.
		new (buf) DoorClass();
		DoorClass &wide = *reinterpret_cast<DoorClass *>(buf);
		void *r = cnc_door_td_make_door();
		check_eq((long)wide.Open_Door(256, 5),
		         cnc_door_td_open_door(r, 256, 5), "the 256 open request", index++);
		check_eq((long)wide.Control.Fetch_Rate(), cnc_door_td_rate(r),
		         "256 truncates to 0", index++);
		for (int f = 0; f < 20; f++) {
			compare(c_side(wide), rust_side(r), "rate 256 never advances", index);
		}
		check_eq((long)wide.Is_Door_Opening(), 1, "and it is still opening", index++);
		cnc_door_td_free_door(r);

		// 257 truncates to 1: one stage per frame.
		new (buf) DoorClass();
		DoorClass &one = *reinterpret_cast<DoorClass *>(buf);
		r = cnc_door_td_make_door();
		one.Open_Door(257, 5);
		cnc_door_td_open_door(r, 257, 5);
		check_eq((long)one.Control.Fetch_Rate(), cnc_door_td_rate(r),
		         "257 truncates to 1", index++);
		for (int f = 0; f < 3; f++) {
			compare(c_side(one), rust_side(r), "rate 257 advances every frame",
			        index);
		}
		cnc_door_td_free_door(r);

		// `Stages = stages - 1` stores an `unsigned char`: 258 - 1 -> 1.
		new (buf) DoorClass();
		DoorClass &narrow = *reinterpret_cast<DoorClass *>(buf);
		r = cnc_door_td_make_door();
		narrow.Open_Door(1, 258);
		cnc_door_td_open_door(r, 1, 258);
		check_eq((long)narrow.Stages, 1, "258 stages store Stages 1", index++);
		check_eq(cnc_door_td_stages(r), 1, "and the Rust side agrees", index++);
		for (int f = 0; f < 3; f++) {
			compare(c_side(narrow), rust_side(r),
			        "the truncated stage count drives the same frames", index);
		}
		check_eq((long)narrow.Is_Door_Open(), 1, "the door lands open", index++);
		cnc_door_td_free_door(r);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	std::free(buf);
	return failures ? 1 : 0;
}
