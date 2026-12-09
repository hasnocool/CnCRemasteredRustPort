// Differential harness for the Tiberian Dawn `MouseClass`.
//
// The C++ side is the shipped `MOUSE.CPP` over the closure stub; the Rust side
// is `rust/cnc_mouse_td`. Both are driven with the same inputs, and both record
// what they asked the display/load layer to do. Every recorded value is checked
// against the shipped arithmetic and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/mouse_td/mousestub.cpp`; the Rust recorder layout is
// `#[repr(C)] DisplayRecord` in that crate.
//
// The shipped `startup` flag inside `Override_Mouse_Shape` is a function-local
// static and cannot be reset from either side, so the cases run in one fixed
// order: the first case pins the first-call behaviour, and every later case
// loads `MOUSE.SHP` through `One_Time` first, as the game does.

#define private public
#include "mouse.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

// --- the C++ recorders (defined in mousestub.cpp) -------------------------

struct CNC_Mouse_DisplayRecord {
	int ExtractCalls;
	int ExtractShape[8];
	int ExtractNull[8];

	int CursorCalls;
	int CursorX[8];
	int CursorY[8];
	long long CursorPtr[8];

	int LoadCalls;
	int LoadAvailable;
	char LoadName[16];

	int MixCalls;
	int MixNull;
	char MixName[16];
};

struct CNC_Mouse_BaseRecord {
	int AICalls;
	unsigned AIInput[8];
	int AIX[8];
	int AIY[8];

	int OneTimeCalls;
	int InitClearCalls;
};

extern "C" const CNC_Mouse_DisplayRecord *CNC_Mouse_Display_Record_Get(void);
extern "C" const CNC_Mouse_BaseRecord *CNC_Mouse_Base_Record_Get(void);
extern "C" void CNC_Mouse_Display_Record_Reset(void);
extern "C" void CNC_Mouse_Base_Record_Reset(void);

extern long CNC_Mouse_Ticks;
extern int CNC_Mouse_FileAvailable;
extern int CNC_Mouse_LoadNull;
extern int CNC_Mouse_MixNull;

// --- the Rust recorder (`DisplayRecord` / `BaseRecord`) -------------------

struct RustDisplayRecord {
	int32_t ExtractCalls;
	int32_t ExtractShape[8];
	int32_t ExtractNull[8];

	int32_t CursorCalls;
	int32_t CursorX[8];
	int32_t CursorY[8];
	int64_t CursorPtr[8];

	int32_t LoadCalls;
	int32_t LoadAvailable;
	uint8_t LoadName[16];

	int32_t MixCalls;
	int32_t MixNull;
	uint8_t MixName[16];
};

struct RustBaseRecord {
	int32_t AICalls;
	uint32_t AIInput[8];
	int32_t AIX[8];
	int32_t AIY[8];

	int32_t OneTimeCalls;
	int32_t InitClearCalls;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_mouse_td_create(void);
void cnc_mouse_td_destroy(void *mouse);
void cnc_mouse_td_one_time(void *mouse);
void cnc_mouse_td_init_clear(void *mouse);
uint32_t cnc_mouse_td_ai(void *mouse, uint32_t input, int x, int y);
int cnc_mouse_td_override_mouse_shape(void *mouse, int shape, int small);
void cnc_mouse_td_revert_mouse_shape(void *mouse);
void cnc_mouse_td_mouse_small(void *mouse, int small);
void cnc_mouse_td_set_default_mouse(void *mouse, int shape, int small);
int cnc_mouse_td_get_mouse_shape(void *mouse);
int cnc_mouse_td_current_shape(void *mouse);
int cnc_mouse_td_normal_shape(void *mouse);
int cnc_mouse_td_is_small(void *mouse);
int cnc_mouse_td_frame(void *mouse);
void cnc_mouse_td_set_ticks(int64_t value);
void cnc_mouse_td_set_file_available(int value);
void cnc_mouse_td_set_load_null(int value);
void cnc_mouse_td_set_mix_null(int value);
void cnc_mouse_td_display_reset(void);
void cnc_mouse_td_base_reset(void);
const RustDisplayRecord *cnc_mouse_td_display_record(void);
const RustBaseRecord *cnc_mouse_td_base_record(void);
void cnc_mouse_td_reset_timer(void);
void cnc_mouse_td_reset_shapes(void);
int cnc_mouse_td_control_start_frame(int index);
int cnc_mouse_td_control_frame_count(int index);
int cnc_mouse_td_control_frame_rate(int index);
int cnc_mouse_td_control_small_frame(int index);
int cnc_mouse_td_control_x(int index);
int cnc_mouse_td_control_y(int index);
int cnc_mouse_td_shapes_is_null(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

// --- the paired objects ---------------------------------------------------

struct Pair {
	alignas(MouseClass) unsigned char Storage[sizeof(MouseClass) + 16];
	MouseClass *Cpp;
	void *Rust;

	Pair()
	{
		// The shipped game object has static storage, so its constructor does
		// not zero everything it should; the Rust wrapper zeroes to match.
		std::memset(Storage, 0, sizeof(Storage));
		Cpp = new (Storage) MouseClass();
		Rust = cnc_mouse_td_create();
	}

	~Pair()
	{
		cnc_mouse_td_destroy(Rust);
		// `MouseClass` has no destructor of its own; the storage is local.
	}

	Pair(Pair const &) = delete;
	Pair &operator=(Pair const &) = delete;
};

void set_ticks(long value)
{
	CNC_Mouse_Ticks = value;
	cnc_mouse_td_set_ticks((int64_t)value);
}

void set_file_available(bool value)
{
	CNC_Mouse_FileAvailable = value ? 1 : 0;
	cnc_mouse_td_set_file_available(value ? 1 : 0);
}

void set_load_null(bool value)
{
	CNC_Mouse_LoadNull = value ? 1 : 0;
	cnc_mouse_td_set_load_null(value ? 1 : 0);
}

void set_mix_null(bool value)
{
	CNC_Mouse_MixNull = value ? 1 : 0;
	cnc_mouse_td_set_mix_null(value ? 1 : 0);
}

// The animation timer and the loaded-shapes pointer are process-global; the
// harness resets both before each case. `startup` is the one static it cannot
// reset, which is why the case order is fixed.
void reset_timer_and_shapes()
{
	MouseClass::Timer = CountDownTimerClass();
	MouseClass::MouseShapes = 0;
	cnc_mouse_td_reset_timer();
	cnc_mouse_td_reset_shapes();
}

// --- comparison -----------------------------------------------------------

void compare_state(Pair &p)
{
	check_eq((int)p.Cpp->CurrentMouseShape,
		cnc_mouse_td_current_shape(p.Rust), "CurrentMouseShape agrees");
	check_eq((int)p.Cpp->NormalMouseShape,
		cnc_mouse_td_normal_shape(p.Rust), "NormalMouseShape agrees");
	check_eq(p.Cpp->IsSmall ? 1 : 0,
		cnc_mouse_td_is_small(p.Rust), "IsSmall agrees");
	check_eq(p.Cpp->Frame, cnc_mouse_td_frame(p.Rust), "Frame agrees");
	check_eq((int)p.Cpp->Get_Mouse_Shape(),
		cnc_mouse_td_get_mouse_shape(p.Rust), "Get_Mouse_Shape agrees");
}

void compare_display(void)
{
	const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
	const RustDisplayRecord *r = cnc_mouse_td_display_record();

	check_eq(c->ExtractCalls, r->ExtractCalls, "Extract_Shape calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(c->ExtractShape[i], r->ExtractShape[i], "Extract_Shape shape agrees");
		check_eq(c->ExtractNull[i], r->ExtractNull[i], "Extract_Shape buffer nullness agrees");
	}

	check_eq(c->CursorCalls, r->CursorCalls, "Set_Mouse_Cursor calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(c->CursorX[i], r->CursorX[i], "cursor hotspot x agrees");
		check_eq(c->CursorY[i], r->CursorY[i], "cursor hotspot y agrees");
		check_eq((int)(c->CursorPtr[i] != 0), (int)(r->CursorPtr[i] != 0),
			"cursor pointer nullness agrees");
	}

	check_eq(c->LoadCalls, r->LoadCalls, "Load_Alloc_Data calls agree");
	check_eq(c->LoadAvailable, r->LoadAvailable, "Load_Alloc_Data availability agrees");
	for (int i = 0; i < 16; i++) {
		check_eq(c->LoadName[i], (int)r->LoadName[i], "load file name agrees");
	}

	check_eq(c->MixCalls, r->MixCalls, "MixFileClass::Retrieve calls agree");
	check_eq(c->MixNull, r->MixNull, "mix lookup nullness agrees");
	for (int i = 0; i < 16; i++) {
		check_eq(c->MixName[i], (int)r->MixName[i], "mix file name agrees");
	}
}

void compare_base(void)
{
	const CNC_Mouse_BaseRecord *c = CNC_Mouse_Base_Record_Get();
	const RustBaseRecord *r = cnc_mouse_td_base_record();

	check_eq(c->AICalls, r->AICalls, "base AI calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq((int)c->AIInput[i], (int)r->AIInput[i], "base AI input agrees");
		check_eq(c->AIX[i], r->AIX[i], "base AI x agrees");
		check_eq(c->AIY[i], r->AIY[i], "base AI y agrees");
	}
	check_eq(c->OneTimeCalls, r->OneTimeCalls, "base One_Time calls agree");
	check_eq(c->InitClearCalls, r->InitClearCalls, "base Init_Clear calls agree");
}

void compare_shapes_null(Pair &p)
{
	(void)p;
	check_eq(MouseClass::MouseShapes == 0 ? 1 : 0,
		cnc_mouse_td_shapes_is_null(), "MouseShapes nullness agrees");
}

void reset_records()
{
	CNC_Mouse_Display_Record_Reset();
	CNC_Mouse_Base_Record_Reset();
	cnc_mouse_td_display_reset();
	cnc_mouse_td_base_reset();
}

// `prepare` puts the process-global statics in a known state, then makes the
// pair. `startup` is left alone (see the header comment).
void prepare(bool file_available, bool load_null, bool mix_null)
{
	reset_records();
	set_ticks(0);
	set_file_available(file_available);
	set_load_null(load_null);
	set_mix_null(mix_null);
	reset_timer_and_shapes();
}

} // namespace

int main(void)
{
	std::printf("==> the shipped MouseControl table\n");
	{
		case_index++;
		check_eq(34, (int)(sizeof(MouseClass::MouseControl) /
			sizeof(MouseClass::MouseControl[0])), "MOUSE_COUNT is 34");

		// The four entries the crate and patch pin, read off the shipped table.
		const int pinned[4][6] = {
			{0, 1, 0, 86, 0, 0},		// MOUSE_NORMAL
			{119, 3, 4, 148, 15, 12},	// MOUSE_ENTER
			{53, 9, 4, -1, 15, 12},		// MOUSE_DEPLOY
			{153, 1, 0, 152, 15, 12},	// MOUSE_AREA_GUARD
		};
		const int indices[4] = {0, 19, 20, 33};
		for (int k = 0; k < 4; k++) {
			const MouseClass::MouseStruct *e = &MouseClass::MouseControl[indices[k]];
			check_eq(pinned[k][0], e->StartFrame, "pinned StartFrame");
			check_eq(pinned[k][1], e->FrameCount, "pinned FrameCount");
			check_eq(pinned[k][2], e->FrameRate, "pinned FrameRate");
			check_eq(pinned[k][3], e->SmallFrame, "pinned SmallFrame");
			check_eq(pinned[k][4], e->X, "pinned hotspot X");
			check_eq(pinned[k][5], e->Y, "pinned hotspot Y");
		}

		for (int i = 0; i < 34; i++) {
			const MouseClass::MouseStruct *e = &MouseClass::MouseControl[i];
			check_eq(e->StartFrame, cnc_mouse_td_control_start_frame(i),
				"table StartFrame agrees");
			check_eq(e->FrameCount, cnc_mouse_td_control_frame_count(i),
				"table FrameCount agrees");
			check_eq(e->FrameRate, cnc_mouse_td_control_frame_rate(i),
				"table FrameRate agrees");
			check_eq(e->SmallFrame, cnc_mouse_td_control_small_frame(i),
				"table SmallFrame agrees");
			check_eq(e->X, cnc_mouse_td_control_x(i), "table hotspot X agrees");
			check_eq(e->Y, cnc_mouse_td_control_y(i), "table hotspot Y agrees");
		}
	}

	std::printf("==> the shipped constructor\n");
	{
		case_index++;
		prepare(false, false, false);
		Pair p;
		check_eq(0, (int)p.Cpp->CurrentMouseShape, "C++ starts at MOUSE_NORMAL");
		check_eq(0, (int)p.Cpp->NormalMouseShape, "C++ normal is MOUSE_NORMAL");
		check_eq(0, p.Cpp->Frame, "C++ frame is zero");
		check_eq(0, p.Cpp->IsSmall ? 1 : 0, "C++ starts large");
		compare_state(p);
		compare_display();
		compare_base();
	}

	std::printf("==> the first override always succeeds\n");
	{
		case_index++;
		prepare(false, false, false);
		Pair p;
		check_eq(1, (int)p.Cpp->Override_Mouse_Shape(MOUSE_ENTER, false),
			"C++ first override renders");
		check_eq(1, cnc_mouse_td_override_mouse_shape(p.Rust, 19, 0),
			"Rust first override renders");
		compare_state(p);
		compare_display();

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(1, c->ExtractCalls, "one Extract_Shape");
		check_eq(119, c->ExtractShape[0], "StartFrame + Frame/4 with Frame 0");
		check_eq(1, c->ExtractNull[0], "the shapes pointer is still null");
		check_eq(1, c->CursorCalls, "one Set_Mouse_Cursor");
		check_eq(15, c->CursorX[0], "MOUSE_ENTER hotspot x");
		check_eq(12, c->CursorY[0], "MOUSE_ENTER hotspot y");

		// startup is true and MouseShapes is null: no later change.
		check_eq(0, (int)p.Cpp->Override_Mouse_Shape(MOUSE_ENTER, false),
			"C++ refuses the same shape");
		check_eq(0, cnc_mouse_td_override_mouse_shape(p.Rust, 19, 0),
			"Rust refuses the same shape");
		check_eq(0, (int)p.Cpp->Override_Mouse_Shape(MOUSE_DEPLOY, true),
			"C++ refuses a different shape with no shapes");
		check_eq(0, cnc_mouse_td_override_mouse_shape(p.Rust, 20, 1),
			"Rust refuses a different shape with no shapes");
		compare_state(p);
		compare_display();

		check_eq(0, p.Cpp->IsSmall ? 1 : 0, "MOUSE_DEPLOY forces small off");
	}

	std::printf("==> One_Time prefers the current-directory file\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		compare_base();
		compare_display();
		compare_shapes_null(p);

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(1, c->LoadCalls, "one Load_Alloc_Data");
		check_eq(1, c->LoadAvailable, "the file was available");
		check_eq(0, c->MixCalls, "no mix lookup");
		check_eq(0, std::strcmp(c->LoadName, "MOUSE.SHP"), "the load name is MOUSE.SHP");
		check_eq(0, p.Cpp->MouseShapes == 0 ? 1 : 0, "C++ loaded shapes");
		check_eq(0, cnc_mouse_td_shapes_is_null(), "Rust loaded shapes");

		// The same shape is not a change, even with shapes loaded.
		check_eq(0, (int)p.Cpp->Override_Mouse_Shape(MOUSE_NORMAL, false),
			"C++ same shape is refused");
		check_eq(0, cnc_mouse_td_override_mouse_shape(p.Rust, 0, 0),
			"Rust same shape is refused");

		check_eq(1, (int)p.Cpp->Override_Mouse_Shape(MOUSE_ENTER, false),
			"C++ changed shape renders");
		check_eq(1, cnc_mouse_td_override_mouse_shape(p.Rust, 19, 0),
			"Rust changed shape renders");
		compare_state(p);
		compare_display();
	}

	std::printf("==> One_Time falls back to the mix file\n");
	{
		case_index++;
		prepare(false, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		compare_base();
		compare_display();

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(0, c->LoadCalls, "no current-directory load");
		check_eq(1, c->MixCalls, "one mix lookup");
		check_eq(0, std::strcmp(c->MixName, "MOUSE.SHP"), "the mix name is MOUSE.SHP");
		check_eq(0, p.Cpp->MouseShapes == 0 ? 1 : 0, "C++ mix shapes");
		check_eq(0, cnc_mouse_td_shapes_is_null(), "Rust mix shapes");
	}

	std::printf("==> a failed load leaves the shapes null\n");
	{
		case_index++;
		prepare(true, true, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(1, p.Cpp->MouseShapes == 0 ? 1 : 0, "C++ load failed");
		check_eq(1, cnc_mouse_td_shapes_is_null(), "Rust load failed");
		compare_display();
	}
	{
		case_index++;
		prepare(false, false, true);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(1, p.Cpp->MouseShapes == 0 ? 1 : 0, "C++ mix failed");
		check_eq(1, cnc_mouse_td_shapes_is_null(), "Rust mix failed");
		compare_display();
	}

	std::printf("==> Mouse_Small and its normal fallback\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(1, (int)p.Cpp->Override_Mouse_Shape(MOUSE_ENTER, false), "C++ ENTER");
		check_eq(1, cnc_mouse_td_override_mouse_shape(p.Rust, 19, 0), "Rust ENTER");
		reset_records();

		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		compare_state(p);
		compare_display();
		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(1, c->CursorCalls, "one small-pointer draw");
		check_eq(148, c->ExtractShape[0], "SmallFrame + Frame/4");
		check_eq(15, c->CursorX[0], "the small pointer keeps the hotspot");
		check_eq(12, c->CursorY[0], "the small pointer keeps the hotspot");

		// The flag already matched: no second call.
		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		check_eq(1, CNC_Mouse_Display_Record_Get()->CursorCalls,
			"the matching flag is a no-op");
		compare_display();

		p.Cpp->Mouse_Small(false);
		cnc_mouse_td_mouse_small(p.Rust, 0);
		compare_state(p);
		compare_display();
		check_eq(2, CNC_Mouse_Display_Record_Get()->CursorCalls, "one large-pointer draw");
		check_eq(119, CNC_Mouse_Display_Record_Get()->ExtractShape[1],
			"StartFrame + Frame/4");
	}

	std::printf("==> MOUSE_NORMAL has the small frame 86 at (0,0)\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(0, (int)p.Cpp->Override_Mouse_Shape(MOUSE_NORMAL, false),
			"C++ same shape is refused");
		check_eq(0, cnc_mouse_td_override_mouse_shape(p.Rust, 0, 0),
			"Rust same shape is refused");
		reset_records();

		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		compare_state(p);
		compare_display();
		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(86, c->ExtractShape[0], "MOUSE_NORMAL's small frame");
		check_eq(0, c->CursorX[0], "MOUSE_NORMAL hotspot x");
		check_eq(0, c->CursorY[0], "MOUSE_NORMAL hotspot y");

		p.Cpp->Mouse_Small(false);
		cnc_mouse_td_mouse_small(p.Rust, 0);
		compare_display();
		check_eq(0, CNC_Mouse_Display_Record_Get()->ExtractShape[1],
			"MOUSE_NORMAL's start frame");
	}

	std::printf("==> AI uses StartFrame + Frame, Mouse_Small uses Frame/4\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(1, (int)p.Cpp->Override_Mouse_Shape(MOUSE_CAN_ATTACK, false),
			"C++ MOUSE_CAN_ATTACK");
		check_eq(1, cnc_mouse_td_override_mouse_shape(p.Rust, 22, 0),
			"Rust MOUSE_CAN_ATTACK");
		reset_records();

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		for (int step = 1; step <= 5; step++) {
			set_ticks(step * 4);
			KeyNumType key = (KeyNumType)0x42;
			p.Cpp->AI(key, 5, 6);
			check_eq(0x42, (int)key, "C++ AI forwards the key unchanged");
			check_eq(0x42, (int)cnc_mouse_td_ai(p.Rust, 0x42, 5, 6),
				"Rust AI forwards the key unchanged");
			check_eq(step, p.Cpp->Frame, "C++ frame advances");
			check_eq(step, cnc_mouse_td_frame(p.Rust), "Rust frame advances");
			check_eq(18 + step, c->ExtractShape[step - 1],
				"AI uses StartFrame + Frame, not Frame/4");
			check_eq(15, c->CursorX[step - 1], "MOUSE_CAN_ATTACK hotspot x");
			check_eq(12, c->CursorY[step - 1], "MOUSE_CAN_ATTACK hotspot y");
		}
		compare_state(p);
		compare_display();
		compare_base();

		// Frame is 5 now. Mouse_Small uses Frame/4, so the large pointer is
		// frame 18 + 1, not the frame 23 the AI just drew.
		reset_records();
		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		compare_state(p);
		compare_display();
		c = CNC_Mouse_Display_Record_Get();
		// MOUSE_CAN_ATTACK does have a small frame (140); with Frame 5 that is
		// 140 + Frame/4 = 141, which is the shipped SmallFrame + Frame/4 path.
		check_eq(140 + 5 / 4, c->ExtractShape[0],
			"the small frame is SmallFrame + Frame/4");

		p.Cpp->Mouse_Small(false);
		cnc_mouse_td_mouse_small(p.Rust, 0);
		compare_display();
		check_eq(18 + 5 / 4, CNC_Mouse_Display_Record_Get()->ExtractShape[1],
			"Mouse_Small uses StartFrame + Frame/4");
	}

	std::printf("==> AI skips the pointer for a small entry with no small frame\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(1, (int)p.Cpp->Override_Mouse_Shape(MOUSE_DEPLOY, false),
			"C++ MOUSE_DEPLOY");
		check_eq(1, cnc_mouse_td_override_mouse_shape(p.Rust, 20, 0),
			"Rust MOUSE_DEPLOY");
		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		check_eq(1, p.Cpp->IsSmall ? 1 : 0, "C++ is small");
		check_eq(1, cnc_mouse_td_is_small(p.Rust), "Rust is small");
		reset_records();

		set_ticks(4);
		KeyNumType key = (KeyNumType)1;
		p.Cpp->AI(key, 2, 3);
		check_eq(1, (int)cnc_mouse_td_ai(p.Rust, 1, 2, 3), "Rust key unchanged");
		check_eq(1, (int)key, "C++ key unchanged");
		check_eq(1, p.Cpp->Frame, "C++ frame still advances");
		check_eq(1, cnc_mouse_td_frame(p.Rust), "Rust frame still advances");

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(0, c->ExtractCalls, "no shape fetched without a small frame");
		check_eq(0, c->CursorCalls, "no cursor set without a small frame");
		check_eq(1, CNC_Mouse_Base_Record_Get()->AICalls, "the base AI still runs");
		compare_state(p);
		compare_display();
		compare_base();
	}

	std::printf("==> a zero FrameRate does not animate or touch the timer\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		check_eq(0, (int)p.Cpp->Override_Mouse_Shape(MOUSE_NORMAL, false),
			"C++ same shape is refused");
		check_eq(0, cnc_mouse_td_override_mouse_shape(p.Rust, 0, 0),
			"Rust same shape is refused");
		reset_records();

		set_ticks(100);
		KeyNumType key = (KeyNumType)7;
		p.Cpp->AI(key, 8, 9);
		check_eq(7, (int)cnc_mouse_td_ai(p.Rust, 7, 8, 9), "Rust key unchanged");
		check_eq(0, p.Cpp->Frame, "C++ frame does not advance");
		check_eq(0, cnc_mouse_td_frame(p.Rust), "Rust frame does not advance");
		check_eq(0, CNC_Mouse_Display_Record_Get()->ExtractCalls, "no shapes fetched");
		check_eq(1, CNC_Mouse_Base_Record_Get()->AICalls, "the base AI still runs");
		compare_state(p);
		compare_display();
		compare_base();
	}

	std::printf("==> Set_Default_Mouse and Revert_Mouse_Shape\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		reset_records();

		p.Cpp->Set_Default_Mouse(MOUSE_ENTER, false);
		cnc_mouse_td_set_default_mouse(p.Rust, 19, 0);
		compare_state(p);
		check_eq(19, (int)p.Cpp->NormalMouseShape, "the normal shape is set");
		check_eq(19, cnc_mouse_td_normal_shape(p.Rust), "Rust normal shape");

		p.Cpp->Override_Mouse_Shape(MOUSE_DEPLOY, false);
		cnc_mouse_td_override_mouse_shape(p.Rust, 20, 0);
		compare_state(p);
		check_eq(20, (int)p.Cpp->CurrentMouseShape, "the override wins");
		check_eq(19, (int)p.Cpp->NormalMouseShape, "the normal shape is kept");

		p.Cpp->Revert_Mouse_Shape();
		cnc_mouse_td_revert_mouse_shape(p.Rust);
		compare_state(p);
		check_eq(19, (int)p.Cpp->CurrentMouseShape, "revert restores the normal shape");
		compare_display();

		const CNC_Mouse_DisplayRecord *c = CNC_Mouse_Display_Record_Get();
		check_eq(3, c->CursorCalls, "three shape changes");
		check_eq(119, c->ExtractShape[0], "MOUSE_ENTER");
		check_eq(53, c->ExtractShape[1], "MOUSE_DEPLOY");
		check_eq(119, c->ExtractShape[2], "back to MOUSE_ENTER");
	}

	std::printf("==> Init_Clear resets the small flag and the normal shape\n");
	{
		case_index++;
		prepare(true, false, false);
		Pair p;
		p.Cpp->One_Time();
		cnc_mouse_td_one_time(p.Rust);
		p.Cpp->Override_Mouse_Shape(MOUSE_ENTER, false);
		cnc_mouse_td_override_mouse_shape(p.Rust, 19, 0);
		p.Cpp->Mouse_Small(true);
		cnc_mouse_td_mouse_small(p.Rust, 1);
		p.Cpp->Set_Default_Mouse(MOUSE_DEPLOY, false);
		cnc_mouse_td_set_default_mouse(p.Rust, 20, 0);
		check_eq(20, (int)p.Cpp->NormalMouseShape, "the normal shape was changed");
		check_eq(0, p.Cpp->IsSmall ? 1 : 0, "Set_Default_Mouse cleared the small flag");
		reset_records();

		p.Cpp->Init_Clear();
		cnc_mouse_td_init_clear(p.Rust);
		compare_state(p);
		compare_base();
		check_eq(0, p.Cpp->IsSmall ? 1 : 0, "C++ clears the small flag");
		check_eq(0, (int)p.Cpp->NormalMouseShape, "C++ resets the normal shape");
		check_eq(1, CNC_Mouse_Base_Record_Get()->InitClearCalls, "the base hook ran");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
