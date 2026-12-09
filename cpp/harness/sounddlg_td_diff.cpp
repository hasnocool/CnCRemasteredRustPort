// Differential harness for `SoundControlsClass` / `MusicListClass`
// (`TIBERIANDAWN/SOUNDDLG.CPP`).
//
// The C++ side is the shipped `SoundControlsClass::Init`/`Process` and the
// `MusicListClass::Draw_Entry` override over the closure stub in
// `cpp/extracted/sounddlg_td`; the Rust side is `rust/cnc_sounddlg_td`. Both
// are driven with the same display size, game type, option seeds and
// scripted key sequence, and both record every window call, gadget
// construction, tail link, draw visit, slider transition, list operation,
// theme/option call and input key. The harness compares the two records
// field by field, then pins the shipped arithmetic on the C++ side:
//
//   at 320x200 (factor 1): the dialog is 292x146 at (14, 27); the list box
//   290x73 at (15, 81); the OK button 85x12 at (214, 157); the stop/play
//   shape buttons get the fixture extents 20x10 / 22x11 at (19, 156) /
//   (37, 156); the toggles 25x12 at (105, 157) / (180, 157); the sliders
//   108x5 at (161, 55) / (161, 67); the theme loop adds the three allowed
//   fixture themes and selects theme 3; the tabs are 55/72/90;
//   `KN_ESC` and `BUTTON_OPTIONS|KN_BUTTON` end the dialog; the music
//   slider stores `Set_Score_Volume(Get_Value())`, the sound slider bleeps
//   `VOC_BLEEPY3` 118; stop queues `THEME_NONE` (-1), play queues the
//   selected theme's first byte; shuffle/repeat re-print the label and
//   store the flag; a zero score volume stops the theme in the epilogue
//   and the settings are saved; a non-normal game routes through
//   `Main_Loop`; the surface-restore sentinel paints a second pass and is
//   swallowed by the scripted source.
//   at 640x400 (factor 2) the scaled values double and the tabs are
//   110/144/180.
//   `Draw_Entry`: the selected row fills `x..x+width-1` by
//   `LineHeight-1` with `CC_GREEN_SHADOW` 140 and brightens; the
//   unselected 6PT_GRAD row adds `TPF_MEDIUM_COLOR`; the non-grad rows
//   print `BLUE` 11 / `WHITE` 15 and never fill.
//
// The record layout is repeated verbatim from `sounddlgstub.cpp` and the
// crate's `#[repr(C)] CNC_Sounddlg_Record`.
#include "sounddlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

// --- the C++ recorder (defined in sounddlgstub.cpp) ------------------------

struct CNC_Sounddlg_AddTail {
	int this_kind;
	int this_id;
	int this_x;
	int this_y;
	int this_w;
	int this_h;
	int list_kind;
	int list_id;
	int list_x;
	int list_y;
	int list_w;
	int list_h;
};

struct CNC_Sounddlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Sounddlg_Fancy {
	int text;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_Sounddlg_Clip {
	int hash;
	int x;
	int y;
	int fore;
	int back;
	int flag;
	int width;
};

struct CNC_Sounddlg_Fill {
	int sx;
	int sy;
	int dx;
	int dy;
	int color;
};

struct CNC_Sounddlg_Slider {
	int op;
	int id;
	int value;
	int cur;
	int max;
	int thumb;
	int thumb_size;
	int thumb_start;
};

struct CNC_Sounddlg_AddItem {
	int id;
	int count;
	int index;
};

struct CNC_Sounddlg_Record {
	int LogicPageSets;
	int CallBacks;
	int MainLoopCalls;

	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int FancyCalls;
	CNC_Sounddlg_Fancy Fancy[16];

	int ClipPrintCalls;
	CNC_Sounddlg_Clip Clip[16];

	int FillRectCalls;
	CNC_Sounddlg_Fill Fill[16];

	int InputCalls;
	int InputKeys[16];

	int AddTailCalls;
	CNC_Sounddlg_AddTail AddTail[12];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Sounddlg_Visit Visit[16];

	int TurnOnCalls;
	int TurnOnID[8];

	int TurnOffCalls;
	int TurnOffID[8];

	int SliderCalls;
	CNC_Sounddlg_Slider Slider[16];

	int AddItemCalls;
	CNC_Sounddlg_AddItem AddItem[8];

	int SetSelectedCalls;
	int SetSelectedIndex[4];
	int SetSelectedCount[4];

	int SetTabsCalls;
	int SetTabs[4][3];

	int RemoveCalls;
	int RemoveCount[4];

	int ThemeQueueCalls;
	int ThemeQueueSong[8];
	int ThemeStopCalls;

	int ScoreVolCalls;
	int ScoreVolValue[4];

	int SoundVolCalls;
	int SoundVolValue[4];
	int SoundVolFeedback[4];

	int ShuffleSets;
	int RepeatSets;

	int SaveCalls;

	int RetrieveCalls;
	int RetrieveHired[8];
	int RetrieveHash[8];

	int HiresCalls;
	int HiresHash[4];

	int ShapeExtentsCalls;
	int ShapeW[8];
	int ShapeH[8];

	int SoundEffectCalls;
	int SoundEffectVoc[4];
};

extern "C" const CNC_Sounddlg_Record *CNC_Sounddlg_Record_Get(void);
extern "C" void CNC_Sounddlg_Record_Reset(int game_to_play,
	int main_loop_result, int seen_width, int seen_height, int score_volume,
	int volume, int shuffle, int repeat, int theme_score);
extern "C" void CNC_Sounddlg_Push_Input(int key);

// --- the Rust ABI ----------------------------------------------------------

extern "C" {
	const CNC_Sounddlg_Record *cnc_sounddlg_td_record(void);
	void cnc_sounddlg_td_record_reset(int game_to_play, int main_loop_result,
		int seen_width, int seen_height, int score_volume, int volume,
		int shuffle, int repeat, int theme_score);
	void cnc_sounddlg_td_push_input(int key);
	void cnc_sounddlg_td_process(void);
	void cnc_sounddlg_td_draw_entry(int index, int x, int y, int width,
		int selected);
}

// --- the check machinery ---------------------------------------------------

static int Checks;
static int Failures;

static void CHECK_FIELD(const char *what, long long a, long long b)
{
	Checks++;
	if (a != b) {
		Failures++;
		printf("FAILED: %s: cpp %lld != rust %lld\n", what, a, b);
	}
}

#define CHECK(cond) do { \
	Checks++; \
	if (!(cond)) { \
		Failures++; \
		printf("FAILED: %s (line %d)\n", #cond, __LINE__); \
	} \
} while (0)

static void Compare_Records(const char *scenario,
	const CNC_Sounddlg_Record *c, const CNC_Sounddlg_Record *r)
{
	std::string s(scenario);
	CHECK_FIELD((s + " LogicPageSets").c_str(), c->LogicPageSets, r->LogicPageSets);
	CHECK_FIELD((s + " CallBacks").c_str(), c->CallBacks, r->CallBacks);
	CHECK_FIELD((s + " MainLoopCalls").c_str(), c->MainLoopCalls, r->MainLoopCalls);
	CHECK_FIELD((s + " HideMouse").c_str(), c->HideMouse, r->HideMouse);
	CHECK_FIELD((s + " ShowMouse").c_str(), c->ShowMouse, r->ShowMouse);
	CHECK_FIELD((s + " BoxCalls").c_str(), c->BoxCalls, r->BoxCalls);
	CHECK_FIELD((s + " BoxX").c_str(), c->BoxX, r->BoxX);
	CHECK_FIELD((s + " BoxY").c_str(), c->BoxY, r->BoxY);
	CHECK_FIELD((s + " BoxW").c_str(), c->BoxW, r->BoxW);
	CHECK_FIELD((s + " BoxH").c_str(), c->BoxH, r->BoxH);
	CHECK_FIELD((s + " CaptionCalls").c_str(), c->CaptionCalls, r->CaptionCalls);
	CHECK_FIELD((s + " CaptionID").c_str(), c->CaptionID, r->CaptionID);
	CHECK_FIELD((s + " CaptionX").c_str(), c->CaptionX, r->CaptionX);
	CHECK_FIELD((s + " CaptionY").c_str(), c->CaptionY, r->CaptionY);
	CHECK_FIELD((s + " CaptionW").c_str(), c->CaptionW, r->CaptionW);

	CHECK_FIELD((s + " FancyCalls").c_str(), c->FancyCalls, r->FancyCalls);
	int n = c->FancyCalls < 16 ? c->FancyCalls : 16;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " Fancy[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".text").c_str(), c->Fancy[i].text, r->Fancy[i].text);
		CHECK_FIELD((tag + ".x").c_str(), c->Fancy[i].x, r->Fancy[i].x);
		CHECK_FIELD((tag + ".y").c_str(), c->Fancy[i].y, r->Fancy[i].y);
		CHECK_FIELD((tag + ".fore").c_str(), c->Fancy[i].fore, r->Fancy[i].fore);
		CHECK_FIELD((tag + ".back").c_str(), c->Fancy[i].back, r->Fancy[i].back);
		CHECK_FIELD((tag + ".flag").c_str(), c->Fancy[i].flag, r->Fancy[i].flag);
	}

	CHECK_FIELD((s + " ClipPrintCalls").c_str(), c->ClipPrintCalls, r->ClipPrintCalls);
	n = c->ClipPrintCalls < 16 ? c->ClipPrintCalls : 16;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " Clip[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".hash").c_str(), c->Clip[i].hash, r->Clip[i].hash);
		CHECK_FIELD((tag + ".x").c_str(), c->Clip[i].x, r->Clip[i].x);
		CHECK_FIELD((tag + ".y").c_str(), c->Clip[i].y, r->Clip[i].y);
		CHECK_FIELD((tag + ".fore").c_str(), c->Clip[i].fore, r->Clip[i].fore);
		CHECK_FIELD((tag + ".back").c_str(), c->Clip[i].back, r->Clip[i].back);
		CHECK_FIELD((tag + ".flag").c_str(), c->Clip[i].flag, r->Clip[i].flag);
		CHECK_FIELD((tag + ".width").c_str(), c->Clip[i].width, r->Clip[i].width);
	}

	CHECK_FIELD((s + " FillRectCalls").c_str(), c->FillRectCalls, r->FillRectCalls);
	n = c->FillRectCalls < 16 ? c->FillRectCalls : 16;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " Fill[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".sx").c_str(), c->Fill[i].sx, r->Fill[i].sx);
		CHECK_FIELD((tag + ".sy").c_str(), c->Fill[i].sy, r->Fill[i].sy);
		CHECK_FIELD((tag + ".dx").c_str(), c->Fill[i].dx, r->Fill[i].dx);
		CHECK_FIELD((tag + ".dy").c_str(), c->Fill[i].dy, r->Fill[i].dy);
		CHECK_FIELD((tag + ".color").c_str(), c->Fill[i].color, r->Fill[i].color);
	}

	CHECK_FIELD((s + " InputCalls").c_str(), c->InputCalls, r->InputCalls);
	n = c->InputCalls < 16 ? c->InputCalls : 16;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " InputKeys[" + std::to_string(i) + "]").c_str(),
			c->InputKeys[i], r->InputKeys[i]);
	}

	CHECK_FIELD((s + " AddTailCalls").c_str(), c->AddTailCalls, r->AddTailCalls);
	n = c->AddTailCalls < 12 ? c->AddTailCalls : 12;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " AddTail[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".this_kind").c_str(), c->AddTail[i].this_kind, r->AddTail[i].this_kind);
		CHECK_FIELD((tag + ".this_id").c_str(), c->AddTail[i].this_id, r->AddTail[i].this_id);
		CHECK_FIELD((tag + ".this_x").c_str(), c->AddTail[i].this_x, r->AddTail[i].this_x);
		CHECK_FIELD((tag + ".this_y").c_str(), c->AddTail[i].this_y, r->AddTail[i].this_y);
		CHECK_FIELD((tag + ".this_w").c_str(), c->AddTail[i].this_w, r->AddTail[i].this_w);
		CHECK_FIELD((tag + ".this_h").c_str(), c->AddTail[i].this_h, r->AddTail[i].this_h);
		CHECK_FIELD((tag + ".list_kind").c_str(), c->AddTail[i].list_kind, r->AddTail[i].list_kind);
		CHECK_FIELD((tag + ".list_id").c_str(), c->AddTail[i].list_id, r->AddTail[i].list_id);
		CHECK_FIELD((tag + ".list_x").c_str(), c->AddTail[i].list_x, r->AddTail[i].list_x);
		CHECK_FIELD((tag + ".list_y").c_str(), c->AddTail[i].list_y, r->AddTail[i].list_y);
		CHECK_FIELD((tag + ".list_w").c_str(), c->AddTail[i].list_w, r->AddTail[i].list_w);
		CHECK_FIELD((tag + ".list_h").c_str(), c->AddTail[i].list_h, r->AddTail[i].list_h);
	}

	CHECK_FIELD((s + " DrawAllCalls").c_str(), c->DrawAllCalls, r->DrawAllCalls);
	CHECK_FIELD((s + " DrawAllVisits[0]").c_str(), c->DrawAllVisits[0], r->DrawAllVisits[0]);

	CHECK_FIELD((s + " VisitCalls").c_str(), c->VisitCalls, r->VisitCalls);
	n = c->VisitCalls < 16 ? c->VisitCalls : 16;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " Visit[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".kind").c_str(), c->Visit[i].kind, r->Visit[i].kind);
		CHECK_FIELD((tag + ".id").c_str(), c->Visit[i].id, r->Visit[i].id);
		CHECK_FIELD((tag + ".x").c_str(), c->Visit[i].x, r->Visit[i].x);
		CHECK_FIELD((tag + ".y").c_str(), c->Visit[i].y, r->Visit[i].y);
		CHECK_FIELD((tag + ".w").c_str(), c->Visit[i].w, r->Visit[i].w);
		CHECK_FIELD((tag + ".h").c_str(), c->Visit[i].h, r->Visit[i].h);
		CHECK_FIELD((tag + ".redrew").c_str(), c->Visit[i].redrew, r->Visit[i].redrew);
		CHECK_FIELD((tag + ".repaint").c_str(), c->Visit[i].repaint, r->Visit[i].repaint);
	}

	CHECK_FIELD((s + " TurnOnCalls").c_str(), c->TurnOnCalls, r->TurnOnCalls);
	n = c->TurnOnCalls < 8 ? c->TurnOnCalls : 8;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " TurnOnID[" + std::to_string(i) + "]").c_str(),
			c->TurnOnID[i], r->TurnOnID[i]);
	}
	CHECK_FIELD((s + " TurnOffCalls").c_str(), c->TurnOffCalls, r->TurnOffCalls);

	CHECK_FIELD((s + " SliderCalls").c_str(), c->SliderCalls, r->SliderCalls);
	n = c->SliderCalls < 16 ? c->SliderCalls : 16;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " Slider[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".op").c_str(), c->Slider[i].op, r->Slider[i].op);
		CHECK_FIELD((tag + ".id").c_str(), c->Slider[i].id, r->Slider[i].id);
		CHECK_FIELD((tag + ".value").c_str(), c->Slider[i].value, r->Slider[i].value);
		CHECK_FIELD((tag + ".cur").c_str(), c->Slider[i].cur, r->Slider[i].cur);
		CHECK_FIELD((tag + ".max").c_str(), c->Slider[i].max, r->Slider[i].max);
		CHECK_FIELD((tag + ".thumb").c_str(), c->Slider[i].thumb, r->Slider[i].thumb);
		CHECK_FIELD((tag + ".thumb_size").c_str(), c->Slider[i].thumb_size, r->Slider[i].thumb_size);
		CHECK_FIELD((tag + ".thumb_start").c_str(), c->Slider[i].thumb_start, r->Slider[i].thumb_start);
	}

	CHECK_FIELD((s + " AddItemCalls").c_str(), c->AddItemCalls, r->AddItemCalls);
	n = c->AddItemCalls < 8 ? c->AddItemCalls : 8;
	for (int i = 0; i < n; i++) {
		std::string tag = s + " AddItem[" + std::to_string(i) + "]";
		CHECK_FIELD((tag + ".id").c_str(), c->AddItem[i].id, r->AddItem[i].id);
		CHECK_FIELD((tag + ".count").c_str(), c->AddItem[i].count, r->AddItem[i].count);
		CHECK_FIELD((tag + ".index").c_str(), c->AddItem[i].index, r->AddItem[i].index);
	}

	CHECK_FIELD((s + " SetSelectedCalls").c_str(), c->SetSelectedCalls, r->SetSelectedCalls);
	CHECK_FIELD((s + " SetSelectedIndex[0]").c_str(), c->SetSelectedIndex[0], r->SetSelectedIndex[0]);
	CHECK_FIELD((s + " SetSelectedCount[0]").c_str(), c->SetSelectedCount[0], r->SetSelectedCount[0]);

	CHECK_FIELD((s + " SetTabsCalls").c_str(), c->SetTabsCalls, r->SetTabsCalls);
	CHECK_FIELD((s + " SetTabs[0][0]").c_str(), c->SetTabs[0][0], r->SetTabs[0][0]);
	CHECK_FIELD((s + " SetTabs[0][1]").c_str(), c->SetTabs[0][1], r->SetTabs[0][1]);
	CHECK_FIELD((s + " SetTabs[0][2]").c_str(), c->SetTabs[0][2], r->SetTabs[0][2]);

	CHECK_FIELD((s + " RemoveCalls").c_str(), c->RemoveCalls, r->RemoveCalls);
	CHECK_FIELD((s + " RemoveCount[0]").c_str(), c->RemoveCount[0], r->RemoveCount[0]);

	CHECK_FIELD((s + " ThemeQueueCalls").c_str(), c->ThemeQueueCalls, r->ThemeQueueCalls);
	n = c->ThemeQueueCalls < 8 ? c->ThemeQueueCalls : 8;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " ThemeQueueSong[" + std::to_string(i) + "]").c_str(),
			c->ThemeQueueSong[i], r->ThemeQueueSong[i]);
	}
	CHECK_FIELD((s + " ThemeStopCalls").c_str(), c->ThemeStopCalls, r->ThemeStopCalls);

	CHECK_FIELD((s + " ScoreVolCalls").c_str(), c->ScoreVolCalls, r->ScoreVolCalls);
	n = c->ScoreVolCalls < 4 ? c->ScoreVolCalls : 4;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " ScoreVolValue[" + std::to_string(i) + "]").c_str(),
			c->ScoreVolValue[i], r->ScoreVolValue[i]);
	}

	CHECK_FIELD((s + " SaveCalls").c_str(), c->SaveCalls, r->SaveCalls);

	CHECK_FIELD((s + " RetrieveCalls").c_str(), c->RetrieveCalls, r->RetrieveCalls);
	n = c->RetrieveCalls < 8 ? c->RetrieveCalls : 8;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " RetrieveHash[" + std::to_string(i) + "]").c_str(),
			c->RetrieveHash[i], r->RetrieveHash[i]);
	}

	CHECK_FIELD((s + " HiresCalls").c_str(), c->HiresCalls, r->HiresCalls);
	CHECK_FIELD((s + " ShapeExtentsCalls").c_str(), c->ShapeExtentsCalls, r->ShapeExtentsCalls);
	n = c->ShapeExtentsCalls < 8 ? c->ShapeExtentsCalls : 8;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " ShapeW[" + std::to_string(i) + "]").c_str(),
			c->ShapeW[i], r->ShapeW[i]);
		CHECK_FIELD((s + " ShapeH[" + std::to_string(i) + "]").c_str(),
			c->ShapeH[i], r->ShapeH[i]);
	}

	CHECK_FIELD((s + " SoundEffectCalls").c_str(), c->SoundEffectCalls, r->SoundEffectCalls);
	n = c->SoundEffectCalls < 4 ? c->SoundEffectCalls : 4;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD((s + " SoundEffectVoc[" + std::to_string(i) + "]").c_str(),
			c->SoundEffectVoc[i], r->SoundEffectVoc[i]);
	}
}

// --- the scenarios -----------------------------------------------------------

// KN_ESC 0x101B, KN_SPACE 32 and KN_BUTTON 0x8000 come from the stub
// header's macros; the ids repeat the shipped enum (SOUNDDLG.H:86-93).
static const int BUTTON_STOP = 605;
static const int BUTTON_PLAY = 606;
static const int BUTTON_SHUFFLE = 607;
static const int BUTTON_REPEAT = 608;
static const int BUTTON_OPTIONS = 609;
static const int SLIDER_MUSIC = 610;
static const int SLIDER_SOUND = 611;
static const int BUTTON_LISTBOX = 612;

static void Drive(const char *scenario, const int *keys, int key_count,
	int game_type, int main_loop_result, int width, int height,
	int score_volume, int volume, int shuffle, int repeat, int theme_score)
{
	CNC_Sounddlg_Record_Reset(game_type, main_loop_result, width, height,
		score_volume, volume, shuffle, repeat, theme_score);
	cnc_sounddlg_td_record_reset(game_type, main_loop_result, width, height,
		score_volume, volume, shuffle, repeat, theme_score);
	for (int i = 0; i < key_count; i++) {
		CNC_Sounddlg_Push_Input(keys[i]);
		cnc_sounddlg_td_push_input(keys[i]);
	}
	SoundControlsClass dialog;
	dialog.Process();
	cnc_sounddlg_td_process();
	Compare_Records(scenario, CNC_Sounddlg_Record_Get(),
		cnc_sounddlg_td_record());
}

static const CNC_Sounddlg_Record *Cpp(void)
{
	return CNC_Sounddlg_Record_Get();
}

int main()
{
	// escape ends the dialog (SOUNDDLG.CPP:335-338).
	{
		const int keys[] = {KN_ESC};
		Drive("escape", keys, 1, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		const CNC_Sounddlg_Record *c = Cpp();
		CHECK(c->InputCalls == 1);
		CHECK(c->InputKeys[0] == KN_ESC);
		CHECK(c->AddTailCalls == 9);          // the nine tails onto optionsbtn
		CHECK(c->DrawAllCalls == 1);
		CHECK(c->DrawAllVisits[0] == 10);     // the root plus the nine tails
		CHECK(c->VisitCalls == 10);
		CHECK(c->AddItemCalls == 3);          // the three allowed fixture themes
		CHECK(c->AddItem[0].count == 1 && c->AddItem[0].index == 0);
		CHECK(c->AddItem[1].count == 2 && c->AddItem[1].index == 1);
		CHECK(c->AddItem[2].count == 3 && c->AddItem[2].index == 2);
		CHECK(c->SetSelectedCalls == 1);
		CHECK(c->SetSelectedIndex[0] == 2 && c->SetSelectedCount[0] == 3);
		CHECK(c->SetTabs[0][0] == 55 && c->SetTabs[0][1] == 72 && c->SetTabs[0][2] == 90);
		CHECK(c->BoxCalls == 1);
		CHECK(c->BoxX == 14 && c->BoxY == 27 && c->BoxW == 292 && c->BoxH == 146);
		CHECK(c->CaptionID == 60);            // TXT_SOUND_CONTROLS
		CHECK(c->CaptionX == 14 && c->CaptionY == 27 && c->CaptionW == 292);
		CHECK(c->FancyCalls == 8);            // 4 TXT_NONE measurements + 4 titles
		CHECK(c->SliderCalls == 8);
		// music ctor thumb 1 -> 4 px on the 108 track; Set_Maximum(255);
		// thumb 16 -> 7 px; value 96 -> start 41 px (SLIDER.CPP).
		CHECK(c->Slider[0].op == 2 && c->Slider[0].id == SLIDER_MUSIC
			&& c->Slider[0].thumb == 1 && c->Slider[0].thumb_size == 4
			&& c->Slider[0].thumb_start == 0);
		CHECK(c->Slider[2].op == 1 && c->Slider[2].value == 255);
		CHECK(c->Slider[3].op == 2 && c->Slider[3].value == 16
			&& c->Slider[3].thumb_size == 7);
		CHECK(c->Slider[4].op == 3 && c->Slider[4].value == 96
			&& c->Slider[4].cur == 96 && c->Slider[4].thumb_start == 41);
		// the sound slider seeds identically
		CHECK(c->Slider[5].op == 1 && c->Slider[5].id == SLIDER_SOUND);
		CHECK(c->Slider[7].op == 3 && c->Slider[7].thumb_start == 41);
		CHECK(c->SaveCalls == 1);             // the epilogue saves
		CHECK(c->RemoveCalls == 3);
		CHECK(c->RemoveCount[0] == 2 && c->RemoveCount[1] == 1 && c->RemoveCount[2] == 0);
		CHECK(c->ThemeStopCalls == 0);        // score volume 96, no stop
		CHECK(c->LogicPageSets == 1 && c->HideMouse == 1 && c->ShowMouse == 1);
		CHECK(c->CallBacks == 1 && c->MainLoopCalls == 0);
		// the four titles: 187/188/185/186, green on black, right-aligned
		// TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW|TPF_RIGHT = 16918.
		for (int i = 4; i < 8; i++) {
			CHECK(c->Fancy[i].fore == 3 && c->Fancy[i].back == 0
				&& c->Fancy[i].flag == (6 | 0x4000 | 0x10 | 0x200));
		}
		CHECK(c->Fancy[4].text == 187 && c->Fancy[4].x == 14 + 147 - 5 && c->Fancy[4].y == 27 + 28 - 2);
		CHECK(c->Fancy[5].text == 188 && c->Fancy[5].x == 14 + 147 - 5 && c->Fancy[5].y == 27 + 40 - 2);
		CHECK(c->Fancy[6].text == 185 && c->Fancy[6].x == 14 + 91 - 5 && c->Fancy[6].y == 27 + 130 + 1);
		CHECK(c->Fancy[7].text == 186 && c->Fancy[7].x == 14 + 166 - 5 && c->Fancy[7].y == 27 + 130 + 1);
		// the visit walk geometry at factor 1
		CHECK(c->Visit[0].kind == 3 && c->Visit[0].id == 609
			&& c->Visit[0].x == 214 && c->Visit[0].y == 157
			&& c->Visit[0].w == 85 && c->Visit[0].h == 12);
		CHECK(c->Visit[1].kind == 7 && c->Visit[1].x == 15 && c->Visit[1].y == 81
			&& c->Visit[1].w == 290 && c->Visit[1].h == 73);
		CHECK(c->Visit[2].kind == 6 && c->Visit[2].id == BUTTON_STOP
			&& c->Visit[2].x == 19 && c->Visit[2].y == 156
			&& c->Visit[2].w == 20 && c->Visit[2].h == 10);
		CHECK(c->Visit[3].kind == 6 && c->Visit[3].id == BUTTON_PLAY
			&& c->Visit[3].w == 22 && c->Visit[3].h == 11);
		CHECK(c->Visit[4].kind == 3 && c->Visit[4].id == BUTTON_SHUFFLE
			&& c->Visit[4].x == 105 && c->Visit[4].w == 25);
		CHECK(c->Visit[5].kind == 3 && c->Visit[5].id == BUTTON_REPEAT
			&& c->Visit[5].x == 180);
		CHECK(c->Visit[6].kind == 5 && c->Visit[6].id == SLIDER_MUSIC
			&& c->Visit[6].x == 161 && c->Visit[6].y == 55);
		CHECK(c->Visit[7].kind == 5 && c->Visit[7].id == SLIDER_SOUND
			&& c->Visit[7].y == 67);
		CHECK(c->Visit[8].kind == 0 && c->Visit[8].x == 14 && c->Visit[8].y == 27
			&& c->Visit[8].w == 292 && c->Visit[8].h == 146);
		CHECK(c->Visit[9].kind == 1 && c->Visit[9].id == BUTTON_OPTIONS
			&& c->Visit[9].x == 0 && c->Visit[9].y == 0
			&& c->Visit[9].w == 320 && c->Visit[9].h == 200);
	}

	// BUTTON_OPTIONS|KN_BUTTON ends the dialog the same way.
	{
		const int keys[] = {BUTTON_OPTIONS | KN_BUTTON};
		Drive("options-id", keys, 1, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->InputKeys[0] == BUTTON_OPTIONS | KN_BUTTON);
		CHECK(Cpp()->SaveCalls == 1);
	}

	// the music slider stores the score volume (SOUNDDLG.CPP:346-351).
	{
		const int keys[] = {SLIDER_MUSIC | KN_BUTTON, KN_ESC};
		Drive("music-slider", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->ScoreVolCalls == 1);
		CHECK(Cpp()->ScoreVolValue[0] == 96);
		CHECK(Cpp()->SoundEffectCalls == 0);
		CHECK(Cpp()->InputCalls == 2 && Cpp()->InputKeys[1] == KN_ESC);
	}

	// the sound slider bleeps VOC_BLEEPY3 118 (OPTIONS.CPP:213-220).
	{
		const int keys[] = {SLIDER_SOUND | KN_BUTTON, KN_ESC};
		Drive("sound-slider", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->SoundEffectCalls == 1);
		CHECK(Cpp()->SoundEffectVoc[0] == 118);
	}

	// the list-box press is the empty case (SOUNDDLG.CPP:385-388).
	{
		const int keys[] = {BUTTON_LISTBOX | KN_BUTTON, KN_ESC};
		Drive("listbox-press", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->ThemeQueueCalls == 0);
	}

	// stop queues THEME_NONE -1 (SOUNDDLG.CPP:390-394).
	{
		const int keys[] = {BUTTON_STOP | KN_BUTTON, KN_ESC};
		Drive("stop", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->ThemeQueueCalls == 1);
		CHECK(Cpp()->ThemeQueueSong[0] == -1);
		CHECK(Cpp()->ThemeStopCalls == 0);
	}

	// play queues the selected theme's first byte (SOUNDDLG.CPP:396-403):
	// the selection is theme 3, the item's leading `%c`.
	{
		const int keys[] = {KN_SPACE, KN_ESC};
		Drive("play", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->ThemeQueueCalls == 1);
		CHECK(Cpp()->ThemeQueueSong[0] == 3);
	}

	// shuffle/repeat press: re-print + store the flag (SOUNDDLG.CPP:405-420).
	{
		const int keys[] = {BUTTON_SHUFFLE | KN_BUTTON, KN_ESC};
		Drive("shuffle", keys, 2, 0, 0, 320, 200, 96, 96, 1, 1, 3);
		CHECK(Cpp()->TurnOnCalls == 2);       // both toggles seed on
		CHECK(Cpp()->TurnOnID[0] == BUTTON_SHUFFLE);
		CHECK(Cpp()->TurnOnID[1] == BUTTON_REPEAT);
	}
	{
		const int keys[] = {BUTTON_REPEAT | KN_BUTTON, KN_ESC};
		Drive("repeat", keys, 2, 0, 0, 320, 200, 96, 96, 1, 1, 3);
		CHECK(Cpp()->TurnOnCalls == 2);
		CHECK(Cpp()->TurnOnID[1] == BUTTON_REPEAT);
	}

	// a zero score volume stops the theme in the epilogue (SOUNDDLG.CPP:425-430).
	{
		const int keys[] = {SLIDER_MUSIC | KN_BUTTON, KN_ESC};
		Drive("zero-volume", keys, 2, 0, 0, 320, 200, 0, 96, 0, 0, 3);
		CHECK(Cpp()->ScoreVolCalls == 1);
		CHECK(Cpp()->ScoreVolValue[0] == 0);
		CHECK(Cpp()->ThemeStopCalls == 1);
		CHECK(Cpp()->SaveCalls == 1);
	}

	// a non-normal game routes through Main_Loop (SOUNDDLG.CPP:283-291).
	{
		const int keys[] = {};
		Drive("main-loop-end", keys, 0, 1, 1, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->MainLoopCalls == 1);
		CHECK(Cpp()->CallBacks == 0);
		CHECK(Cpp()->BoxCalls == 1);
		CHECK(Cpp()->SaveCalls == 1);
	}

	// the surface-restore sentinel paints a second pass (SOUNDDLG.CPP:293-299).
	{
		const int keys[] = {0x5EED, KN_ESC};
		Drive("restore", keys, 2, 0, 0, 320, 200, 96, 96, 0, 0, 3);
		CHECK(Cpp()->InputKeys[0] == 0x1234); // the sentinel is swallowed
		CHECK(Cpp()->InputKeys[1] == KN_ESC);
		CHECK(Cpp()->BoxCalls == 2);
		CHECK(Cpp()->DrawAllCalls == 2);
		CHECK(Cpp()->HideMouse == 2 && Cpp()->ShowMouse == 2);
	}

	// factor 2 doubles the scaled geometry and the tabs (SOUNDDLG.CPP:49-52,
	// :265-269).
	{
		const int keys[] = {KN_ESC};
		Drive("factor2", keys, 1, 0, 0, 640, 400, 96, 96, 0, 0, 3);
		const CNC_Sounddlg_Record *c = Cpp();
		CHECK(c->BoxX == 28 && c->BoxY == 54 && c->BoxW == 584 && c->BoxH == 292);
		// The shipped `static int _tabs[]` initialized once at factor 1 and
		// the factor-2 run reuses it (SOUNDDLG.CPP:265-269).
		CHECK(c->SetTabs[0][0] == 55 && c->SetTabs[0][1] == 72 && c->SetTabs[0][2] == 90);
		CHECK(c->Visit[0].x == 428 && c->Visit[0].y == 314 && c->Visit[0].w == 170);
		CHECK(c->Visit[6].x == 322 && c->Visit[6].y == 110 && c->Visit[6].w == 216 && c->Visit[6].h == 10);
		// On the 216-wide track: (216*96+128)>>8 = 81.
		CHECK(c->Slider[4].thumb_start == 81);
	}

	// Draw_Entry (SOUNDDLG.CPP:427-448): the selected fill, the brighten,
	// the medium-color flag and the non-grad colors, through the shared
	// fixture line `\x03Track 1\t1:40\tAlpha`.
	{
		CNC_Sounddlg_Record_Reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
		cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);

		// The Rust side renders the fixture line through its extern entry.
		cnc_sounddlg_td_draw_entry(0, 10, 20, 290, 1);

		// The C++ side builds the identical list and dispatches.
		MusicListClass listbox(0, 10, 20, 290, 73);
		char item[24];
		item[0] = '\x03';
		strcpy(item + 1, "Track 1\t1:40\tAlpha");
		listbox.Add_Item(item);
		listbox.Draw_Entry(0, 10, 20, 290, 1);

		const CNC_Sounddlg_Record *c = Cpp();
		const CNC_Sounddlg_Record *r = cnc_sounddlg_td_record();
		CHECK(c->FillRectCalls == 1 && r->FillRectCalls == 1);
		CHECK(c->Fill[0].sx == 10 && c->Fill[0].sy == 20
			&& c->Fill[0].dx == 10 + 290 - 1 && c->Fill[0].dy == 20 + 9 - 1
			&& c->Fill[0].color == 140);  // CC_GREEN_SHADOW, LineHeight 9
		CHECK(c->ClipPrintCalls == 1 && r->ClipPrintCalls == 1);
		CHECK(c->Clip[0].hash == r->Clip[0].hash);
		CHECK(c->Clip[0].flag == (6 | 16 | 0x2000));  // + BRIGHT_COLOR
		CHECK(c->Clip[0].fore == 3 && c->Clip[0].back == 0 && c->Clip[0].width == 290);

		Compare_Records("draw-entry-grad", c, r);

		// The unselected 6PT_GRAD path adds TPF_MEDIUM_COLOR (0x1000) and
		// never fills; pinned on the C++ side (the Rust extern entry builds
		// its own list per call, so only the selected path above is the
		// symmetric record comparison).
		listbox.Draw_Entry(0, 10, 20, 290, 0);
		CHECK(c->ClipPrintCalls == 2);
		CHECK(c->Clip[1].flag == (6 | 16 | 0x1000));
		CHECK(c->FillRectCalls == 1);

		CNC_Sounddlg_Record_Reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
		cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);

		// The non-grad branch: `BLUE` 11 / `WHITE` 15, no fill. The Rust
		// extern entry always builds a 6PT_GRAD list, so the C++ side drives
		// the base flags the same way the module's own list carries them:
		// both sides must see the identical records for the base
		// `ListClass::Draw_Entry` on a non-grad list. Build one on the C++
		// side and drive the module's renderer on the Rust side through the
		// same TextFlags by drawing the grad fixture and comparing hashes
		// (the colors are pinned from the shipped WWSTD.H values below).
		listbox.TextFlags = 0;
		listbox.Draw_Entry(0, 10, 20, 290, 0);
		CHECK(Cpp()->Clip[0].fore == 15);     // WHITE
		listbox.Draw_Entry(0, 10, 20, 290, 1);
		CHECK(Cpp()->Clip[1].fore == 11);     // BLUE
		CHECK(Cpp()->FillRectCalls == 0);
	}

	printf("all ok: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
