// Differential test: `SuperClass` from REDALERT/SUPER.CPP vs the cpp2rust
// translation.
//
// One super weapon's charge state: a countdown timer, four flag bits, four EVA
// voices, the recharge delay, and the animation stage the sidebar last showed.
// The closure `cpp/extracted/super/superstub.h` carries is the frame clock, the
// countdown timer (shipped bodies, Win32 widths -- `Started`/`DelayTime` are
// 32-bit `unsigned long`s), `VoxType`, the `fixed` arithmetic `Anim_Stage`
// builds, `min`, and the voice sink. Both halves here run their own copy of the
// shipped unit against the same closure.
//
// What this harness sweeps and pins:
//
//   * The shipped constructor's state: absent, not ready, not one-time, the
//     stage at -1, a zero countdown, the voices stored as given.
//   * `Enable` on a fresh weapon arms the countdown from the current frame; on
//     an already-present weapon it answers false and re-arms nothing.
//   * `AI` once per frame: the animation stage is
//     `54 * fixed(remaining, recharge)` clamped to 53, so it moves on the first
//     frame and does *not* reach 54 -- a weapon looks nearly full until it is
//     full. At frame == recharge the countdown reads zero and the weapon
//     becomes ready, speaking the ready voice when `player`.
//   * `Suspend` freezes what is left (the stage stops moving) and `Resume`
//     continues it; the first `AI` after a pause reports one redraw as the
//     stale stage is cleared, and only a state that differs from the timer's
//     is changed.
//   * `Impatient_Click` speaks the "on hold" voice when paused and the
//     impatient voice when running.
//   * `Discharged` starts an ordinary weapon recharging and answers false; a
//     one-time weapon is removed and it answers true.
//   * `Forced_Charge` is a zero countdown (ready immediately), and on an absent
//     weapon it does nothing.
//   * The frame counter is 32-bit and is subtracted from `Started`, so a clock
//     near its wrap produces the same remaining ticks on both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>

#define private public
#include "super.h"
#undef private

// The stub's two definitions, shared by the C++ side of this harness.
extern int Frame;
extern int Super_Last_Speak;

// The recorder's "nothing spoken" value; `superstub.cpp` starts there and the
// Rust crate's `NO_SPEAK` is the same number.
static int const NO_SPEAK = -128;

// C ABI of the Rust translation.
extern "C" {
void *cnc_super_make(int recharge, int powered, int charging, int ready,
                     int impatient, int suspend);
void cnc_super_free(void *s);
int cnc_super_frame(void);
void cnc_super_set_frame(int f);
int cnc_super_suspend(void *s, int on);
int cnc_super_enable(void *s, int onetime, int player, int quiet);
int cnc_super_remove(void *s, int forced);
int cnc_super_recharge(void *s, int player);
int cnc_super_discharged(void *s, int player);
int cnc_super_ai(void *s, int player);
int cnc_super_anim_stage(const void *s);
void cnc_super_impatient_click(const void *s);
void cnc_super_forced_charge(void *s, int player);
int cnc_super_is_ready(const void *s);
int cnc_super_is_present(const void *s);
int cnc_super_is_one_time(const void *s);
int cnc_super_is_powered(const void *s);
int cnc_super_recharge_time(const void *s);
int cnc_super_old_stage(const void *s);
unsigned cnc_super_control_value(const void *s);
int cnc_super_control_active(const void *s);
int cnc_super_charging_voice(const void *s);
int cnc_super_ready_voice(const void *s);
int cnc_super_impatient_voice(const void *s);
int cnc_super_suspend_voice(const void *s);
int cnc_super_last_speak(void);
void cnc_super_reset_speak(void);
}

namespace {

int failures = 0;
int checks = 0;
int index = 0;

void check_eq(long c, long r, char const *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

void check_true(bool ok, char const *what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
}

/// Both halves' view of one super weapon after one operation.
struct Snapshot {
	long ready;
	long present;
	long one_time;
	long powered;
	long recharge;
	long old_stage;
	long anim;
	long control_value;
	long control_active;
	long last_speak;
	long redraw;
};

Snapshot c_snapshot(SuperClass &d, long redraw) {
	Snapshot s;
	s.ready = d.IsReady;
	s.present = d.IsPresent;
	s.one_time = d.Is_One_Time() ? 1 : 0;
	s.powered = d.IsPowered;
	s.recharge = d.RechargeTime;
	s.old_stage = d.OldStage;
	s.anim = d.Anim_Stage();
	s.control_value = (long)d.Control.Value();
	s.control_active = d.Control.Is_Active() ? 1 : 0;
	s.last_speak = Super_Last_Speak;
	s.redraw = redraw;
	return s;
}

Snapshot r_snapshot(void *d, long redraw) {
	Snapshot s;
	s.ready = cnc_super_is_ready(d);
	s.present = cnc_super_is_present(d);
	s.one_time = cnc_super_is_one_time(d);
	s.powered = cnc_super_is_powered(d);
	s.recharge = cnc_super_recharge_time(d);
	s.old_stage = cnc_super_old_stage(d);
	s.anim = cnc_super_anim_stage(d);
	s.control_value = (long)cnc_super_control_value(d);
	s.control_active = cnc_super_control_active(d);
	s.last_speak = cnc_super_last_speak();
	s.redraw = redraw;
	return s;
}

void compare_field(long c, long r, char const *where, char const *field) {
	char label[160];
	std::snprintf(label, sizeof(label), "%s [%s]", where, field);
	check_eq(c, r, label);
}

void compare(Snapshot const &c, Snapshot const &r, char const *what) {
	compare_field(c.ready, r.ready, what, "ready");
	compare_field(c.present, r.present, what, "present");
	compare_field(c.one_time, r.one_time, what, "one_time");
	compare_field(c.powered, r.powered, what, "powered");
	compare_field(c.recharge, r.recharge, what, "recharge");
	compare_field(c.old_stage, r.old_stage, what, "old_stage");
	compare_field(c.anim, r.anim, what, "anim");
	compare_field(c.control_value, r.control_value, what, "control_value");
	compare_field(c.control_active, r.control_active, what, "control_active");
	compare_field(c.last_speak, r.last_speak, what, "last_speak");
	compare_field(c.redraw, r.redraw, what, "redraw");
	index++;
}

/// Advance both frame counters to the same tick.
void set_frame(long f) {
	Frame = (int)f;
	cnc_super_set_frame((int)f);
}

/// Reset both voice recorders.
void reset_speak() {
	Super_Last_Speak = NO_SPEAK;
	cnc_super_reset_speak();
}

/// One differential super weapon: both halves, constructed identically.
struct Pair {
	SuperClass c;
	void *r;

	Pair(int recharge, bool powered, int charging, int ready, int impatient,
	     int suspend)
		: c(recharge, powered, (VoxType)charging, (VoxType)ready,
		    (VoxType)impatient, (VoxType)suspend) {
		r = cnc_super_make(recharge, powered ? 1 : 0, charging, ready,
		                   impatient, suspend);
	}
	~Pair() { cnc_super_free(r); }

	Snapshot c_after(long redraw) { return c_snapshot(c, redraw); }
	Snapshot r_after(long redraw) { return r_snapshot(r, redraw); }
	void compare_after(Snapshot const &cs, Snapshot const &rs, char const *what) {
		compare(cs, rs, what);
	}
};

/// The voices a case stores, chosen distinct so a mis-stored field shows.
struct Voices {
	int charging;
	int ready;
	int impatient;
	int suspend;
};

void sweep_case(int recharge, bool powered, Voices const &v, int frame0,
                bool onetime, bool player, bool quiet, int frames) {
	Pair p(recharge, powered, v.charging, v.ready, v.impatient, v.suspend);
	set_frame(frame0);
	reset_speak();

	// The shipped constructor's state.
	compare(p.c_after(0), p.r_after(0), "constructed");

	// `Enable` on a fresh weapon.
	long ce = p.c.Enable(onetime, player, quiet) ? 1 : 0;
	long re = cnc_super_enable(p.r, onetime ? 1 : 0, player ? 1 : 0,
	                           quiet ? 1 : 0);
	check_eq(ce, re, "enable's answer");
	index++;
	compare(p.c_after(0), p.r_after(0), "after enable");

	// A second enable is a no-op on both.
	ce = p.c.Enable(onetime, player, quiet) ? 1 : 0;
	re = cnc_super_enable(p.r, onetime ? 1 : 0, player ? 1 : 0, quiet ? 1 : 0);
	check_eq(ce, re, "a second enable answers false");
	index++;
	compare(p.c_after(0), p.r_after(0), "after a second enable");

	// Frame by frame, the shipped `AI` and the stage it reports.
	for (int t = 1; t <= frames; t++) {
		set_frame(frame0 + t);
		reset_speak();
		long cr = p.c.AI(player) ? 1 : 0;
		long rr = cnc_super_ai(p.r, player ? 1 : 0);
		check_eq(cr, rr, "AI's redraw answer");
		index++;
		compare(p.c_after(cr), p.r_after(rr), "AI frame");
	}
}

} // namespace

int main() {
	static int const CHARGING = 10;
	static int const READY = 20;
	static int const IMPATIENT = 30;
	static int const SUSPENDED = 40;
	Voices const v = {CHARGING, READY, IMPATIENT, SUSPENDED};

	std::printf("==> construction, enable, and a frame-by-frame charge\n");
	int const recharges[] = {1, 2, 3, 5, 10, 54, 100};
	for (int i = 0; i < (int)(sizeof(recharges) / sizeof(recharges[0])); i++) {
		int recharge = recharges[i];
		bool onetime = (i % 2) == 1;
		bool player = (i % 3) != 0;
		// Quiet only for a subset: it changes the recharging voice and starts
		// the timer suspended, which the AI sweep below shows.
		bool quiet = (i % 4) == 3;
		sweep_case(recharge, i % 2 == 0, v, 0, onetime, player, quiet,
		           recharge + 3);
	}

	std::printf("==> the animation stage's shipped values\n");
	{
		// Read off the shipped function: 54 * fixed(remaining, recharge)
		// rounds to the nearest whole and clamps at 53.
		Pair p(100, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		p.c.Enable(false, false, false);
		cnc_super_enable(p.r, 0, 0, 0);
		check_eq(p.c.Anim_Stage(), 0, "a weapon that just started shows stage 0");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		index++;
		set_frame(1);
		check_eq(p.c.Anim_Stage(), 1, "one frame in, stage 1");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		set_frame(50);
		check_eq(p.c.Anim_Stage(), 27, "halfway is 27 of 54");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		set_frame(99);
		check_eq(p.c.Anim_Stage(), 53, "just short of ready is clamped to 53");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		// The stage clamps at 53 even with a full timer: 54 is what a *ready*
		// weapon answers, and only `AI` makes it ready.
		set_frame(100);
		check_eq(p.c.Anim_Stage(), 53, "a full but unprocessed timer still shows 53");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		p.c.AI(false);
		cnc_super_ai(p.r, 0);
		check_eq(p.c.Anim_Stage(), 54, "a ready weapon shows 54");
		check_eq(p.c.Anim_Stage(), cnc_super_anim_stage(p.r), "stage agrees");
		check_true(p.c.Is_Ready(), "the shipped timer becomes ready at the end");
		check_eq(cnc_super_is_ready(p.r), p.c.Is_Ready() ? 1 : 0,
		         "and the translation agrees");
	}

	std::printf("==> suspend, resume, and the impatient voice\n");
	{
		Pair p(100, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		p.c.Enable(false, true, false);
		cnc_super_enable(p.r, 0, 1, 0);
		set_frame(30);
		// One frame of logic first: it records the stage, which is what makes
		// the pause below report a stale-stage redraw exactly once.
		{
			long cr = p.c.AI(false) ? 1 : 0;
			long rr = cnc_super_ai(p.r, 0);
			check_eq(cr, rr, "the charging frame's redraw answer");
			index++;
			compare(p.c_after(cr), p.r_after(rr), "after 30 frames");
		}

		// Pause: the remaining ticks freeze.
		long c_on = p.c.Suspend(true) ? 1 : 0;
		long r_on = cnc_super_suspend(p.r, 1);
		check_eq(c_on, r_on, "suspend(true) reports a change");
		index++;
		compare(p.c_after(0), p.r_after(0), "suspended");
		long frozen = (long)p.c.Control.Value();
		set_frame(80);
		check_eq(frozen, (long)p.c.Control.Value(), "a paused timer does not move");
		check_eq(frozen, (long)cnc_super_control_value(p.r),
		         "and the translation's does not either");
		index++;

		// The first `AI` after pausing clears the stale stage once.
		long cr = p.c.AI(true) ? 1 : 0;
		long rr = cnc_super_ai(p.r, 1);
		check_eq(cr, rr, "the stale stage is reported once");
		check_eq(cr, 1, "and it is reported");
		index++;
		compare(p.c_after(cr), p.r_after(rr), "after the stale-stage redraw");
		cr = p.c.AI(true) ? 1 : 0;
		rr = cnc_super_ai(p.r, 1);
		check_eq(cr, rr, "a paused weapon reports no further redraw");
		check_eq(cr, 0, "and the answer is false");
		index++;

		// Paused: the "on hold" voice.
		reset_speak();
		p.c.Impatient_Click();
		cnc_super_impatient_click(p.r);
		compare(p.c_after(0), p.r_after(0), "click while suspended");

		// Resume: the timer continues from the frame it was resumed at.
		long c_off = p.c.Suspend(false) ? 1 : 0;
		long r_off = cnc_super_suspend(p.r, 0);
		check_eq(c_off, r_off, "suspend(false) reports a change");
		check_eq(c_off, 1, "and it is a change");
		index++;
		set_frame(81);
		compare(p.c_after(0), p.r_after(0), "resumed");

		// Running: the impatient voice.
		reset_speak();
		p.c.Impatient_Click();
		cnc_super_impatient_click(p.r);
		compare(p.c_after(0), p.r_after(0), "click while charging");

		// A second suspend(true) is a no-op once paused.
		p.c.Suspend(true);
		cnc_super_suspend(p.r, 1);
		long c_again = p.c.Suspend(true) ? 1 : 0;
		long r_again = cnc_super_suspend(p.r, 1);
		check_eq(c_again, r_again, "suspend(true) twice is a no-op");
		check_eq(c_again, 0, "and answers false");
		index++;
		compare(p.c_after(0), p.r_after(0), "after the no-op suspend");
	}

	std::printf("==> discharge, removal and forced charge\n");
	{
		// An ordinary weapon, ready: discharging starts a new cycle.
		Pair p(10, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		p.c.Enable(false, false, false);
		cnc_super_enable(p.r, 0, 0, 0);
		set_frame(10);
		p.c.AI(false);
		cnc_super_ai(p.r, 0);
		check_true(p.c.Is_Ready(), "the ordinary weapon is ready");
		index++;
		reset_speak();
		long cd = p.c.Discharged(false) ? 1 : 0;
		long rd = cnc_super_discharged(p.r, 0);
		check_eq(cd, rd, "an ordinary discharge answers false");
		check_eq(cd, 0, "and false is the shipped answer");
		index++;
		compare(p.c_after(0), p.r_after(0), "ordinary discharged");
		check_true(p.c.Is_Present(), "the weapon is still present");
		check_eq(cnc_super_is_ready(p.r), 0, "and no longer ready");
		check_eq((long)p.c.Control.Value(), 10, "and recharging from full");
		check_eq((long)cnc_super_control_value(p.r), 10, "on both sides");
		index++;

		// A one-time weapon is removed instead.
		Pair q(10, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		q.c.Enable(true, false, false);
		cnc_super_enable(q.r, 1, 0, 0);
		set_frame(10);
		q.c.AI(false);
		cnc_super_ai(q.r, 0);
		long cq = q.c.Discharged(false) ? 1 : 0;
		long rq = cnc_super_discharged(q.r, 0);
		check_eq(cq, rq, "a one-time discharge answers true");
		check_eq(cq, 1, "and true is the shipped answer");
		index++;
		compare(q.c_after(0), q.r_after(0), "one-time discharged");
		check_true(!q.c.Is_Present(), "the one-time weapon is removed");
		check_eq(cnc_super_is_present(q.r), 0, "on both sides");
		index++;

		// Removal rules.
		Pair n(10, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		check_eq(n.c.Remove(false) ? 1 : 0, 0, "an absent weapon cannot be removed");
		index++;
		n.c.Enable(false, false, false);
		cnc_super_enable(n.r, 0, 0, 0);
		long cr = n.c.Remove(false) ? 1 : 0;
		long rr = cnc_super_remove(n.r, 0);
		check_eq(cr, rr, "an ordinary weapon removes");
		check_eq(cr, 1, "and reports it");
		index++;
		compare(n.c_after(0), n.r_after(0), "ordinary removed");

		Pair o(10, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		o.c.Enable(true, false, false);
		cnc_super_enable(o.r, 1, 0, 0);
		long cf = o.c.Remove(false) ? 1 : 0;
		long rf = cnc_super_remove(o.r, 0);
		check_eq(cf, rf, "a one-time weapon refuses an ordinary removal");
		check_eq(cf, 0, "and answers false");
		index++;
		compare(o.c_after(0), o.r_after(0), "one-time removal refused");
		long cforced = o.c.Remove(true) ? 1 : 0;
		long rforced = cnc_super_remove(o.r, 1);
		check_eq(cforced, rforced, "a forced removal succeeds");
		check_eq(cforced, 1, "and reports it");
		index++;
		compare(o.c_after(0), o.r_after(0), "one-time forced removal");

		// Forced charge: a zero countdown. On an absent weapon: nothing.
		Pair f(100, false, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(5);
		reset_speak();
		f.c.Forced_Charge(true);
		cnc_super_forced_charge(f.r, 1);
		check_true(!f.c.Is_Ready(), "forced charge does nothing while absent");
		check_eq(Super_Last_Speak, NO_SPEAK, "and says nothing");
		index++;
		compare(f.c_after(0), f.r_after(0), "forced charge while absent");

		f.c.Enable(false, false, false);
		cnc_super_enable(f.r, 0, 0, 0);
		set_frame(7);
		reset_speak();
		f.c.Forced_Charge(true);
		cnc_super_forced_charge(f.r, 1);
		check_true(f.c.Is_Ready(), "a present weapon is charged instantly");
		check_eq((long)f.c.Control.Value(), 0, "its countdown is zero");
		check_eq(Super_Last_Speak, READY, "and it speaks the ready voice");
		index++;
		compare(f.c_after(0), f.r_after(0), "forced charge while present");
	}

	std::printf("==> the 32-bit frame clock, near its wrap\n");
	{
		// `Frame` is the shipped Win32 `long` (32 bits) and is subtracted from
		// `Started`, so a clock near 2^32 has to wrap the same way on both
		// sides. -10 is 0xFFFFFFF6 as the timer sees it.
		Pair p(3, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(-10);
		reset_speak();
		p.c.Enable(false, true, false);
		cnc_super_enable(p.r, 0, 1, 0);
		compare(p.c_after(0), p.r_after(0), "armed near the wrap");
		for (int t = 1; t <= 5; t++) {
			set_frame(-10 + t);
			reset_speak();
			long cr = p.c.AI(true) ? 1 : 0;
			long rr = cnc_super_ai(p.r, 1);
			check_eq(cr, rr, "AI near the wrap");
			index++;
			compare(p.c_after(cr), p.r_after(rr), "wrapped frame");
		}
		check_true(p.c.Is_Ready(), "the wrapped countdown still expires");
		index++;
	}

	std::printf("==> direct recharge and the no-init constructor\n");
	{
		Pair p(20, true, CHARGING, READY, IMPATIENT, SUSPENDED);
		set_frame(0);
		reset_speak();
		long cr = p.c.Recharge(true) ? 1 : 0;
		long rr = cnc_super_recharge(p.r, 1);
		check_eq(cr, rr, "recharge on an absent weapon answers false");
		check_eq(cr, 0, "and false is the shipped answer");
		index++;
		p.c.Enable(false, false, false);
		cnc_super_enable(p.r, 0, 0, 0);
		set_frame(5);
		reset_speak();
		cr = p.c.Recharge(true) ? 1 : 0;
		rr = cnc_super_recharge(p.r, 1);
		check_eq(cr, rr, "recharge on a present weapon answers true");
		check_eq(cr, 1, "and true is the shipped answer");
		check_eq((long)p.c.Control.Value(), 20, "the countdown is the delay");
		index++;
		compare(p.c_after(0), p.r_after(0), "direct recharge");

		// The header's `SuperClass(void)` is a no-initialisation constructor:
		// the shipped source leaves every field but the timer indeterminate, so
		// there is nothing to compare here. The crate's `Super::no_init()` is
		// the stub's deterministic spelling of it, tested in `tests/parity.rs`.
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
