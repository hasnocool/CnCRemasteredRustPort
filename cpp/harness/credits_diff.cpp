// Differential harness for the Red Alert `CreditClass`.
//
// The C++ side is the shipped `CREDITS.CPP` over the closure stub; the Rust
// side is `rust/cnc_credits`. Both are driven with the same player money,
// display width, frame counter and mission-timer state, and both record what
// they asked the display, sound and map layers to do. Every recorded value is
// checked against the shipped arithmetic and against the other side.
//
// Note the shipped `WIN32` shape of `Graphic_Logic` (`CREDITS.CPP:113-119`):
// the `"%ld"` printer sits in the `#else` arm, so under the release defines
// the closure reaches no print call at all -- the record still carries the
// print fields, and the harness checks both sides agree that they stay
// untouched.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/credits/creditsstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define private public
#include "credits.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in creditsstub.cpp) -----------------------

struct CNC_Credits_Record {
	int SoundCalls;
	int SoundVoc[4];
	int SoundVolume[4];

	int PrintCalls;
	char PrintText[4][16];
	int PrintX[4];
	int PrintY[4];
	int PrintFore[4];
	int PrintBack[4];
	int PrintFlag[4];
	long PrintData[4];

	int MapCalls;
	int MapComplete[4];

	int ResolutionCalls;
};

extern "C" const CNC_Credits_Record *CNC_Credits_Record_Get(void);
extern "C" void CNC_Credits_Record_Reset(void);
extern "C" void CNC_Credits_Seen_Width_Set(int width);
extern "C" void CNC_Credits_Frame_Set(long frame);
extern "C" void CNC_Credits_Timer_Set(long started, long delay, int was_started);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t SoundCalls;
	int32_t SoundVoc[4];
	int32_t SoundVolume[4];

	int32_t PrintCalls;
	uint8_t PrintText[4][16];
	int32_t PrintX[4];
	int32_t PrintY[4];
	int32_t PrintFore[4];
	int32_t PrintBack[4];
	int32_t PrintFlag[4];
	int64_t PrintData[4];

	int32_t MapCalls;
	int32_t MapComplete[4];

	int32_t ResolutionCalls;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_credits_create(void);
void cnc_credits_destroy(void *credit);
void cnc_credits_graphic_logic(void *credit, int forced);
void cnc_credits_ai(void *credit, int forced, int64_t tiberium,
	int64_t credits, int has_player, int logic_only);
int64_t cnc_credits_get_credits(void *credit);
void cnc_credits_set_credits(void *credit, int64_t value);
int64_t cnc_credits_get_current(void *credit);
void cnc_credits_set_current(void *credit, int64_t value);
int cnc_credits_get_to_redraw(void *credit);
void cnc_credits_set_to_redraw(void *credit, int flag);
int cnc_credits_get_up(void *credit);
void cnc_credits_set_up(void *credit, int flag);
int cnc_credits_get_audible(void *credit);
void cnc_credits_set_audible(void *credit, int flag);
int cnc_credits_get_countdown(void *credit);
void cnc_credits_set_countdown(void *credit, int value);
void cnc_credits_set_seen_width(int width);
void cnc_credits_set_frame(int64_t frame);
void cnc_credits_set_timer(uint64_t started, uint64_t delay, int was_started);
void cnc_credits_draw_reset(void);
const RustDrawRecord *cnc_credits_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int sound_calls;
	int sound_voc[4];
	int sound_volume[4];
	int print_calls;
	char print_text[4][16];
	int print_x[4];
	int print_y[4];
	int print_fore[4];
	int print_back[4];
	int print_flag[4];
	long long print_data[4];
	int map_calls;
	int map_complete[4];
};

void copy_text(char dest[16], const uint8_t source[16])
{
	std::memset(dest, 0, 16);
	std::memcpy(dest, source, 16);
}

void copy_text(char dest[16], const char source[16])
{
	std::memset(dest, 0, 16);
	std::memcpy(dest, source, 16);
}

Snapshot from_cpp(void)
{
	const CNC_Credits_Record *r = CNC_Credits_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.sound_calls = r->SoundCalls;
	s.print_calls = r->PrintCalls;
	s.map_calls = r->MapCalls;
	for (int i = 0; i < 4; i++) {
		s.sound_voc[i] = r->SoundVoc[i];
		s.sound_volume[i] = r->SoundVolume[i];
		copy_text(s.print_text[i], r->PrintText[i]);
		s.print_x[i] = r->PrintX[i];
		s.print_y[i] = r->PrintY[i];
		s.print_fore[i] = r->PrintFore[i];
		s.print_back[i] = r->PrintBack[i];
		s.print_flag[i] = r->PrintFlag[i];
		s.print_data[i] = r->PrintData[i];
		s.map_complete[i] = r->MapComplete[i];
	}
	return s;
}

Snapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_credits_draw_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.sound_calls = r->SoundCalls;
	s.print_calls = r->PrintCalls;
	s.map_calls = r->MapCalls;
	for (int i = 0; i < 4; i++) {
		s.sound_voc[i] = r->SoundVoc[i];
		s.sound_volume[i] = r->SoundVolume[i];
		copy_text(s.print_text[i], r->PrintText[i]);
		s.print_x[i] = r->PrintX[i];
		s.print_y[i] = r->PrintY[i];
		s.print_fore[i] = r->PrintFore[i];
		s.print_back[i] = r->PrintBack[i];
		s.print_flag[i] = r->PrintFlag[i];
		s.print_data[i] = r->PrintData[i];
		s.map_complete[i] = r->MapComplete[i];
	}
	return s;
}

void check_eq(long long expected, long long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %lld, got %lld)\n",
			case_index, what, expected, actual);
	}
}

void check_true(bool value, const char *what)
{
	checks++;
	if (!value) {
		failures++;
		std::printf("FAIL case %d: %s\n", case_index, what);
	}
}

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.sound_calls, rust.sound_calls, "Sound_Effect calls agree");
	check_eq(cpp.print_calls, rust.print_calls, "Fancy_Text_Print calls agree");
	check_eq(cpp.map_calls, rust.map_calls, "Flag_To_Redraw calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.sound_voc[i], rust.sound_voc[i], "sample id agrees");
		check_eq(cpp.sound_volume[i], rust.sound_volume[i], "sample volume agrees");
		check_true(std::memcmp(cpp.print_text[i], rust.print_text[i], 16) == 0,
			"printed format agrees");
		check_eq(cpp.print_x[i], rust.print_x[i], "print x agrees");
		check_eq(cpp.print_y[i], rust.print_y[i], "print y agrees");
		check_eq(cpp.print_fore[i], rust.print_fore[i], "print fore agrees");
		check_eq(cpp.print_back[i], rust.print_back[i], "print back agrees");
		check_eq(cpp.print_flag[i], rust.print_flag[i], "print flag agrees");
		check_eq(cpp.print_data[i], rust.print_data[i], "print data agrees");
		check_eq(cpp.map_complete[i], rust.map_complete[i], "map flag agrees");
	}
}

struct Pair {
	CreditClass cpp;
	HouseClass cpp_house;
	void *rust;

	Pair() : cpp(), cpp_house(), rust(cnc_credits_create())
	{
		cpp_house.Tiberium = 0;
		cpp_house.Credits = 0;
	}

	~Pair()
	{
		cnc_credits_destroy(rust);
	}
};

void set_state(Pair &p, long long credits, long long current,
	bool to_redraw, bool up, bool audible, int countdown)
{
	p.cpp.Credits = credits;
	p.cpp.Current = current;
	p.cpp.IsToRedraw = to_redraw ? 1u : 0u;
	p.cpp.IsUp = up ? 1u : 0u;
	p.cpp.IsAudible = audible ? 1u : 0u;
	p.cpp.Countdown = countdown;

	cnc_credits_set_credits(p.rust, credits);
	cnc_credits_set_current(p.rust, current);
	cnc_credits_set_to_redraw(p.rust, to_redraw ? 1 : 0);
	cnc_credits_set_up(p.rust, up ? 1 : 0);
	cnc_credits_set_audible(p.rust, audible ? 1 : 0);
	cnc_credits_set_countdown(p.rust, countdown);
}

void set_money(Pair &p, long long tiberium, long long credits)
{
	p.cpp_house.Tiberium = tiberium;
	p.cpp_house.Credits = credits;
}

void set_width(int width)
{
	SeenBuff.Width = width;
	cnc_credits_set_seen_width(width);
}

/* The AI frame guard (`CREDITS.CPP:167`'s `static int _last`) is a static on
** both sides; the harness drives the frame forward so every case runs. */
long harness_frame = 100;

void step_frame(void)
{
	harness_frame += 7;
	CNC_Credits_Frame_Set(harness_frame);
	cnc_credits_set_frame(harness_frame);
}

/* The mission timer the AI consults (`CREDITS.CPP:180-186`): stopped, so the
** default cases do not take the timer arm. */
void set_timer_stopped(void)
{
	/* `Started = 0xFFFFFFFF` is the stopped state (`FTIMER.H:634-637`); with
	** `DelayTime = 0` the conversion reads zero. */
	CNC_Credits_Timer_Set(0xFFFFFFFF, 0, 1);
	cnc_credits_set_timer(0xFFFFFFFF, 0, 1);
}

long long cpp_state(Pair &p, int index)
{
	switch (index) {
	case 0: return p.cpp.Credits;
	case 1: return p.cpp.Current;
	case 2: return p.cpp.IsToRedraw;
	case 3: return p.cpp.IsUp;
	case 4: return p.cpp.IsAudible;
	default: return p.cpp.Countdown;
	}
}

long long rust_state(void *rust, int index)
{
	switch (index) {
	case 0: return cnc_credits_get_credits(rust);
	case 1: return cnc_credits_get_current(rust);
	case 2: return cnc_credits_get_to_redraw(rust);
	case 3: return cnc_credits_get_up(rust);
	case 4: return cnc_credits_get_audible(rust);
	default: return cnc_credits_get_countdown(rust);
	}
}

void compare_state(Pair &p)
{
	static const char *names[6] = {
		"Credits", "Current", "IsToRedraw", "IsUp", "IsAudible", "Countdown"
	};
	for (int i = 0; i < 6; i++) {
		check_eq(cpp_state(p, i), rust_state(p.rust, i), names[i]);
	}
}

struct Outcome {
	Snapshot cpp;
	Snapshot rust;
};

Outcome run_ai(Pair &p, bool forced, bool has_player, bool logic_only)
{
	CNC_Credits_Record_Reset();
	cnc_credits_draw_reset();
	step_frame();
	set_timer_stopped();

	p.cpp.AI(forced ? 1 : 0, has_player ? &p.cpp_house : NULL, logic_only ? 1 : 0);
	cnc_credits_ai(p.rust, forced ? 1 : 0,
		p.cpp_house.Tiberium, p.cpp_house.Credits,
		has_player ? 1 : 0, logic_only ? 1 : 0);

	Outcome o;
	o.cpp = from_cpp();
	o.rust = from_rust();
	compare_state(p);
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

Outcome run_graphic(Pair &p, bool forced)
{
	CNC_Credits_Record_Reset();
	cnc_credits_draw_reset();

	p.cpp.Graphic_Logic(forced ? 1 : 0);
	cnc_credits_graphic_logic(p.rust, forced ? 1 : 0);

	Outcome o;
	o.cpp = from_cpp();
	o.rust = from_rust();
	compare_state(p);
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped closure constants\n");
	{
		case_index++;
		check_eq(0, TBLACK, "TBLACK is the first ColorType");
		check_eq(11, BLUE, "fore BLUE is the twelfth ColorType");
		check_eq(12, BLACK, "BLACK is the thirteenth ColorType");
		check_eq(6, PCOLOR_GREY, "PCOLOR_GREY is the seventh after PCOLOR_NONE=-1");
		check_eq(82, VOC_MONEY_UP, "VOC_MONEY_UP is 82 in the shipped sequence");
		check_eq(83, VOC_MONEY_DOWN, "VOC_MONEY_DOWN is 83");
		check_eq(2, RESFACTOR, "RESFACTOR is 2 under the shipped WIN32");
		check_eq(15, TICKS_PER_SECOND, "TICKS_PER_SECOND is 15");
		check_eq(1, Bound(0, 1, 143), "Bound clamps up to the min");
		check_eq(143, Bound(10000, 1, 143), "Bound clamps down to the max");
		check_eq(77, Bound(77, 1, 143), "Bound leaves an in-range value");
		check_eq(0x8000, (long)fixed(1, 2).Raw, "fixed(1, 2) is PRECISION/2");
	}

	std::printf("==> the shipped constructor is null\n");
	{
		case_index++;
		Pair p;
		check_eq(0, p.cpp.Credits, "C++ Credits");
		check_eq(0, p.cpp.Current, "C++ Current");
		check_eq(0, (int)p.cpp.IsToRedraw, "C++ IsToRedraw");
		check_eq(0, (int)p.cpp.IsUp, "C++ IsUp");
		check_eq(0, (int)p.cpp.IsAudible, "C++ IsAudible");
		check_eq(0, p.cpp.Countdown, "C++ Countdown");
		compare_state(p);
	}

	std::printf("==> forced read snaps to the player's money\n");
	{
		case_index++;
		Pair p;
		set_money(p, 1000, 0);
		Outcome o = run_ai(p, true, true, false);
		check_eq(1000, p.cpp.Credits, "Credits follows Available_Money");
		check_eq(1000, p.cpp.Current, "Current snaps");
		check_eq(1, (int)p.cpp.IsToRedraw, "the display is flagged");
		check_eq(0, (int)p.cpp.IsAudible, "a forced snap is silent");
		check_eq(0, p.cpp.Countdown, "a forced snap skips the delay");
		check_eq(1, o.cpp.map_calls, "one Map.Flag_To_Redraw");
		check_eq(0, o.cpp.map_complete[0], "Flag_To_Redraw(false)");
	}

	std::printf("==> logic_only suppresses the map flag\n");
	{
		case_index++;
		Pair p;
		set_money(p, 1000, 0);
		Outcome o = run_ai(p, true, true, true);
		check_eq(0, o.cpp.map_calls, "no Map.Flag_To_Redraw");
		check_eq(1, (int)p.cpp.IsToRedraw, "the display is still flagged");
	}

	std::printf("==> the unforced step is ABS(diff) >> 3 bounded into [1, 71+72]\n");
	{
		case_index++;
		Pair p;
		set_money(p, 1000, 0);
		Outcome o = run_ai(p, false, true, false);
		check_eq(125, p.cpp.Current, "1000 >> 3");
		check_eq(1, p.cpp.Countdown, "the rising step arms one tick");
		check_eq(1, (int)p.cpp.IsAudible, "the change is audible");
		check_eq(1, (int)p.cpp.IsUp, "the balance rose");
		check_eq(1, (int)p.cpp.IsToRedraw, "the display is flagged");
		check_eq(1, o.cpp.map_calls, "one map flag");

		case_index++;
		Pair rich;
		set_money(rich, 2000, 0);
		run_ai(rich, false, true, false);
		check_eq(143, rich.cpp.Current, "2000 >> 3 clamps to 71+72");

		case_index++;
		Pair poor;
		set_money(poor, 4, 0);
		run_ai(poor, false, true, false);
		check_eq(1, poor.cpp.Current, "4 >> 3 clamps up to 1");
	}

	std::printf("==> a falling balance steps down with IsUp clear\n");
	{
		case_index++;
		Pair p;
		set_state(p, 0, 1000, false, true, false, 0);
		set_money(p, 0, 0);
		run_ai(p, false, true, false);
		check_eq(875, p.cpp.Current, "1000 - (1000 >> 3)");
		check_eq(3, p.cpp.Countdown, "the falling step arms three ticks");
		check_eq(1, (int)p.cpp.IsAudible, "the fall is audible");
		check_eq(0, (int)p.cpp.IsUp, "the balance fell");
	}

	std::printf("==> the countdown holds the display then steps\n");
	{
		case_index++;
		Pair p;
		set_state(p, 0, 0, false, false, false, 2);
		set_money(p, 1000, 0);
		Outcome first = run_ai(p, false, true, false);
		check_eq(1, p.cpp.Countdown, "one armed tick was consumed");
		check_eq(0, p.cpp.Current, "the remaining tick returns early");
		check_eq(0, (int)p.cpp.IsToRedraw, "an early return leaves the flag");
		check_eq(0, first.cpp.map_calls, "no map flag on the early return");

		Outcome second = run_ai(p, false, true, false);
		check_eq(125, p.cpp.Current, "the spent tick steps");
		check_eq(1, p.cpp.Countdown, "the step re-arms the tick");
		check_eq(1, second.cpp.map_calls, "one map flag");

		Outcome third = run_ai(p, false, true, false);
		check_eq(234, p.cpp.Current, "the re-armed tick is consumed and steps");
		check_eq(1, p.cpp.Countdown, "the step re-arms the tick again");
		check_eq(1, third.cpp.map_calls, "one map flag");
	}

	std::printf("==> equal values and a null player return early\n");
	{
		case_index++;
		Pair p;
		set_state(p, 500, 500, false, false, false, 0);
		set_money(p, 500, 0);
		Outcome o = run_ai(p, true, true, false);
		check_eq(0, (int)p.cpp.IsToRedraw, "Current == Credits returns first");
		check_eq(0, o.cpp.map_calls, "no map flag");

		case_index++;
		Pair null_player;
		set_state(null_player, 9, 7, false, false, false, 0);
		Outcome n = run_ai(null_player, true, false, false);
		check_eq(9, null_player.cpp.Credits, "a null player is not read");
		check_eq(7, null_player.cpp.Current, "the display is untouched");
		check_eq(0, n.cpp.map_calls, "no map flag");
	}

	std::printf("==> the money is floored at zero\n");
	{
		case_index++;
		Pair p;
		set_state(p, 0, 100, false, false, false, 0);
		set_money(p, -50, 0);
		run_ai(p, false, true, false);
		check_eq(0, p.cpp.Credits, "max(Credits, 0L)");
		check_eq(88, p.cpp.Current, "100 - (100 >> 3)");
		check_eq(0, (int)p.cpp.IsUp, "the floor makes the step negative");
	}

	std::printf("==> the shipped WIN32 build prints nothing in graphic logic\n");
	{
		case_index++;
		set_width(320);
		Pair p;
		set_state(p, 0, 1234, false, false, false, 0);
		Outcome o = run_graphic(p, true);
		check_eq(0, o.cpp.print_calls,
			"the %ld printer sits in the #else arm of #ifdef WIN32");
		check_eq(0, o.cpp.sound_calls, "no sample without IsAudible");
		check_eq(0, (int)p.cpp.IsToRedraw, "the redraw flag is cleared");
		check_eq(0, (int)p.cpp.IsAudible, "the audible flag is cleared");
	}

	std::printf("==> graphic logic sounds the money sample\n");
	{
		case_index++;
		set_width(640);
		Pair p;
		set_state(p, 0, 5, true, true, true, 0);
		Outcome flagged = run_graphic(p, false);
		check_eq(0, flagged.cpp.print_calls, "the WIN32 arm has no print call");
		check_eq(1, flagged.cpp.sound_calls, "the flag forces the sample");
		check_eq(82, flagged.cpp.sound_voc[0], "IsUp plays VOC_MONEY_UP");
		check_eq(0x8000, flagged.cpp.sound_volume[0], "at fixed(1, 2)");
		check_eq(0, (int)p.cpp.IsToRedraw, "the flag is consumed");
		check_eq(0, (int)p.cpp.IsAudible, "the sample flag is consumed");

		case_index++;
		set_state(p, 0, 5, false, false, true, 0);
		Outcome down = run_graphic(p, true);
		check_eq(83, down.cpp.sound_voc[0], "!IsUp plays VOC_MONEY_DOWN");
		check_eq(0x8000, down.cpp.sound_volume[0], "at fixed(1, 2)");
	}

	std::printf("==> the AI matrix agrees on both sides\n");
	{
		static const long long money[] = {0, 1, 500, 1000, 2000, -50};
		static const long long current[] = {0, 100, 500, 1000};
		for (int mi = 0; mi < 6; mi++) {
			for (int ci = 0; ci < 4; ci++) {
				for (int forced = 0; forced <= 1; forced++) {
					for (int logic_only = 0; logic_only <= 1; logic_only++) {
						for (int countdown = 0; countdown <= 3; countdown++) {
							case_index++;
							Pair p;
							set_state(p, 0, current[ci], countdown != 0,
								(countdown && current[ci] > money[mi]),
								false, countdown);
							set_money(p, money[mi], 0);
							run_ai(p, forced != 0, true, logic_only != 0);
						}
					}
				}
			}
		}
	}

	std::printf("==> the graphic matrix agrees on both sides\n");
	{
		static const int widths[] = {320, 640};
		static const long long current[] = {0, 1234, -42};
		for (int wi = 0; wi < 2; wi++) {
			set_width(widths[wi]);
			for (int ci = 0; ci < 3; ci++) {
				for (int forced = 0; forced <= 1; forced++) {
					for (int flag = 0; flag <= 1; flag++) {
						for (int audible = 0; audible <= 1; audible++) {
							for (int up = 0; up <= 1; up++) {
								case_index++;
								Pair p;
								set_state(p, 0, current[ci], flag != 0,
									up != 0, audible != 0, 0);
								run_graphic(p, forced != 0);
							}
						}
					}
				}
			}
		}
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
