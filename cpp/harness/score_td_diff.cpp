// Differential harness for the Tiberian Dawn score screen
// (`TIBERIANDAWN/SCORE.CPP`).
//
// The C++ side is the shipped score screen over the closure stub in
// `cpp/extracted/score_td`; the Rust side is `rust/cnc_score_td`. Both are
// driven with the same scripted houses, logic owners, hall-of-fame file,
// multiplayer table and tick-scheduled keys, and both record every page,
// shape, text, sound, palette, animation, file and input call. The harness
// checks the two records word for word (bounded event array, per-op
// counts, rolling hash), then pins the shipped arithmetic on both sides:
//
//   * the GDI presentation's leadership/efficiency/total ratings land in
//     the hall of fame at the shipped values (192 at level 5 for the
//     fixture below), and the typed name "AC" (A, B, backspace, C) is
//     what Input_Name leaves behind;
//   * the NOD presentation with a full hall of fame still enters at the
//     bottom (the shipped last-entry zeroing) and names via Input_Name,
//     while the multiplayer presentations take Cycle_Wait_Click;
//   * the multiplayer presentation prints the scripted table (and shifts
//     it when MPlayerCurGame is at the shipped maximum);
//   * the Jurassic early return records nothing;
//   * Call_Back_Delay runs its ticks, and the Ctrl+Q cheat latches
//     ControlQ so later delays collapse to one tick.
//
// The record layout is repeated verbatim from `scorestub.cpp` and the
// crate's `#[repr(C)] ScoreRecord`.
#include "score.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in scorestub.cpp) ---------------------------

struct CNC_Score_Event {
	int op;
	int a;
	int b;
	int c;
	int d;
	int e;
	int f;
};

struct CNC_Score_Record {
	unsigned int Hash;
	int TotalEvents;
	int OpCounts[64];
	int CallBacks;
	int GetKeyCalls;
	int CheckKeyCalls;
	int KeyboardClears;
	int InputExhausted;
	int FirstGetKeyTick;
	int TextStringCalls;
	int StringWidthCalls;
	int HallScore[7];
	int HallLevel[7];
	unsigned int HallNameHash[7];
	long Ticks;
	CNC_Score_Event Events[512];
};

extern "C" const CNC_Score_Record *CNC_Score_Record_Get(void);
extern "C" void CNC_Score_Reset(void);
extern "C" void CNC_Score_Set_Player_House(int);
extern "C" void CNC_Score_Set_House_Stats(int, int, int, int, int, int);
extern "C" void CNC_Score_Set_Logic(int, int const *);
extern "C" void CNC_Score_Push_Key_At(long, int);
extern "C" void CNC_Score_Set_Down(int, int);
extern "C" void CNC_Score_Set_Hall_Available(int);
extern "C" void CNC_Score_Set_Hall_Entry(int, int, int, char const *);
extern "C" void CNC_Score_Set_MPlayer(int, char const *, int, int, int, int, int, int);
extern "C" void CNC_Score_Set_MPlayer_Cur_Game(int);
extern "C" void CNC_Score_Set_Build_Level(unsigned);
extern "C" void CNC_Score_Set_Scenario(unsigned);
extern "C" void CNC_Score_Set_Thingies(int);
extern "C" void CNC_Score_Set_Jurassic(int);
extern "C" void CNC_Score_Snapshot_Hall(void);

// --- the Rust ABI ------------------------------------------------------------

extern "C" {
void cnc_score_td_reset(void);
void cnc_score_td_set_player_house(int);
void cnc_score_td_set_house_stats(int, int, int, int, int, int);
void cnc_score_td_set_logic(int, int const *);
void cnc_score_td_push_key_at(long, int);
void cnc_score_td_set_down(int, int);
void cnc_score_td_set_hall_available(int);
void cnc_score_td_set_hall_entry(int, int, int, char const *);
void cnc_score_td_set_mplayer(int, char const *, int, int, int, int, int, int);
void cnc_score_td_set_mplayer_cur_game(int);
void cnc_score_td_set_build_level(unsigned);
void cnc_score_td_set_scenario(unsigned);
void cnc_score_td_set_thingies(int);
void cnc_score_td_set_jurassic(int);
void cnc_score_td_snapshot_hall(void);
const CNC_Score_Record *cnc_score_td_record(void);
void *cnc_score_td_new_score(unsigned long);
long cnc_score_td_score_field(void *, int);
void cnc_score_td_free_score(void *);
void cnc_score_td_presentation(void *);
void cnc_score_td_multi_presentation(void);
void cnc_score_td_call_back_delay(int);
}

// --- harness state -----------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void expect_int(char const *what, long actual, long expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %ld, expected %ld\n", what, actual, expected);
	}
}

void expect_true(char const *what, bool cond)
{
	expect_int(what, cond ? 1 : 0, 1);
}

void compare_records(char const *scenario, CNC_Score_Record const *cpp_rec,
	CNC_Score_Record const *rust_rec)
{
	char what[160];
	std::snprintf(what, sizeof(what), "%s hash", scenario);
	expect_int(what, (long)cpp_rec->Hash, (long)rust_rec->Hash);
	std::snprintf(what, sizeof(what), "%s total events", scenario);
	expect_int(what, cpp_rec->TotalEvents, rust_rec->TotalEvents);
	std::snprintf(what, sizeof(what), "%s ticks", scenario);
	expect_int(what, cpp_rec->Ticks, rust_rec->Ticks);
	std::snprintf(what, sizeof(what), "%s callbacks", scenario);
	expect_int(what, cpp_rec->CallBacks, rust_rec->CallBacks);
	std::snprintf(what, sizeof(what), "%s get-key calls", scenario);
	expect_int(what, cpp_rec->GetKeyCalls, rust_rec->GetKeyCalls);
	std::snprintf(what, sizeof(what), "%s check-key calls", scenario);
	expect_int(what, cpp_rec->CheckKeyCalls, rust_rec->CheckKeyCalls);
	std::snprintf(what, sizeof(what), "%s keyboard clears", scenario);
	expect_int(what, cpp_rec->KeyboardClears, rust_rec->KeyboardClears);
	std::snprintf(what, sizeof(what), "%s input exhausted", scenario);
	expect_int(what, cpp_rec->InputExhausted, rust_rec->InputExhausted);
	std::snprintf(what, sizeof(what), "%s first get-key tick", scenario);
	expect_int(what, cpp_rec->FirstGetKeyTick, rust_rec->FirstGetKeyTick);
	std::snprintf(what, sizeof(what), "%s text-string calls", scenario);
	expect_int(what, cpp_rec->TextStringCalls, rust_rec->TextStringCalls);
	std::snprintf(what, sizeof(what), "%s string-width calls", scenario);
	expect_int(what, cpp_rec->StringWidthCalls, rust_rec->StringWidthCalls);
	for (int op = 1; op < 64; op++) {
		if (cpp_rec->OpCounts[op] != rust_rec->OpCounts[op]) {
			std::snprintf(what, sizeof(what), "%s op %d count", scenario, op);
			expect_int(what, cpp_rec->OpCounts[op], rust_rec->OpCounts[op]);
		}
	}
	int stored = cpp_rec->TotalEvents < 512 ? cpp_rec->TotalEvents : 512;
	for (int i = 0; i < stored; i++) {
		CNC_Score_Event const &a = cpp_rec->Events[i];
		CNC_Score_Event const &b = rust_rec->Events[i];
		if (a.op != b.op || a.a != b.a || a.b != b.b || a.c != b.c || a.d != b.d ||
			a.e != b.e || a.f != b.f) {
			++checks;
			++failures;
			std::printf("FAIL %s event %d: cpp {op=%d a=%d b=%d c=%d d=%d e=%d f=%d} "
				"rust {op=%d a=%d b=%d c=%d d=%d e=%d f=%d}\n",
				scenario, i, a.op, a.a, a.b, a.c, a.d, a.e, a.f, b.op, b.a, b.b,
				b.c, b.d, b.e, b.f);
			break;
		}
	}
	for (int i = 0; i < 7; i++) {
		std::snprintf(what, sizeof(what), "%s hall score %d", scenario, i);
		expect_int(what, cpp_rec->HallScore[i], rust_rec->HallScore[i]);
		std::snprintf(what, sizeof(what), "%s hall level %d", scenario, i);
		expect_int(what, cpp_rec->HallLevel[i], rust_rec->HallLevel[i]);
		std::snprintf(what, sizeof(what), "%s hall name hash %d", scenario, i);
		expect_int(what, (long)cpp_rec->HallNameHash[i], (long)rust_rec->HallNameHash[i]);
	}
}

// The GDI fixture (shared shape; the setters differ per side).
struct Fixture {
	int player_house;
	int units[3];
	int bldgs[3];
	int harvested[3];
	int initial[3];
	int money[3];
	int owners[16];
	int owner_count;
	unsigned build_level;
	unsigned scenario;
	unsigned long elapsed;
};

Fixture gdi_fixture()
{
	Fixture f;
	f.player_house = 0;
	f.units[0] = 10; f.units[1] = 20; f.units[2] = 4;
	f.bldgs[0] = 3; f.bldgs[1] = 5; f.bldgs[2] = 1;
	f.harvested[0] = 5000; f.harvested[1] = 3000; f.harvested[2] = 0;
	f.initial[0] = 10000; f.initial[1] = 8000; f.initial[2] = 0;
	f.money[0] = 7000; f.money[1] = 2000; f.money[2] = 0;
	int owners[12] = {0, 0, 0, 0, 1, 1, 2, 0, 1, 0, 2, 1};
	for (int i = 0; i < 12; i++) f.owners[i] = owners[i];
	f.owner_count = 12;
	f.build_level = 2;
	f.scenario = 5;
	f.elapsed = 266400;
	return (f);
}

Fixture nod_fixture()
{
	Fixture f;
	f.player_house = 1;
	f.units[0] = 15; f.units[1] = 25; f.units[2] = 6;
	f.bldgs[0] = 4; f.bldgs[1] = 7; f.bldgs[2] = 2;
	f.harvested[0] = 4000; f.harvested[1] = 6000; f.harvested[2] = 0;
	f.initial[0] = 9000; f.initial[1] = 12000; f.initial[2] = 0;
	f.money[0] = 3000; f.money[1] = 9500; f.money[2] = 0;
	int owners[12] = {1, 1, 1, 0, 1, 2, 1, 0, 1, 2, 0, 0};
	for (int i = 0; i < 12; i++) f.owners[i] = owners[i];
	f.owner_count = 12;
	f.build_level = 1;
	f.scenario = 9;
	f.elapsed = 5400;
	return (f);
}

void apply_fixture_cpp(Fixture const &f)
{
	CNC_Score_Set_Player_House(f.player_house);
	for (int i = 0; i < 3; i++) {
		CNC_Score_Set_House_Stats(i, f.units[i], f.bldgs[i], f.harvested[i],
			f.initial[i], f.money[i]);
	}
	CNC_Score_Set_Logic(f.owner_count, f.owners);
	CNC_Score_Set_Build_Level(f.build_level);
	CNC_Score_Set_Scenario(f.scenario);
}

void apply_fixture_rust(Fixture const &f)
{
	cnc_score_td_set_player_house(f.player_house);
	for (int i = 0; i < 3; i++) {
		cnc_score_td_set_house_stats(i, f.units[i], f.bldgs[i], f.harvested[i],
			f.initial[i], f.money[i]);
	}
	cnc_score_td_set_logic(f.owner_count, f.owners);
	cnc_score_td_set_build_level(f.build_level);
	cnc_score_td_set_scenario(f.scenario);
}

const int KA_RETURN_KEY = 0x100D;
const int KA_BACKSPACE_KEY = 0x1008;

void run_gdi_name()
{
	Fixture f = gdi_fixture();
	// C++ side.
	CNC_Score_Reset();
	apply_fixture_cpp(f);
	CNC_Score_Push_Key_At(1350, 'A');
	CNC_Score_Push_Key_At(1400, 'B');
	CNC_Score_Push_Key_At(1450, KA_BACKSPACE_KEY);
	CNC_Score_Push_Key_At(1500, 'C');
	CNC_Score_Push_Key_At(1550, KA_RETURN_KEY);
	ScoreClass score;
	score.Init();
	score.ElapsedTime = f.elapsed;
	score.Presentation();
	CNC_Score_Snapshot_Hall();
	CNC_Score_Record const *cpp_rec = CNC_Score_Record_Get();

	// Rust side.
	cnc_score_td_reset();
	apply_fixture_rust(f);
	cnc_score_td_push_key_at(1350, 'A');
	cnc_score_td_push_key_at(1400, 'B');
	cnc_score_td_push_key_at(1450, KA_BACKSPACE_KEY);
	cnc_score_td_push_key_at(1500, 'C');
	cnc_score_td_push_key_at(1550, KA_RETURN_KEY);
	void *rust_score = cnc_score_td_new_score(f.elapsed);
	cnc_score_td_presentation(rust_score);
	cnc_score_td_snapshot_hall();
	CNC_Score_Record const *rust_rec = cnc_score_td_record();

	compare_records("gdi-name", cpp_rec, rust_rec);

	// Shipped arithmetic: GKilled 10, NKilled 20, CKilled 4, GBKilled 3,
	// NBKilled 5, CBKilled 1, GHarvested 5000, NHarvested 3000; the total
	// ((31*40 + 4600 + 47*14) / 100) * (2+1) = 192 enters the hall at
	// level 5 under the typed name "AC".
	expect_int("gdi GKilled", score.GKilled, 10);
	expect_int("gdi NKilled", score.NKilled, 20);
	expect_int("gdi CKilled", score.CKilled, 4);
	expect_int("gdi GBKilled", score.GBKilled, 3);
	expect_int("gdi NBKilled", score.NBKilled, 5);
	expect_int("gdi CBKilled", score.CBKilled, 1);
	expect_int("gdi GHarvested", score.GHarvested, 5000);
	expect_int("gdi NHarvested", score.NHarvested, 3000);
	expect_int("gdi rust GKilled", cnc_score_td_score_field(rust_score, 2), 10);
	expect_int("gdi rust NHarvested", cnc_score_td_score_field(rust_score, 7), 3000);
	expect_int("gdi hall top score", cpp_rec->HallScore[0], 192);
	expect_int("gdi hall top level", cpp_rec->HallLevel[0], 5);
	expect_int("gdi hall second score", cpp_rec->HallScore[1], 0);
	expect_int("gdi input not exhausted", cpp_rec->InputExhausted, 0);
	cnc_score_td_free_score(rust_score);
}

void run_nod_cycle()
{
	Fixture f = nod_fixture();
	char const *names[7] = {"ACE", "BOB", "CAT", "DAN", "EVE", "FAY", "GIL"};
	int scores[7] = {900, 800, 700, 600, 500, 400, 300};
	// C++ side.
	CNC_Score_Reset();
	apply_fixture_cpp(f);
	CNC_Score_Set_Hall_Available(1);
	for (int i = 0; i < 7; i++) {
		CNC_Score_Set_Hall_Entry(i, scores[i], i + 1, names[i]);
	}
	CNC_Score_Push_Key_At(8000, KA_RETURN_KEY);
	ScoreClass score;
	score.Init();
	score.ElapsedTime = f.elapsed;
	score.Presentation();
	CNC_Score_Snapshot_Hall();
	CNC_Score_Record const *cpp_rec = CNC_Score_Record_Get();

	// Rust side.
	cnc_score_td_reset();
	apply_fixture_rust(f);
	cnc_score_td_set_hall_available(1);
	for (int i = 0; i < 7; i++) {
		cnc_score_td_set_hall_entry(i, scores[i], i + 1, names[i]);
	}
	cnc_score_td_push_key_at(8000, KA_RETURN_KEY);
	void *rust_score = cnc_score_td_new_score(f.elapsed);
	cnc_score_td_presentation(rust_score);
	cnc_score_td_snapshot_hall();
	CNC_Score_Record const *rust_rec = cnc_score_td_record();

	compare_records("nod-cycle", cpp_rec, rust_rec);
	expect_int("nod GKilled", score.GKilled, 15);
	expect_int("nod NKilled", score.NKilled, 25);
	expect_int("nod CKilled", score.CKilled, 6);
	expect_int("nod GBKilled", score.GBKilled, 4);
	expect_int("nod NBKilled", score.NBKilled, 7);
	expect_int("nod CBKilled", score.CBKilled, 2);
	expect_int("nod GHarvested", score.GHarvested, 4000);
	expect_int("nod NHarvested", score.NHarvested, 6000);
	// The shipped last-entry zeroing still lets the total (126) in at the
	// bottom of the full hall, at level 9; the other six are untouched.
	for (int i = 0; i < 6; i++) {
		expect_int("nod hall untouched", cpp_rec->HallScore[i], scores[i]);
	}
	expect_int("nod hall bottom score", cpp_rec->HallScore[6], 126);
	expect_int("nod hall bottom level", cpp_rec->HallLevel[6], 9);
	expect_int("nod input not exhausted", cpp_rec->InputExhausted, 0);
	cnc_score_td_free_score(rust_score);
}

void run_multi(int cur_game, char const *label)
{
	// C++ side.
	CNC_Score_Reset();
	CNC_Score_Set_MPlayer_Cur_Game(cur_game);
	CNC_Score_Set_MPlayer(0, "ACE", 3, 0, 10, 20, -1, 5);
	CNC_Score_Set_MPlayer(1, "BOB", 1, 2, 7, -1, 9, 11);
	CNC_Score_Set_MPlayer(2, "", 0, 0, 0, 0, 0, 0);
	CNC_Score_Set_MPlayer(3, "CAT", 5, 4, 1, 2, 3, 4);
	CNC_Score_Push_Key_At(5000, KA_RETURN_KEY);
	Multi_Score_Presentation();
	CNC_Score_Snapshot_Hall();
	CNC_Score_Record const *cpp_rec = CNC_Score_Record_Get();

	// Rust side.
	cnc_score_td_reset();
	cnc_score_td_set_mplayer_cur_game(cur_game);
	cnc_score_td_set_mplayer(0, "ACE", 3, 0, 10, 20, -1, 5);
	cnc_score_td_set_mplayer(1, "BOB", 1, 2, 7, -1, 9, 11);
	cnc_score_td_set_mplayer(2, "", 0, 0, 0, 0, 0, 0);
	cnc_score_td_set_mplayer(3, "CAT", 5, 4, 1, 2, 3, 4);
	cnc_score_td_push_key_at(5000, KA_RETURN_KEY);
	cnc_score_td_multi_presentation();
	cnc_score_td_snapshot_hall();
	CNC_Score_Record const *rust_rec = cnc_score_td_record();

	compare_records(label, cpp_rec, rust_rec);
	expect_int("multi input not exhausted", cpp_rec->InputExhausted, 0);
	expect_true("multi ran callbacks", cpp_rec->CallBacks > 0);
}

void run_jurassic()
{
	Fixture f = gdi_fixture();
	CNC_Score_Reset();
	apply_fixture_cpp(f);
	CNC_Score_Set_Thingies(1);
	CNC_Score_Set_Jurassic(1);
	ScoreClass score;
	score.Init();
	score.ElapsedTime = f.elapsed;
	score.Presentation();
	CNC_Score_Snapshot_Hall();
	CNC_Score_Record const *cpp_rec = CNC_Score_Record_Get();

	cnc_score_td_reset();
	apply_fixture_rust(f);
	cnc_score_td_set_thingies(1);
	cnc_score_td_set_jurassic(1);
	void *rust_score = cnc_score_td_new_score(f.elapsed);
	cnc_score_td_presentation(rust_score);
	cnc_score_td_snapshot_hall();
	CNC_Score_Record const *rust_rec = cnc_score_td_record();

	compare_records("jurassic", cpp_rec, rust_rec);
	expect_int("jurassic total events", cpp_rec->TotalEvents, 0);
	expect_int("jurassic GKilled", score.GKilled, 0);
	cnc_score_td_free_score(rust_score);
}

void run_call_back_delay()
{
	// Plain delay: 30 ticks.
	CNC_Score_Reset();
	Call_Back_Delay(30);
	CNC_Score_Snapshot_Hall();
	CNC_Score_Record const *cpp_rec = CNC_Score_Record_Get();
	long cpp_ticks = cpp_rec->Ticks;

	cnc_score_td_reset();
	cnc_score_td_call_back_delay(30);
	cnc_score_td_snapshot_hall();
	CNC_Score_Record const *rust_rec = cnc_score_td_record();

	compare_records("delay-plain", cpp_rec, rust_rec);
	expect_int("delay plain ticks", cpp_ticks, 30);

	// Ctrl+Q latches ControlQ: both delays collapse to one tick each.
	CNC_Score_Reset();
	CNC_Score_Set_Down(1, 1);
	Call_Back_Delay(30);
	Call_Back_Delay(30);
	CNC_Score_Snapshot_Hall();
	cpp_rec = CNC_Score_Record_Get();
	cpp_ticks = cpp_rec->Ticks;

	cnc_score_td_reset();
	cnc_score_td_set_down(1, 1);
	cnc_score_td_call_back_delay(30);
	cnc_score_td_call_back_delay(30);
	cnc_score_td_snapshot_hall();
	rust_rec = cnc_score_td_record();

	compare_records("delay-cheat", cpp_rec, rust_rec);
	expect_int("delay cheat ticks", cpp_ticks, 2);
}

} // namespace

int main()
{
	run_gdi_name();
	run_nod_cycle();
	run_multi(2, "multi");
	run_multi(3, "multi-shift");
	run_jurassic();
	run_call_back_delay();
	std::printf("%d checks, %d failures\n", checks, failures);
	return (failures == 0 ? 0 : 1);
}
