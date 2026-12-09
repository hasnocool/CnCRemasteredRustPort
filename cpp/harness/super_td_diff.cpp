// Differential test: `SuperClass` from TIBERIANDAWN/SUPER.CPP vs the cpp2rust
// translation, for the Tiberian Dawn twin.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model, and its own header includes `ftimer.h`. Measured, its live lines
// reach exactly five names besides the class itself: `VoxType`, the countdown
// timer, the `Frame` clock, `Speak`, and the two fixed-point scalers. The
// extraction's stub supplies that closure, so what is compared here is
// `SuperClass`'s own state machine against a shared closure.
//
// What this harness sweeps, and where the interesting behaviour is:
//
//   * **The two fixed-point scalers.** `Fixed_To_Cardinal` is a 32-bit multiply,
//     `+ 0x80`, a high-byte test whose answer is `0xFFFF`, then `>> 8`.
//     `Cardinal_To_Fixed` returns the cardinal unchanged when the base is zero,
//     otherwise `(cardinal << 8) / base`. Both are swept over the boundary
//     values, including a zero base and an overflowing product.
//   * **`Enable` is not idempotent.** The second call fails while the weapon is
//     present, and a quiet enable suspends an ordinary weapon but not a
//     one-time one.
//   * **`Suspend` only works while present, unready and not one-time.** The
//     suspended animation uses `SuspendTime`, while the countdown keeps running;
//     unsuspending restores the saved frames on a fresh frame base.
//   * **`AI` reports state changes, not readiness.** Expiry reports once and
//     announces to the player; a suspended weapon reports one change when
//     `OldStage` is reset to -1.
//   * **`Discharged` returns true only for the one-time weapon**, because that
//     is the only path that removes the weapon.
//   * **Every voice announcement is compared**, through a recorder on both
//     halves, so a wrong voice id or a missing/extra announcement fails.
//
// Both halves compile the same extraction. Build/run via `cpp/harness/run.sh`.
#include <cstdio>
#include <cstdint>
#include <vector>

#define private public
#include "../extracted/super_td/super.h"
#undef private

// The C++ half's fixture recorder, from `superstub.cpp`.
struct CNC_Super_Record {
	int SpeakCalls;
	int Speak[32];
};
extern "C" const CNC_Super_Record *CNC_SuperCpp_Record(void);
extern "C" void CNC_SuperCpp_Reset(void);

// C ABI of the Rust translation.
extern "C" {
void *cnc_super_td_create(int recharge, int recharge_voice, int charging_voice,
                          int impatient_voice, int suspend_voice);
void cnc_super_td_destroy(void *handle);
int cnc_super_td_is_ready(void const *handle);
int cnc_super_td_is_present(void const *handle);
int cnc_super_td_is_one_time(void const *handle);
int cnc_super_td_one_time_flag(void const *handle);
int cnc_super_td_recharge_time(void const *handle);
int cnc_super_td_is_suspended(void const *handle);
int cnc_super_td_control_time(void const *handle);
int cnc_super_td_old_stage(void const *handle);
int cnc_super_td_anim_stage(void const *handle);
int cnc_super_td_suspend(void *handle, int on);
int cnc_super_td_enable(void *handle, int onetime, int player, int quiet);
int cnc_super_td_remove(void *handle, int forced);
int cnc_super_td_discharged(void *handle, int player);
int cnc_super_td_ai(void *handle, int player);
void cnc_super_td_impatient_click(void const *handle);
void cnc_super_td_forced_charge(void *handle, int player);
unsigned int cnc_super_td_fixed_to_cardinal(unsigned int base,
                                            unsigned int fixed);
unsigned int cnc_super_td_cardinal_to_fixed(unsigned int base,
                                            unsigned int cardinal);
void cnc_super_td_set_frame(int value);
void cnc_super_td_reset(void);
const CNC_Super_Record *cnc_super_td_record(void);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

/// Both halves' view of a weapon after an operation. Structurally identical:
/// the same eight reads plus the voice recorder.
struct State {
	int present;
	int one_time;
	int ready;
	int suspended;
	int recharge_time;
	int control_time;
	int old_stage;
	int anim_stage;
	int speak_calls;
	int speak[32];
};

State c_side(SuperClass &s) {
	State st;
	st.present = s.IsPresent != 0;
	st.one_time = s.IsOneTime != 0;
	st.ready = s.IsReady != 0;
	st.suspended = s.IsSuspended != 0;
	st.recharge_time = s.Get_Recharge_Time();
	st.control_time = (int)s.Control.Time();
	st.old_stage = s.OldStage;
	st.anim_stage = s.Anim_Stage();
	CNC_Super_Record const *r = CNC_SuperCpp_Record();
	st.speak_calls = r->SpeakCalls;
	for (int i = 0; i < 32; i++) st.speak[i] = r->Speak[i];
	return st;
}

State rust_side(void *s) {
	State st;
	st.present = cnc_super_td_is_present(s) != 0;
	st.one_time = cnc_super_td_one_time_flag(s) != 0;
	st.ready = cnc_super_td_is_ready(s) != 0;
	st.suspended = cnc_super_td_is_suspended(s) != 0;
	st.recharge_time = cnc_super_td_recharge_time(s);
	st.control_time = cnc_super_td_control_time(s);
	st.old_stage = cnc_super_td_old_stage(s);
	st.anim_stage = cnc_super_td_anim_stage(s);
	CNC_Super_Record const *r = cnc_super_td_record();
	st.speak_calls = r->SpeakCalls;
	for (int i = 0; i < 32; i++) st.speak[i] = r->Speak[i];
	return st;
}

/// Every recorded value, checked on both sides.
void check_state(State c, State r, char const *what, int &index) {
	check_eq(c.present, r.present, what, index++);
	check_eq(c.one_time, r.one_time, what, index++);
	check_eq(c.ready, r.ready, what, index++);
	check_eq(c.suspended, r.suspended, what, index++);
	check_eq(c.recharge_time, r.recharge_time, what, index++);
	check_eq(c.control_time, r.control_time, what, index++);
	check_eq(c.old_stage, r.old_stage, what, index++);
	check_eq(c.anim_stage, r.anim_stage, what, index++);
	check_eq(c.speak_calls, r.speak_calls, what, index++);
	int n = c.speak_calls < r.speak_calls ? c.speak_calls : r.speak_calls;
	if (n > 32) n = 32;
	for (int i = 0; i < n; i++) {
		check_eq(c.speak[i], r.speak[i], what, index++);
	}
}

/// The C++ recorder must hold exactly `expected`, and Rust must already agree
/// (`check_state` covers that).
void check_speaks(State c, std::vector<int> const &expected, char const *what,
                  int &index) {
	check_eq((long)c.speak_calls, (long)expected.size(), what, index++);
	for (size_t i = 0; i < expected.size() && (int)i < c.speak_calls; i++) {
		check_eq((long)c.speak[i], (long)expected[i], what, index++);
	}
}

/// One weapon's two halves and the frame clock.
struct Pair {
	SuperClass c;
	void *r;

	Pair(int recharge, int recharge_voice, int charging_voice,
	     int impatient_voice, int suspend_voice)
		: c(recharge, (VoxType)recharge_voice, (VoxType)charging_voice,
		    (VoxType)impatient_voice, (VoxType)suspend_voice)
	{
		r = cnc_super_td_create(recharge, recharge_voice, charging_voice,
		                        impatient_voice, suspend_voice);
	}
	~Pair() { cnc_super_td_destroy(r); }

	State state(int &index, char const *what) {
		State cs = c_side(c);
		State rs = rust_side(r);
		check_state(cs, rs, what, index);
		return cs;
	}
};

void set_frame(int both) {
	Frame = both;
	cnc_super_td_set_frame(both);
}

int c_fixed(unsigned base, unsigned fixed) {
	return (int)Fixed_To_Cardinal(base, fixed);
}

int c_cardinal(unsigned base, unsigned cardinal) {
	return (int)Cardinal_To_Fixed(base, cardinal);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the two shipped fixed-point scalers\n");
	{
		unsigned const bases[] = {0, 1, 7, 100, 102, 255, 256, 1023};
		unsigned const values[] = {0, 1, 25, 63, 64, 99, 100, 128, 129,
		                           255, 256, 257, 0x0FFFFFF, 0x0FFFFFFF};
		for (unsigned base : bases) {
			for (unsigned value : values) {
				check_eq(c_fixed(base, value),
				         (long)cnc_super_td_fixed_to_cardinal(base, value),
				         "Fixed_To_Cardinal agrees", index++);
				// The shipped helper answers in `eax`; compare the 32-bit
				// pattern, not a sign-extended `int`.
				check_eq((long)(uint32_t)c_cardinal(base, value),
				         (long)cnc_super_td_cardinal_to_fixed(base, value),
				         "Cardinal_To_Fixed agrees", index++);
			}
		}
		// The shipped answers, spot-checked.
		check_eq(c_fixed(102, 64), 26, "102 * 64 rounds to 26", index++);
		check_eq(c_fixed(102, 128), 51, "102 * 128 rounds to 51", index++);
		check_eq(c_fixed(102, 256), 102, "a full scale is 102", index++);
		check_eq(c_fixed(0x0FFFFFFF, 0xFF), 0xFFFF,
		         "the high-byte test answers 0xFFFF", index++);
		check_eq(c_cardinal(0, 25), 25, "a zero base passes the cardinal through",
		         index++);
		check_eq(c_cardinal(100, 25), 64, "25 of 100 is 64 of 256", index++);
		check_eq(c_cardinal(100, 99), 253, "99 of 100 truncates to 253", index++);
	}

	std::printf("==> a new weapon is absent\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_ION_CHARGING, VOX_ION_READY, VOX_NOT_READY,
		       VOX_SUSPENDED);
		State st = p.state(index, "the new weapon agrees");
		check_eq(st.present, 0, "not present", index++);
		check_eq(st.one_time, 0, "not one-time", index++);
		check_eq(st.ready, 0, "not ready", index++);
		check_eq(st.suspended, 0, "not suspended", index++);
		check_eq(st.recharge_time, 100, "the recharge delay was stored", index++);
		check_eq(st.control_time, 0, "the countdown starts at zero", index++);
		check_eq(st.old_stage, -1, "the constructor's -1 sentinel", index++);
		check_eq(st.anim_stage, 0, "an absent weapon has no animation", index++);
		check_eq(st.speak_calls, 0, "and says nothing", index++);
	}

	std::printf("==> enable starts the charge, and is not idempotent\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		check_eq(p.c.Enable(false, false, false),
		         cnc_super_td_enable(p.r, 0, 0, 0),
		         "the first Enable agrees", index++);
		State st = p.state(index, "after the first Enable");
		check_eq(st.present, 1, "present", index++);
		check_eq(st.control_time, 100, "the countdown is the recharge time",
		         index++);
		check_eq(st.anim_stage, 0, "no frames have passed", index++);
		check_eq(p.c.Enable(false, false, false),
		         cnc_super_td_enable(p.r, 0, 0, 0),
		         "the second Enable agrees", index++);
		st = p.state(index, "after the second Enable");
		check_eq(st.present, 1, "still present", index++);
		check_eq(st.control_time, 100, "and untouched", index++);

		set_frame(25);
		st = p.state(index, "frame 25");
		check_eq(st.control_time, 75, "75 frames left", index++);
		check_eq(st.anim_stage, 26, "25 of 100 charged is stage 26", index++);
		set_frame(50);
		st = p.state(index, "frame 50");
		check_eq(st.anim_stage, 51, "50 of 100 charged is stage 51", index++);
		set_frame(99);
		st = p.state(index, "frame 99");
		check_eq(st.anim_stage, 101, "one frame short is stage 101", index++);
		check_eq(st.ready, 0, "and still not ready", index++);
	}

	std::printf("==> AI reports stage changes, then expiry\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_ION_READY, VOX_ION_CHARGING, VOX_NOT_READY,
		       VOX_SUSPENDED);
		p.c.Enable(false, true, false);
		cnc_super_td_enable(p.r, 0, 1, 0);
		State st = p.state(index, "the charging announcement");
		check_speaks(st, {VOX_ION_CHARGING}, "the player hears the charge voice",
		             index);

		set_frame(20);
		check_eq(p.c.AI(true), cnc_super_td_ai(p.r, 1),
		         "the first stage change agrees", index++);
		st = p.state(index, "after the first AI");
		check_eq(st.old_stage, 20, "the stage was recorded", index++);
		check_eq(p.c.AI(true), cnc_super_td_ai(p.r, 1),
		         "the repeat AI agrees", index++);
		st = p.state(index, "after the repeat AI");
		check_eq(st.old_stage, 20, "and did not move", index++);

		set_frame(25);
		check_eq(p.c.AI(true), cnc_super_td_ai(p.r, 1),
		         "the 26 stage change agrees", index++);
		st = p.state(index, "after the 26 AI");
		check_eq(st.old_stage, 26, "stage 26 was recorded", index++);

		set_frame(100);
		check_eq(p.c.AI(true), cnc_super_td_ai(p.r, 1),
		         "the expiry agrees", index++);
		st = p.state(index, "after the expiry");
		check_eq(st.ready, 1, "ready", index++);
		check_eq(st.control_time, 0, "the countdown is spent", index++);
		check_eq(st.anim_stage, 102, "and the animation is full", index++);
		check_eq(st.old_stage, 26, "expiry does not move the stage", index++);
		check_speaks(st, {VOX_ION_CHARGING, VOX_ION_READY},
		             "the player hears the ready voice", index);
		check_eq(p.c.AI(true), cnc_super_td_ai(p.r, 1),
		         "a ready weapon's AI agrees", index++);
	}

	std::printf("==> suspend only works while present, unready and not one-time\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		p.c.Enable(false, false, false);
		cnc_super_td_enable(p.r, 0, 0, 0);
		set_frame(20);
		check_eq(p.c.Suspend(true), cnc_super_td_suspend(p.r, 1),
		         "the first Suspend agrees", index++);
		State st = p.state(index, "after Suspend(true)");
		check_eq(st.suspended, 1, "suspended", index++);
		check_eq(st.anim_stage, 20, "80 left suspends the display at stage 20",
		         index++);
		check_eq(p.c.Suspend(true), cnc_super_td_suspend(p.r, 1),
		         "the repeat Suspend agrees", index++);
		st = p.state(index, "after the repeat Suspend");
		check_eq(st.suspended, 1, "already suspended", index++);

		set_frame(70);
		st = p.state(index, "frame 70 while suspended");
		check_eq(st.control_time, 30, "the countdown kept running", index++);
		check_eq(st.anim_stage, 20, "but the display did not", index++);
		check_eq(p.c.Suspend(false), cnc_super_td_suspend(p.r, 0),
		         "the unsuspend agrees", index++);
		st = p.state(index, "after unsuspend");
		check_eq(st.suspended, 0, "not suspended", index++);
		check_eq(st.control_time, 80, "the saved frames were restored", index++);

		set_frame(100);
		st = p.state(index, "frame 100 after unsuspend");
		check_eq(st.control_time, 50, "50 frames left", index++);
		check_eq(st.anim_stage, 51, "stage 51", index++);
		set_frame(150);
		check_eq(p.c.AI(false), cnc_super_td_ai(p.r, 0),
		         "the restored expiry agrees", index++);
		st = p.state(index, "after the restored expiry");
		check_eq(st.ready, 1, "ready", index++);
		check_eq(p.c.Suspend(true), cnc_super_td_suspend(p.r, 1),
		         "a ready weapon's Suspend agrees", index++);
		st = p.state(index, "a ready weapon cannot suspend");
		check_eq(st.suspended, 0, "still unsuspended", index++);
	}

	std::printf("==> a quiet enable suspends only an ordinary weapon\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_ION_READY, VOX_ION_CHARGING, VOX_NOT_READY,
		       VOX_SUSPENDED);
		check_eq(p.c.Enable(false, true, true),
		         cnc_super_td_enable(p.r, 0, 1, 1),
		         "the quiet Enable agrees", index++);
		State st = p.state(index, "after the quiet Enable");
		check_eq(st.suspended, 1, "an ordinary weapon starts suspended",
		         index++);
		check_eq(st.speak_calls, 0, "and quiet suppresses the voice", index++);

		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair one(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		check_eq(one.c.Enable(true, false, true),
		         cnc_super_td_enable(one.r, 1, 0, 1),
		         "the one-time quiet Enable agrees", index++);
		st = one.state(index, "after the one-time quiet Enable");
		check_eq(st.suspended, 0, "a one-time weapon refuses suspension",
		         index++);
	}

	std::printf("==> remove refuses a one-time weapon unless forced\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		check_eq(p.c.Remove(false), cnc_super_td_remove(p.r, 0),
		         "an absent weapon's Remove agrees", index++);
		State st = p.state(index, "absent Remove");
		check_eq(st.present, 0, "still absent", index++);

		p.c.Enable(false, false, false);
		cnc_super_td_enable(p.r, 0, 0, 0);
		check_eq(p.c.Remove(false), cnc_super_td_remove(p.r, 0),
		         "the ordinary Remove agrees", index++);
		st = p.state(index, "after the ordinary Remove");
		check_eq(st.present, 0, "present cleared", index++);
		check_eq(st.ready, 0, "ready cleared", index++);
		check_eq(p.c.Remove(false), cnc_super_td_remove(p.r, 0),
		         "the repeat Remove agrees", index++);

		Pair one(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		one.c.Enable(true, false, false);
		cnc_super_td_enable(one.r, 1, 0, 0);
		check_eq(one.c.Remove(false), cnc_super_td_remove(one.r, 0),
		         "the one-time Remove agrees", index++);
		st = one.state(index, "the one-time refusal");
		check_eq(st.present, 1, "still present", index++);
		check_eq(one.c.Remove(true), cnc_super_td_remove(one.r, 1),
		         "the forced Remove agrees", index++);
		st = one.state(index, "after the forced Remove");
		check_eq(st.present, 0, "removed", index++);
		check_eq(st.one_time, 1, "the stored flag survives", index++);
	}

	std::printf("==> discharged recharges or removes\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(50, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		p.c.Enable(false, false, false);
		cnc_super_td_enable(p.r, 0, 0, 0);
		set_frame(10);
		p.c.Forced_Charge(false);
		cnc_super_td_forced_charge(p.r, 0);
		State st = p.state(index, "after the forced charge");
		check_eq(st.ready, 1, "ready", index++);
		check_eq(p.c.Discharged(false), cnc_super_td_discharged(p.r, 0),
		         "the ordinary Discharged agrees", index++);
		st = p.state(index, "after the ordinary Discharged");
		check_eq(st.ready, 0, "unready", index++);
		check_eq(st.control_time, 50, "the countdown restarted", index++);
		check_eq(st.old_stage, -1, "the stage sentinel was reset", index++);
		check_eq(st.present, 1, "still present", index++);

		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair one(50, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		one.c.Enable(true, false, false);
		cnc_super_td_enable(one.r, 1, 0, 0);
		one.c.Forced_Charge(false);
		cnc_super_td_forced_charge(one.r, 0);
		check_eq(one.c.Discharged(true), cnc_super_td_discharged(one.r, 1),
		         "the one-time Discharged agrees", index++);
		st = one.state(index, "after the one-time Discharged");
		check_eq(st.present, 0, "removed", index++);
		check_eq(st.ready, 0, "unready", index++);
		check_eq(st.one_time, 0, "the one-time flag was cleared", index++);
	}

	std::printf("==> forced charge fills, clears suspension and announces\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_ION_READY, VOX_ION_CHARGING, VOX_NONE, VOX_NONE);
		p.c.Forced_Charge(true);
		cnc_super_td_forced_charge(p.r, 1);
		State st = p.state(index, "the absent forced charge");
		check_eq(st.ready, 0, "an absent weapon refuses", index++);
		check_eq(st.speak_calls, 0, "silently", index++);

		p.c.Enable(false, false, false);
		cnc_super_td_enable(p.r, 0, 0, 0);
		p.c.Suspend(true);
		cnc_super_td_suspend(p.r, 1);
		st = p.state(index, "suspended before the forced charge");
		check_eq(st.suspended, 1, "suspended", index++);
		p.c.Forced_Charge(true);
		cnc_super_td_forced_charge(p.r, 1);
		st = p.state(index, "after the forced charge");
		check_eq(st.ready, 1, "ready", index++);
		check_eq(st.suspended, 0, "the suspension was cleared", index++);
		check_eq(st.anim_stage, 102, "full animation", index++);
		check_speaks(st, {VOX_ION_READY}, "the recharge voice announced", index);
	}

	std::printf("==> impatient click picks the shipped voice\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_NONE, VOX_NONE, VOX_NOT_READY, VOX_SUSPENDED);
		p.c.Impatient_Click();
		cnc_super_td_impatient_click(p.r);
		State st = p.state(index, "the impatient click");
		check_speaks(st, {VOX_NOT_READY}, "the impatient voice", index);

		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		p.c.Enable(false, false, true);
		cnc_super_td_enable(p.r, 0, 0, 1);
		st = p.state(index, "quietly suspended");
		check_eq(st.suspended, 1, "suspended", index++);
		p.c.Impatient_Click();
		cnc_super_td_impatient_click(p.r);
		st = p.state(index, "the suspended click");
		check_speaks(st, {VOX_SUSPENDED}, "the suspend voice", index);

		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		Pair silent(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		silent.c.Impatient_Click();
		cnc_super_td_impatient_click(silent.r);
		st = silent.state(index, "the silent click");
		check_eq(st.speak_calls, 0, "VOX_NONE is silent", index++);
	}

	std::printf("==> a suspended weapon reports the reset once\n");
	{
		CNC_SuperCpp_Reset();
		cnc_super_td_reset();
		set_frame(0);
		Pair p(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
		p.c.Enable(false, false, false);
		cnc_super_td_enable(p.r, 0, 0, 0);
		set_frame(20);
		check_eq(p.c.AI(false), cnc_super_td_ai(p.r, 0),
		         "the first stage agrees", index++);
		State st = p.state(index, "after the first AI");
		check_eq(st.old_stage, 20, "stage 20", index++);
		p.c.Suspend(true);
		cnc_super_td_suspend(p.r, 1);
		check_eq(p.c.AI(false), cnc_super_td_ai(p.r, 0),
		         "the suspension AI agrees", index++);
		st = p.state(index, "after the suspension AI");
		check_eq(st.old_stage, -1, "the stage was reset", index++);
		check_eq(p.c.AI(false), cnc_super_td_ai(p.r, 0),
		         "the repeat suspension AI agrees", index++);
		st = p.state(index, "after the repeat suspension AI");
		check_eq(st.old_stage, -1, "and stays reset", index++);
	}

	std::printf("\n");
	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	} else {
		std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
		return 1;
	}
}
