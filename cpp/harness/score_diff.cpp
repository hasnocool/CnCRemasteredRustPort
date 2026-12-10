// Differential harness for the Red Alert score screen
// (`REDALERT/SCORE.CPP`) over the closure stub in `cpp/extracted/score`.
// Both sides record every page/shape/text/sound/input call; the harness
// compares the two records word for word (bounded event array, per-op
// counts, rolling hash), then pins the shipped arithmetic on both sides.
// RA note: ScoreClass::Presentation and Multi_Score_Presentation bodies
// sit under `#if (0)` in the shipped source, so both record nothing.
#include "score.h"
#include <cstdint>
#include <cstdio>
#include <cstring>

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
extern "C" void CNC_Score_Random_Set(unsigned long);

extern "C" {
void cnc_score_reset(void);
void cnc_score_set_random(uint64_t);
void cnc_score_set_control_q(int);
void cnc_score_clear_score_objs(void);
const CNC_Score_Record *cnc_score_record(void);
void *cnc_score_new_score(uint64_t);
void cnc_score_free_score(void *);
long cnc_score_score_field(void *, int);
void cnc_score_init_score(void *);
void cnc_score_presentation(void *);
void cnc_score_multi_presentation(void);
void cnc_score_call_back_delay(int);
void cnc_score_cycle_wait_click(int);
void cnc_score_animate_score_objs(void);
void cnc_score_draw_bar_graphs(int, int, int);
void cnc_score_draw_infantry_men(void);
void cnc_score_new_infantry_anim(int, int);
int cnc_score_alloc_object(void *);
int cnc_score_infantry_man(int, int);
void cnc_score_set_infantry_man(int, int, int, int, const char *);
const char *cnc_score_int_print(int);
void *cnc_score_mix_retrieve(const char *);
void *cnc_score_new_time(int, int, const void *, int, int);
void *cnc_score_new_creds(int, int, const void *, int, int);
void *cnc_score_new_print_int(int, int, int, const void *, int);
void *cnc_score_new_print_ptr(const void *, int, int, const void *, int);
void *cnc_score_new_scale(const void *, int, int, const char *);
void cnc_score_anim_expire(void *);
int cnc_score_anim_stage(const void *);
}

extern int ControlQ;
int Alloc_Object(ScoreAnimClass *obj);
void Animate_Score_Objs(void);
void New_Infantry_Anim(int index, int anim);
void Draw_Bar_Graphs(int i, int gkilled, int nkilled);
void Draw_InfantryMen(void);
void Cycle_Wait_Click(bool cycle);
char *Int_Print(int a);
struct InfantryAnimMirror {
	int xpos;
	int ypos;
	void const *shapefile;
	void const *remap;
	int anim;
	int stage;
	char delay;
	InfantryTypeClass const *Class;
};
extern InfantryAnimMirror InfantryMan[10];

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

void reset_both(void)
{
	CNC_Score_Reset();
	cnc_score_reset();
	CNC_Score_Random_Set(0x1234);
	cnc_score_set_random(0x1234);
	ControlQ = 0;
	cnc_score_set_control_q(0);
	for (int i = 0; i < MAXSCOREOBJS; i++) ScoreObjs[i] = 0;
	cnc_score_clear_score_objs();
}

} // namespace
int main(void)
{
	// Constants pinned from the shipped RA headers (both sides via stub).
	expect_int("HOUSE_GOOD", HOUSE_GOOD, 8);
	expect_int("HOUSE_USSR", HOUSE_USSR, 2);
	expect_int("DO_GUN_DEATH", DO_GUN_DEATH, 11);
	expect_int("DO_WALK", DO_WALK, 3);
	expect_int("TXT_SCORE_TIME", TXT_SCORE_TIME, 271);
	expect_int("VOC_CRUMBLE", VOC_CRUMBLE, 82);
	expect_int("RESFACTOR", RESFACTOR, 1);

	// ScoreClass::Init zeroes every field on both sides.
	{
		reset_both();
		ScoreClass cs;
		cs.Score = 99; cs.NKilled = 5; cs.ElapsedTime = 77; cs.GKilled = 3;
		cs.Init();
		void *rp = cnc_score_new_score(77);
		cnc_score_init_score(rp);
		for (int f = 0; f <= 10; f++) {
			long cv = f == 0 ? cs.Score : f == 1 ? cs.NKilled : f == 2 ? cs.GKilled :
				f == 3 ? cs.CKilled : f == 4 ? cs.NBKilled : f == 5 ? cs.GBKilled :
				f == 6 ? cs.CBKilled : f == 7 ? cs.NHarvested : f == 8 ? cs.GHarvested :
				f == 9 ? cs.CHarvested : (long)cs.ElapsedTime;
			char what[64];
			std::snprintf(what, sizeof(what), "init field %d", f);
			expect_int(what, cv, 0);
			expect_int(what, cnc_score_score_field(rp, f), 0);
		}
		cnc_score_free_score(rp);
	}

	// Presentation + Multi_Score_Presentation are #if (0) in RA: no events.
	{
		reset_both();
		ScoreClass cs;
		cs.Presentation();
		Multi_Score_Presentation();
		void *rp = cnc_score_new_score(0);
		cnc_score_presentation(rp);
		cnc_score_multi_presentation();
		cnc_score_free_score(rp);
		expect_int("presentation dead cpp events", CNC_Score_Record_Get()->TotalEvents, 0);
		expect_int("presentation dead rs events", cnc_score_record()->TotalEvents, 0);
		compare_records("presentation_dead", CNC_Score_Record_Get(), cnc_score_record());
	}

	// Anim lifecycle: Time / Creds / Print / Scale through Alloc_Object.
	{
		reset_both();
		ScoreTimeClass *ct = new ScoreTimeClass(10, 20, MFCD::Retrieve("TIME.SHP"), 2, 4);
		ScoreCredsClass *cc = new ScoreCredsClass(5, 6, MFCD::Retrieve("CREDITS.SHP"), 3, 7);
		ScorePrintClass *cp = new ScorePrintClass(TXT_SCORE_TIME, 30, 40, 0, 0);
		static char pal[] = "palpalpal";
		ScoreScaleClass *cs2 = new ScoreScaleClass("AB", 10, 10, pal);
		expect_int("alloc time", Alloc_Object(ct), 0);
		expect_int("alloc creds", Alloc_Object(cc), 1);
		expect_int("alloc print", Alloc_Object(cp), 2);
		expect_int("alloc scale", Alloc_Object(cs2), 3);
		expect_int("time xpos cpp", ct->XPos, 10);
		expect_int("scale stage0 cpp", cs2->Stage, 5);

		void *rt = cnc_score_new_time(10, 20, cnc_score_mix_retrieve("TIME.SHP"), 2, 4);
		void *rc = cnc_score_new_creds(5, 6, cnc_score_mix_retrieve("CREDITS.SHP"), 3, 7);
		void *rp2 = cnc_score_new_print_int(TXT_SCORE_TIME, 30, 40, 0, 0);
		void *rs2 = cnc_score_new_scale("AB", 10, 10, pal);
		expect_int("alloc time rs", cnc_score_alloc_object(rt), 0);
		expect_int("alloc creds rs", cnc_score_alloc_object(rc), 1);
		expect_int("alloc print rs", cnc_score_alloc_object(rp2), 2);
		expect_int("alloc scale rs", cnc_score_alloc_object(rs2), 3);
		expect_int("scale stage0 rs", cnc_score_anim_stage(rs2), 5);

		Animate_Score_Objs();
		cnc_score_animate_score_objs();
		expect_int("time stage cpp", ct->Stage, 1);
		expect_int("creds stage cpp", cc->Stage, 1);
		expect_int("print stage cpp", cp->Stage, 1);
		expect_int("scale stage cpp", cs2->Stage, 4);
		expect_int("time stage rs", cnc_score_anim_stage(rt), 1);
		expect_int("creds stage rs", cnc_score_anim_stage(rc), 1);
		expect_int("print stage rs", cnc_score_anim_stage(rp2), 1);
		expect_int("scale stage rs", cnc_score_anim_stage(rs2), 4);
		compare_records("anim1", CNC_Score_Record_Get(), cnc_score_record());

		// No expiry: second animate changes nothing.
		Animate_Score_Objs();
		cnc_score_animate_score_objs();
		expect_int("time stage2 cpp", ct->Stage, 1);
		expect_int("scale stage2 cpp", cs2->Stage, 4);

		// Expire all timers, animate again.
		ct->Timer.DelayTime = 0; cc->Timer.DelayTime = 0;
		cp->Timer.DelayTime = 0; cs2->Timer.DelayTime = 0;
		cnc_score_anim_expire(rt); cnc_score_anim_expire(rc);
		cnc_score_anim_expire(rp2); cnc_score_anim_expire(rs2);
		Animate_Score_Objs();
		cnc_score_animate_score_objs();
		expect_int("time wrap cpp", ct->Stage, 0);
		expect_int("creds stage3 cpp", cc->Stage, 2);
		expect_int("print stage3 cpp", cp->Stage, 2);
		expect_int("scale stage3 cpp", cs2->Stage, 3);
		expect_int("time wrap rs", cnc_score_anim_stage(rt), 0);
		expect_int("scale stage3 rs", cnc_score_anim_stage(rs2), 3);
		compare_records("anim2", CNC_Score_Record_Get(), cnc_score_record());
	}

	// Infantry anim + bar graphs.
	{
		reset_both();
		InfantryMan[0].anim = 0; InfantryMan[0].stage = 0; InfantryMan[0].delay = 0;
		InfantryMan[0].shapefile = MFCD::Retrieve("E1.SHP");
		InfantryMan[0].Class = &InfantryTypeClass::As_Reference(INFANTRY_E1);
		for (int mi = 1; mi < 10; mi++) InfantryMan[mi].anim = -1;
		cnc_score_set_infantry_man(0, 0, 0, 0, "E1.SHP");
		for (int mi = 1; mi < 10; mi++) cnc_score_set_infantry_man(mi, -1, 0, 0, 0);
		New_Infantry_Anim(0, DO_GUN_DEATH);
		cnc_score_new_infantry_anim(0, DO_GUN_DEATH);
		expect_int("inf delay gun cpp", InfantryMan[0].delay, 1);
		expect_int("inf delay gun rs", cnc_score_infantry_man(0, 2), 1);
		New_Infantry_Anim(0, DO_WALK);
		cnc_score_new_infantry_anim(0, DO_WALK);
		expect_int("inf delay walk cpp", InfantryMan[0].delay, 0x1234 & 15);
		expect_int("inf delay walk rs", cnc_score_infantry_man(0, 2), 0x1234 & 15);
		expect_int("inf anim cpp", InfantryMan[0].anim, DO_WALK);
		expect_int("inf anim rs", cnc_score_infantry_man(0, 0), DO_WALK);
		Draw_Bar_Graphs(5, 10, 3);
		cnc_score_draw_bar_graphs(5, 10, 3);
		Draw_InfantryMen();
		cnc_score_draw_infantry_men();
		compare_records("infantry", CNC_Score_Record_Get(), cnc_score_record());
	}

	// Cycle_Wait_Click with ControlQ latched: 22 keyboard clears, then exit.
	{
		reset_both();
		ControlQ = 1;
		cnc_score_set_control_q(1);
		Cycle_Wait_Click(true);
		cnc_score_cycle_wait_click(1);
		expect_int("cycle clears cpp", CNC_Score_Record_Get()->KeyboardClears, 22);
		expect_int("cycle clears rs", cnc_score_record()->KeyboardClears, 22);
		compare_records("cycle", CNC_Score_Record_Get(), cnc_score_record());
		ControlQ = 0;
		cnc_score_set_control_q(0);
	}

	// Call_Back_Delay is empty in RA (#if (0) body).
	{
		reset_both();
		Call_Back_Delay(30);
		cnc_score_call_back_delay(30);
		expect_int("cbd events cpp", CNC_Score_Record_Get()->TotalEvents, 0);
		expect_int("cbd events rs", cnc_score_record()->TotalEvents, 0);
		compare_records("cbd", CNC_Score_Record_Get(), cnc_score_record());
	}

	// Int_Print.
	{
		expect_true("int_print cpp", std::strcmp(Int_Print(-42), "-42") == 0);
		expect_true("int_print rs", std::strcmp(cnc_score_int_print(-42), "-42") == 0);
		expect_true("int_print0 cpp", std::strcmp(Int_Print(0), "0") == 0);
		expect_true("int_print0 rs", std::strcmp(cnc_score_int_print(0), "0") == 0);
	}

	std::printf("score_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
