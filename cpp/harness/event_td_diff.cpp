// Differential test: `EventClass` from TIBERIANDAWN/EVENT.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/event_td/`; the Rust side is `rust/cnc_event_td`. Both are
// driven with the same player house, frame clock, house heap, target
// registries and recorder state, and every observable -- the event fields
// and union payload, the tables, the house/object recorders, the message
// list, the theme/voice/debug recorders and the multiplayer timing
// globals -- is compared field by field.
//
// What is worth pinning, read off the shipped TD unit:
//
//   * every constructor stamps `ID = Houses.ID(PlayerPtr)` and
//     `Frame = ::Frame`, and fills its union member;
//   * `EventLength` is `size_of(EventClass, Data.X)` per type and
//     `EventNames` the shipped spellings;
//   * `operator==` is a whole-object memcmp (union neighbours compare
//     equal when their overlapping bytes agree);
//   * ARCHIVE/REPAIR/SELL/PRIMARY/IDLE/SCATTER gate on `IsActive` (and
//     limbo/tether for IDLE/SCATTER); SELL falls through to `Sell_Wall`
//     for cell targets;
//   * MEGAMISSION detaches foot units from teams, clicks allied or
//     visible targets, and routes GUARD_AREA vs ENTER-refinery vs the
//     general assign;
//   * ANIMATION beacons die 30 seconds (300000000 100ns units) after the
//     stub clock reading; EXIT queues THEME_NONE, speaks VOX_CONTROL_EXIT
//     and clears GameActive;
//   * TIMING stamps the reschedule window only when MaxAhead grows, and
//     the WChat heartbeat breakage adds `Time_Since_Heartbeat/(70*60)`;
//   * PROCESS_TIME files ticks by matching `MPlayerID`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/event_td -isystem cpp/win32shim \
//     cpp/harness/event_td_diff.cpp \
//     cpp/extracted/event_td/event.cpp \
//     cpp/extracted/event_td/eventstub.cpp \
//     rust/target/release/libcnc_event_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_event_td_diff
#include <cstdio>
#include <cstring>
#include <new>

#include "event.h"

extern "C" {
void cnc_event_td_reset_world(void);
void *cnc_event_td_new_default(void);
void *cnc_event_td_new_special(unsigned int bits);
void *cnc_event_td_new_type(int type);
void *cnc_event_td_new_target(int type, unsigned short target);
void *cnc_event_td_new_general(int type, int val);
void *cnc_event_td_new_navcom(int type, unsigned short src, unsigned short dest);
void *cnc_event_td_new_megamission(unsigned short src, int mission,
                                   unsigned short target, unsigned short destination);
void *cnc_event_td_new_specific(int type, int object, int id);
void *cnc_event_td_new_place(int type, int object, short cell);
void *cnc_event_td_new_special_place(int type, int id, short cell);
void *cnc_event_td_new_anim(int anim, int owner, unsigned int coord, int visible);
void cnc_event_td_destroy(void *pointer);
void cnc_event_td_execute(void *pointer);
int cnc_event_td_eq(void *a, void *b);
int cnc_event_td_event_length(int index);
const char *cnc_event_td_event_name(int index);
long long cnc_event_td_get(const void *pointer, int field);
void cnc_event_td_set(void *pointer, int field, long long value);
int cnc_event_td_data_general(const void *pointer);
int cnc_event_td_data_target(const void *pointer);
unsigned int cnc_event_td_data_options_bits(const void *pointer);
int cnc_event_td_data_specific_type(const void *pointer);
int cnc_event_td_data_specific_id(const void *pointer);
int cnc_event_td_data_place_type(const void *pointer);
int cnc_event_td_data_place_cell(const void *pointer);
int cnc_event_td_data_special_id(const void *pointer);
int cnc_event_td_data_special_cell(const void *pointer);
int cnc_event_td_data_anim_what(const void *pointer);
int cnc_event_td_data_anim_owner(const void *pointer);
unsigned int cnc_event_td_data_anim_where(const void *pointer);
int cnc_event_td_data_anim_visible(const void *pointer);
int cnc_event_td_data_mega_whom(const void *pointer);
int cnc_event_td_data_mega_mission(const void *pointer);
int cnc_event_td_data_mega_target(const void *pointer);
int cnc_event_td_data_mega_destination(const void *pointer);
int cnc_event_td_data_navcom_whom(const void *pointer);
int cnc_event_td_data_navcom_where(const void *pointer);
int cnc_event_td_data_timing_desired(const void *pointer);
int cnc_event_td_data_timing_max_ahead(const void *pointer);
int cnc_event_td_data_process_time(const void *pointer);
int cnc_event_td_data_frameinfo_delay(const void *pointer);
void cnc_event_td_set_data_general(void *pointer, int value);
void cnc_event_td_set_data_target(void *pointer, unsigned short value);
void cnc_event_td_set_data_navcom(void *pointer, unsigned short whom, unsigned short where);
void cnc_event_td_set_data_frameinfo_delay(void *pointer, int value);
void cnc_event_td_set_data_timing(void *pointer, int desired, int max_ahead);
void cnc_event_td_set_data_process_time(void *pointer, int value);
void cnc_event_td_frame_set(int value);
void *cnc_event_td_player_house(int index);
void *cnc_event_td_house_ptr(int index);
int cnc_event_td_house_get(const void *pointer, int field);
void cnc_event_td_house_set(void *pointer, int field, int value);
void cnc_event_td_house_set_name(void *pointer, const char *name);
void *cnc_event_td_techno_new(void);
void *cnc_event_td_building_new(void);
void *cnc_event_td_object_new(void);
void *cnc_event_td_team_new(void);
void cnc_event_td_register_techno(int id, void *pointer);
void cnc_event_td_register_building(int id, void *pointer);
void cnc_event_td_register_object(int id, void *pointer);
void cnc_event_td_techno_set(void *pointer, int field, long long value);
long long cnc_event_td_techno_get(const void *pointer, int field);
void cnc_event_td_techno_set_house(void *pointer, void *house);
unsigned long cnc_event_td_techno_transmit_target(const void *pointer);
void *cnc_event_td_techno_as_foot(void *pointer);
void cnc_event_td_foot_set_team(void *pointer, void *team);
int cnc_event_td_team_removed(const void *pointer);
void cnc_event_td_building_set(void *pointer, int field, long long value);
long long cnc_event_td_building_get(const void *pointer, int field);
void cnc_event_td_object_set_rtti(void *pointer, int value);
int cnc_event_td_object_clicked_calls(const void *pointer);
int cnc_event_td_object_last_clicked_by(const void *pointer);
void *cnc_event_td_building_as_object(void *pointer);
unsigned int cnc_event_td_special_bits(void);
void cnc_event_td_special_set_bits(unsigned int bits);
void cnc_event_td_game_active_set(int value);
int cnc_event_td_game_active_get(void);
int cnc_event_td_special_dialog_get(void);
unsigned int cnc_event_td_options_game_speed_get(void);
void cnc_event_td_options_game_speed_set(unsigned int value);
unsigned int cnc_event_td_mplayer_max_ahead_get(void);
void cnc_event_td_mplayer_max_ahead_set(unsigned int value);
int cnc_event_td_new_max_ahead1_get(void);
int cnc_event_td_new_max_ahead2_get(void);
int cnc_event_td_desired_frame_rate_get(void);
void cnc_event_td_mplayer_count_set(int value);
void cnc_event_td_mplayer_id_set(int index, int value);
int cnc_event_td_their_process_time(int index);
void cnc_event_td_mplayer_color_set(int index, int value);
void cnc_event_td_dde_heartbeat_set(int value);
int cnc_event_td_messages_calls(void);
int cnc_event_td_messages_last_color(void);
int cnc_event_td_messages_last_style(void);
int cnc_event_td_messages_last_timeout(void);
const char *cnc_event_td_messages_last_text(void);
int cnc_event_td_map_redraw_calls(void);
int cnc_event_td_map_last_redraw(void);
int cnc_event_td_theme_queue_calls(void);
int cnc_event_td_theme_last_song(void);
int cnc_event_td_debug_calls(void);
const char *cnc_event_td_debug_last(void);
int cnc_event_td_text_string_last(void);
int cnc_event_td_speak_calls(void);
int cnc_event_td_last_vox(void);
int cnc_event_td_stop_calls(void);
int cnc_event_td_callback_calls(void);
int cnc_event_td_time_calls(void);
int cnc_event_td_anim_created(void);
int cnc_event_td_anim_last_type(void);
unsigned int cnc_event_td_anim_last_coord(void);
int cnc_event_td_anim_last_owner(void);
unsigned int cnc_event_td_anim_last_visible(void);
int cnc_event_td_anim_kill_calls(void);
unsigned long long cnc_event_td_anim_last_kill_time(void);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long long want, long long got, const char *what) {
	checks++;
	if (got != want) {
		failures++;
		std::printf("FAIL %s: C++=%lld Rust=%lld\n", what, want, got);
	}
}

void check_str(const char *cpp, const char *rust, const char *what) {
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		failures++;
		std::printf("FAIL %s: C++='%s' Rust='%s'\n", what, cpp, rust);
	}
}

HouseClass *set_player_cpp(int index) {
	Houses.Slots[index] = HouseClass();
	Houses.Slots[index].Index = index;
	if (Houses.ActiveCount <= index) Houses.ActiveCount = index + 1;
	PlayerPtr = &Houses.Slots[index];
	return(PlayerPtr);
}

void reset_cpp(void) {
	Frame = 0;
	PlayerPtr = 0;
	GameActive = false;
	Special = SpecialClass();
	SpecialDialog = SDLG_NONE;
	CNC_Event_TimeCalls = 0;
	CNC_Event_DebugCalls = 0;
	CNC_Event_DebugLast[0] = '\0';
	CNC_Event_TextStringLast = 0;
	CNC_Event_SpeakCalls = 0;
	CNC_Event_LastVox = 0;
	CNC_Event_StopCalls = 0;
	CNC_Event_CallBackCalls = 0;
	Houses = HouseHeap();
	Messages = MessageList();
	std::memset(MPlayerTColors, 0, sizeof(MPlayerTColors));
	Map = MapClass();
	Theme = ThemeControl();
	DDEServer = DDEServerClass();
	Options = OptionsClass();
	MPlayerMaxAhead = 0;
	NewMaxAheadFrame1 = 0;
	NewMaxAheadFrame2 = 0;
	DesiredFrameRate = 0;
	MPlayerCount = 0;
	std::memset(MPlayerID, 0, sizeof(MPlayerID));
	std::memset(TheirProcessTime, 0, sizeof(TheirProcessTime));
	std::memset(CNC_Event_Technos, 0, sizeof(CNC_Event_Technos));
	std::memset(CNC_Event_Buildings, 0, sizeof(CNC_Event_Buildings));
	std::memset(CNC_Event_Objects, 0, sizeof(CNC_Event_Objects));
	AnimClass::Created = 0;
	AnimClass::LastType = 0;
	AnimClass::LastCoord = 0;
	AnimClass::LastOwner = 0;
	AnimClass::LastVisible = 0;
	AnimClass::LastKillTime = 0;
	AnimClass::KillCalls = 0;
}

void reset_both(int player, int frame) {
	reset_cpp();
	Frame = frame;
	set_player_cpp(player);
	cnc_event_td_reset_world();
	cnc_event_td_frame_set(frame);
	cnc_event_td_player_house(player);
}

// Event fields: 0 Type, 1 Frame, 2 ID, 3 IsExecuted, 4 MPlayerID.
void compare_event(const char *step, EventClass *cpp, void *rust) {
	char what[128];
	struct { const char *name; long long c; } rows[] = {
		{"Type", cpp->Type}, {"Frame", cpp->Frame}, {"ID", cpp->ID},
		{"IsExecuted", cpp->IsExecuted}, {"MPlayerID", cpp->MPlayerID},
	};
	for (int i = 0; i < 5; i++) {
		std::snprintf(what, sizeof(what), "%s %s", step, rows[i].name);
		check_eq(rows[i].c, cnc_event_td_get(rust, i), what);
	}
}

// House fields mirror the ABI numbering in lib.rs.
void compare_house(const char *step, HouseClass *cpp, void *rust) {
	char what[128];
	long long vals[] = {
		cpp->RemapColor, cpp->Index, cpp->AllyMask, cpp->Resigned,
		cpp->MakeAllyCalls, cpp->LastMakeAlly, cpp->MakeEnemyCalls, cpp->LastMakeEnemy,
		cpp->FlagDieCalls, cpp->SellWallCalls, cpp->LastSellCell,
		cpp->PlaceObjectCalls, cpp->LastPlaceType, cpp->LastPlaceCell,
		cpp->BeginProdCalls, cpp->LastBeginType, cpp->LastBeginId,
		cpp->SuspendCalls, cpp->LastSuspendType, cpp->AbandonCalls, cpp->LastAbandonType,
		cpp->PlaceBlastCalls, cpp->LastBlastId, cpp->LastBlastCell,
	};
	for (int i = 0; i < 24; i++) {
		std::snprintf(what, sizeof(what), "%s house[%d]", step, i);
		check_eq(vals[i], cnc_event_td_house_get(rust, i), what);
	}
}

// Techno getters 0..18 mirror the ABI numbering in lib.rs.
void compare_techno(const char *step, TechnoClass *cpp, void *rust) {
	char what[128];
	long long vals[] = {
		cpp->Rtti, cpp->IsActive, cpp->IsInLimbo, cpp->IsTethered, cpp->ArchiveTarget,
		cpp->RepairCalls, cpp->SellBackCalls, cpp->AssignMissionCalls, cpp->LastMission,
		cpp->AssignTargetCalls, cpp->LastTarget, cpp->AssignDestinationCalls,
		cpp->LastDestination, cpp->EnterIdleCalls, cpp->ScatterCalls,
		cpp->LastScatterSource, cpp->LastScatterForced, cpp->TransmitCalls, cpp->LastRadio,
	};
	for (int i = 0; i < 19; i++) {
		std::snprintf(what, sizeof(what), "%s techno[%d]", step, i);
		check_eq(vals[i], cnc_event_td_techno_get(rust, i), what);
	}
}

SpecialClass special_bits_cpp(void) {
	SpecialClass s;
	std::memset(&s, 0, sizeof(s));
	s.IsVisibleTarget = 1;
	s.IsSeparate = 1;
	return(s);
}

} // namespace

int main(void) {
	// --- tables ------------------------------------------------------------
	reset_both(0, 0);
	for (int i = 0; i < EventClass::LAST_EVENT; i++) {
		check_eq(EventClass::EventLength[i], cnc_event_td_event_length(i), "EventLength");
		check_str(EventClass::EventNames[i], cnc_event_td_event_name(i), "EventNames");
	}
	check_eq(27, EventClass::LAST_EVENT, "LAST_EVENT constant");

	// --- constructors --------------------------------------------------------
	reset_both(2, 1234);
	{
		EventClass *cpp = new EventClass();
		void *rust = cnc_event_td_new_default();
		compare_event("default", cpp, rust);
		check_eq(EventClass::EMPTY, cpp->Type, "default Type constant");
		delete cpp;
		cnc_event_td_destroy(rust);

		SpecialClass sb = special_bits_cpp();
		cpp = new EventClass(sb);
		rust = cnc_event_td_new_special((1u << 8) | (1u << 3));
		compare_event("special ctor", cpp, rust);
		check_eq(sb.IsVisibleTarget, (cnc_event_td_data_options_bits(rust) >> 8) & 1,
		         "special bits visible");
		check_eq(cpp->Data.Options.Data.IsVisibleTarget, sb.IsVisibleTarget,
		         "special cpp visible");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::REPAIR, (TARGET)0x1234);
		rust = cnc_event_td_new_target(EventClass::REPAIR, 0x1234);
		compare_event("target ctor", cpp, rust);
		check_eq(cpp->Data.Target.Whom, cnc_event_td_data_target(rust), "target whom");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::GAMESPEED, -77);
		rust = cnc_event_td_new_general(EventClass::GAMESPEED, -77);
		compare_event("general ctor", cpp, rust);
		check_eq(cpp->Data.General.Value, cnc_event_td_data_general(rust), "general value");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::ARCHIVE, (TARGET)5, (TARGET)77);
		rust = cnc_event_td_new_navcom(EventClass::ARCHIVE, 5, 77);
		compare_event("navcom ctor", cpp, rust);
		check_eq(cpp->Data.NavCom.Whom, cnc_event_td_data_navcom_whom(rust), "navcom whom");
		check_eq(cpp->Data.NavCom.Where, cnc_event_td_data_navcom_where(rust), "navcom where");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass((TARGET)3, MISSION_GUARD_AREA, (TARGET)9, (TARGET)11);
		rust = cnc_event_td_new_megamission(3, MISSION_GUARD_AREA, 9, 11);
		compare_event("mega ctor", cpp, rust);
		check_eq(cpp->Data.MegaMission.Whom, cnc_event_td_data_mega_whom(rust), "mega whom");
		check_eq(cpp->Data.MegaMission.Mission, cnc_event_td_data_mega_mission(rust), "mega mission");
		check_eq(cpp->Data.MegaMission.Target, cnc_event_td_data_mega_target(rust), "mega target");
		check_eq(cpp->Data.MegaMission.Destination, cnc_event_td_data_mega_destination(rust), "mega dest");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::PRODUCE, RTTI_UNIT, 42);
		rust = cnc_event_td_new_specific(EventClass::PRODUCE, RTTI_UNIT, 42);
		compare_event("specific ctor", cpp, rust);
		check_eq(cpp->Data.Specific.Type, cnc_event_td_data_specific_type(rust), "specific type");
		check_eq(cpp->Data.Specific.ID, cnc_event_td_data_specific_id(rust), "specific id");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::PLACE, RTTI_BUILDING, (CELL)300);
		rust = cnc_event_td_new_place(EventClass::PLACE, RTTI_BUILDING, 300);
		compare_event("place ctor", cpp, rust);
		check_eq(cpp->Data.Place.Type, cnc_event_td_data_place_type(rust), "place type");
		check_eq(cpp->Data.Place.Cell, cnc_event_td_data_place_cell(rust), "place cell");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::SPECIAL_PLACE, 2, (CELL)55);
		rust = cnc_event_td_new_special_place(EventClass::SPECIAL_PLACE, 2, 55);
		compare_event("special-place ctor", cpp, rust);
		check_eq(cpp->Data.Special.ID, cnc_event_td_data_special_id(rust), "special-place id");
		check_eq(cpp->Data.Special.Cell, cnc_event_td_data_special_cell(rust), "special-place cell");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(ANIM_BEACON, HOUSE_GOOD, (COORDINATE)0x1234, 5);
		rust = cnc_event_td_new_anim(ANIM_BEACON, HOUSE_GOOD, 0x1234, 5);
		compare_event("anim ctor", cpp, rust);
		check_eq(cpp->Data.Anim.What, cnc_event_td_data_anim_what(rust), "anim what");
		check_eq(cpp->Data.Anim.Owner, cnc_event_td_data_anim_owner(rust), "anim owner");
		check_eq((long long)cpp->Data.Anim.Where, cnc_event_td_data_anim_where(rust), "anim where");
		check_eq(cpp->Data.Anim.Visible, cnc_event_td_data_anim_visible(rust), "anim visible");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- equality -------------------------------------------------------------
	reset_both(1, 50);
	{
		// operator== is a whole-object memcmp, padding included; the
		// shipped objects carry whatever the allocator left there, so
		// the harness zeroes the storage first (the Rust ctors zero).
		static unsigned char buf_a[sizeof(EventClass)];
		static unsigned char buf_b[sizeof(EventClass)];
		static unsigned char buf_c[sizeof(EventClass)];
		std::memset(buf_a, 0, sizeof(buf_a));
		std::memset(buf_b, 0, sizeof(buf_b));
		std::memset(buf_c, 0, sizeof(buf_c));
		EventClass *cpp_a = new(buf_a) EventClass(EventClass::REPAIR, (TARGET)7);
		EventClass *cpp_b = new(buf_b) EventClass(EventClass::REPAIR, (TARGET)7);
		EventClass *cpp_c = new(buf_c) EventClass(EventClass::REPAIR, (TARGET)8);
		void *rust_a = cnc_event_td_new_target(EventClass::REPAIR, 7);
		void *rust_b = cnc_event_td_new_target(EventClass::REPAIR, 7);
		void *rust_c = cnc_event_td_new_target(EventClass::REPAIR, 8);
		check_eq((*cpp_a == *cpp_b), cnc_event_td_eq(rust_a, rust_b), "eq same");
		check_eq(1, (*cpp_a == *cpp_b), "eq same constant");
		check_eq((*cpp_a == *cpp_c), cnc_event_td_eq(rust_a, rust_c), "eq different");
		cpp_a->~EventClass();
		cpp_b->~EventClass();
		cpp_c->~EventClass();
		cnc_event_td_destroy(rust_a);
		cnc_event_td_destroy(rust_b);
		cnc_event_td_destroy(rust_c);
	}

	// --- ARCHIVE ---------------------------------------------------------------
	reset_both(0, 10);
	{
		TechnoClass cpp_techno;
		void *rust_techno = cnc_event_td_techno_new();
		CNC_Event_Technos[5] = &cpp_techno;
		cnc_event_td_register_techno(5, rust_techno);
		EventClass *cpp = new EventClass(EventClass::ARCHIVE, (TARGET)5, (TARGET)77);
		void *rust = cnc_event_td_new_navcom(EventClass::ARCHIVE, 5, 77);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("archive inactive", &cpp_techno, rust_techno);
		cpp_techno.IsActive = 1;
		cnc_event_td_techno_set(rust_techno, 1, 1);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("archive active", &cpp_techno, rust_techno);
		check_eq(77, cpp_techno.ArchiveTarget, "archive constant");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- ALLY toggle -------------------------------------------------------------
	reset_both(0, 10);
	{
		Houses.Slots[1].Index = 1;
		cnc_event_td_house_set(cnc_event_td_house_ptr(1), 1, 1);
		Houses.Slots[0].AllyMask = 1 << 1;
		cnc_event_td_house_set(cnc_event_td_house_ptr(0), 2, 1 << 1);
		EventClass *cpp = new EventClass(EventClass::ALLY, 1);
		void *rust = cnc_event_td_new_general(EventClass::ALLY, 1);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("ally to enemy", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("ally to ally", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- DESTRUCT + SPECIAL ---------------------------------------------------------
	reset_both(0, 10);
	{
		std::strcpy(Houses.Slots[0].Name, "GDI");
		cnc_event_td_house_set_name(cnc_event_td_house_ptr(0), "GDI");
		Houses.Slots[0].RemapColor = 2;
		cnc_event_td_house_set(cnc_event_td_house_ptr(0), 0, 2);
		MPlayerTColors[2] = 77;
		cnc_event_td_mplayer_color_set(2, 77);

		EventClass *cpp = new EventClass(EventClass::DESTRUCT);
		void *rust = cnc_event_td_new_type(EventClass::DESTRUCT);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("destruct", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		check_str(CNC_Event_DebugLast, cnc_event_td_debug_last(), "destruct debug");
		check_eq(CNC_Event_DebugCalls, cnc_event_td_debug_calls(), "destruct debug calls");
		delete cpp;
		cnc_event_td_destroy(rust);

		SpecialClass sb = special_bits_cpp();
		cpp = new EventClass(sb);
		rust = cnc_event_td_new_special((1u << 8) | (1u << 3));
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(Special.IsVisibleTarget, (cnc_event_td_special_bits() >> 8) & 1, "special visible bit");
		check_eq(Special.IsSeparate, (cnc_event_td_special_bits() >> 3) & 1, "special separate bit");
		check_eq(Messages.Calls, cnc_event_td_messages_calls(), "messages calls");
		check_eq(Messages.LastColor, cnc_event_td_messages_last_color(), "messages color");
		check_eq(Messages.LastStyle, cnc_event_td_messages_last_style(), "messages style");
		check_eq(Messages.LastTimeout, cnc_event_td_messages_last_timeout(), "messages timeout");
		check_str(Messages.LastText, cnc_event_td_messages_last_text(), "messages text");
		check_eq(Map.RedrawCalls, cnc_event_td_map_redraw_calls(), "map redraw calls");
		check_eq(Map.LastRedraw, cnc_event_td_map_last_redraw(), "map redraw flag");
		check_eq(CNC_Event_TextStringLast, cnc_event_td_text_string_last(), "text string id");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- REPAIR / SELL / PLACE / production family --------------------------------------
	reset_both(0, 10);
	{
		Houses.Slots[1].Index = 1;
		cnc_event_td_house_set(cnc_event_td_house_ptr(1), 1, 1);
		TechnoClass cpp_techno;
		void *rust_techno = cnc_event_td_techno_new();
		cpp_techno.IsActive = 1;
		cnc_event_td_techno_set(rust_techno, 1, 1);
		cpp_techno.House = &Houses.Slots[0];
		cnc_event_td_techno_set_house(rust_techno, cnc_event_td_house_ptr(0));
		CNC_Event_Technos[5] = &cpp_techno;
		cnc_event_td_register_techno(5, rust_techno);

		EventClass *cpp = new EventClass(EventClass::REPAIR, (TARGET)5);
		void *rust = cnc_event_td_new_target(EventClass::REPAIR, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("repair", &cpp_techno, rust_techno);
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::SELL, (TARGET)5);
		rust = cnc_event_td_new_target(EventClass::SELL, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("sell own", &cpp_techno, rust_techno);
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp_techno.House = &Houses.Slots[1];
		cnc_event_td_techno_set_house(rust_techno, cnc_event_td_house_ptr(1));
		cpp = new EventClass(EventClass::SELL, (TARGET)5);
		rust = cnc_event_td_new_target(EventClass::SELL, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("sell enemy", &cpp_techno, rust_techno);
		compare_house("sell enemy house", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);

		TARGET cell_target = Build_Target(KIND_CELL, 9);
		cpp = new EventClass(EventClass::SELL, cell_target);
		rust = cnc_event_td_new_target(EventClass::SELL, cell_target);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("sell wall", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		check_eq(9, Houses.Slots[0].LastSellCell, "sell wall cell constant");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::PLACE, RTTI_BUILDING, (CELL)300);
		rust = cnc_event_td_new_place(EventClass::PLACE, RTTI_BUILDING, 300);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("place", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::PRODUCE, RTTI_UNIT, 42);
		rust = cnc_event_td_new_specific(EventClass::PRODUCE, RTTI_UNIT, 42);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("produce", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::SUSPEND, RTTI_UNIT, 0);
		rust = cnc_event_td_new_specific(EventClass::SUSPEND, RTTI_UNIT, 0);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("suspend", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::ABANDON, RTTI_UNIT, 0);
		rust = cnc_event_td_new_specific(EventClass::ABANDON, RTTI_UNIT, 0);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("abandon", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::SPECIAL_PLACE, 2, (CELL)55);
		rust = cnc_event_td_new_special_place(EventClass::SPECIAL_PLACE, 2, 55);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_house("special place", &Houses.Slots[0], cnc_event_td_house_ptr(0));
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- PRIMARY -------------------------------------------------------------------------
	reset_both(0, 10);
	{
		BuildingClass cpp_building;
		void *rust_building = cnc_event_td_building_new();
		CNC_Event_Buildings[4] = &cpp_building;
		cnc_event_td_register_building(4, rust_building);
		EventClass *cpp = new EventClass(EventClass::PRIMARY, (TARGET)4);
		void *rust = cnc_event_td_new_target(EventClass::PRIMARY, 4);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(cpp_building.ToggleCalls, cnc_event_td_building_get(rust_building, 3),
		         "primary inactive");
		cpp_building.IsActive = 1;
		cnc_event_td_building_set(rust_building, 1, 1);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(cpp_building.ToggleCalls, cnc_event_td_building_get(rust_building, 3),
		         "primary active");
		check_eq(1, cpp_building.ToggleCalls, "primary constant");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- MEGAMISSION guard area --------------------------------------------------------------
	reset_both(0, 10);
	{
		Houses.Slots[1].Index = 1;
		cnc_event_td_house_set(cnc_event_td_house_ptr(1), 1, 1);
		Houses.Slots[0].AllyMask = 1 << 1;
		cnc_event_td_house_set(cnc_event_td_house_ptr(0), 2, 1 << 1);
		TechnoClass cpp_techno;
		void *rust_techno = cnc_event_td_techno_new();
		TeamClass cpp_team;
		void *rust_team = cnc_event_td_team_new();
		cpp_techno.Rtti = RTTI_UNIT;
		cnc_event_td_techno_set(rust_techno, 0, RTTI_UNIT);
		cpp_techno.IsActive = 1;
		cnc_event_td_techno_set(rust_techno, 1, 1);
		cpp_techno.House = &Houses.Slots[1];
		cnc_event_td_techno_set_house(rust_techno, cnc_event_td_house_ptr(1));
		((FootClass *)&cpp_techno)->Team = &cpp_team;
		cnc_event_td_foot_set_team(cnc_event_td_techno_as_foot(rust_techno), rust_team);
		CNC_Event_Technos[5] = &cpp_techno;
		cnc_event_td_register_techno(5, rust_techno);
		ObjectClass cpp_object;
		void *rust_object = cnc_event_td_object_new();
		cpp_object.Rtti = RTTI_BUILDING;
		cnc_event_td_object_set_rtti(rust_object, RTTI_BUILDING);
		CNC_Event_Objects[9] = &cpp_object;
		cnc_event_td_register_object(9, rust_object);

		EventClass *cpp = new EventClass((TARGET)5, MISSION_GUARD_AREA, (TARGET)9, (TARGET)11);
		void *rust = cnc_event_td_new_megamission(5, MISSION_GUARD_AREA, 9, 11);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("mega guard", &cpp_techno, rust_techno);
		check_eq(cpp_team.Removed, cnc_event_td_team_removed(rust_team), "mega team removed");
		check_eq(cpp_object.ClickedCalls, cnc_event_td_object_clicked_calls(rust_object),
		         "mega clicked calls");
		check_eq(cpp_object.LastClickedBy, cnc_event_td_object_last_clicked_by(rust_object),
		         "mega clicked by");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- MEGAMISSION enter refinery -------------------------------------------------------------
	reset_both(0, 10);
	{
		TechnoClass cpp_techno;
		void *rust_techno = cnc_event_td_techno_new();
		cpp_techno.Rtti = RTTI_UNIT;
		cnc_event_td_techno_set(rust_techno, 0, RTTI_UNIT);
		cpp_techno.IsActive = 1;
		cnc_event_td_techno_set(rust_techno, 1, 1);
		cpp_techno.IsTethered = 1;
		cnc_event_td_techno_set(rust_techno, 3, 1);
		CNC_Event_Technos[5] = &cpp_techno;
		cnc_event_td_register_techno(5, rust_techno);
		BuildingClass cpp_building;
		void *rust_building = cnc_event_td_building_new();
		cpp_building.Rtti = RTTI_BUILDING;
		cnc_event_td_building_set(rust_building, 0, RTTI_BUILDING);
		cpp_building.Type = STRUCT_REFINERY;
		cnc_event_td_building_set(rust_building, 2, STRUCT_REFINERY);
		CNC_Event_Buildings[9] = &cpp_building;
		cnc_event_td_register_building(9, rust_building);
		CNC_Event_Objects[9] = (ObjectClass *)&cpp_building;
		cnc_event_td_register_object(9, cnc_event_td_building_as_object(rust_building));

		EventClass *cpp = new EventClass((TARGET)5, MISSION_ENTER, (TARGET)9, TARGET_NONE);
		void *rust = cnc_event_td_new_megamission(5, MISSION_ENTER, 9, 0);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("mega enter", &cpp_techno, rust_techno);
		check_eq(cpp_techno.LastRadioTarget == &cpp_building,
		         cnc_event_td_techno_transmit_target(rust_techno) == (unsigned long)rust_building,
		         "mega enter hello target");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- IDLE / SCATTER gates ----------------------------------------------------------------------
	reset_both(0, 10);
	{
		TechnoClass cpp_techno;
		void *rust_techno = cnc_event_td_techno_new();
		CNC_Event_Technos[5] = &cpp_techno;
		cnc_event_td_register_techno(5, rust_techno);
		EventClass *cpp = new EventClass(EventClass::IDLE, (TARGET)5);
		void *rust = cnc_event_td_new_target(EventClass::IDLE, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("idle inactive", &cpp_techno, rust_techno);
		cpp_techno.IsActive = 1;
		cnc_event_td_techno_set(rust_techno, 1, 1);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("idle active", &cpp_techno, rust_techno);
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::SCATTER, (TARGET)5);
		rust = cnc_event_td_new_target(EventClass::SCATTER, 5);
		cpp_techno.IsInLimbo = 1;
		cnc_event_td_techno_set(rust_techno, 2, 1);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("scatter limbo", &cpp_techno, rust_techno);
		cpp_techno.IsInLimbo = 0;
		cnc_event_td_techno_set(rust_techno, 2, 0);
		cpp->Execute();
		cnc_event_td_execute(rust);
		compare_techno("scatter active", &cpp_techno, rust_techno);
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- ANIMATION -------------------------------------------------------------------------------------
	reset_both(0, 10);
	{
		EventClass *cpp = new EventClass(ANIM_BEACON, HOUSE_GOOD, (COORDINATE)0x1234, 5);
		void *rust = cnc_event_td_new_anim(ANIM_BEACON, HOUSE_GOOD, 0x1234, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(AnimClass::Created, cnc_event_td_anim_created(), "anim created");
		check_eq(AnimClass::LastType, cnc_event_td_anim_last_type(), "anim type");
		check_eq((long long)AnimClass::LastCoord, cnc_event_td_anim_last_coord(), "anim coord");
		check_eq(AnimClass::LastOwner, cnc_event_td_anim_last_owner(), "anim owner");
		check_eq((long long)AnimClass::LastVisible, cnc_event_td_anim_last_visible(), "anim visible");
		check_eq(AnimClass::KillCalls, cnc_event_td_anim_kill_calls(), "anim kill calls");
		check_eq((long long)AnimClass::LastKillTime, (long long)cnc_event_td_anim_last_kill_time(),
		         "anim kill time");
		check_eq((long long)(1000000ULL + (3ULL << 32) + 300000000ULL),
		         (long long)AnimClass::LastKillTime, "anim kill time constant");
		check_eq(CNC_Event_TimeCalls, cnc_event_td_time_calls(), "anim time calls");
		delete cpp;
		cnc_event_td_destroy(rust);

		reset_both(0, 10);
		Special.IsVisibleTarget = 1;
		cnc_event_td_special_set_bits(1u << 8);
		cpp = new EventClass(ANIM_NONE, HOUSE_BAD, (COORDINATE)7, 5);
		rust = cnc_event_td_new_anim(ANIM_NONE, HOUSE_BAD, 7, 5);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq((long long)AnimClass::LastVisible, cnc_event_td_anim_last_visible(),
		         "anim visible flags -1");
		check_eq(AnimClass::KillCalls, cnc_event_td_anim_kill_calls(), "anim no kill");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- EXIT / OPTIONS / GAMESPEED ------------------------------------------------------------------------
	reset_both(0, 10);
	{
		GameActive = true;
		cnc_event_td_game_active_set(1);
		EventClass *cpp = new EventClass(EventClass::EXIT);
		void *rust = cnc_event_td_new_type(EventClass::EXIT);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(Theme.QueueCalls, cnc_event_td_theme_queue_calls(), "exit theme calls");
		check_eq(Theme.LastSong, cnc_event_td_theme_last_song(), "exit theme song");
		check_eq(CNC_Event_StopCalls, cnc_event_td_stop_calls(), "exit stop calls");
		check_eq(CNC_Event_SpeakCalls, cnc_event_td_speak_calls(), "exit speak calls");
		check_eq(CNC_Event_LastVox, cnc_event_td_last_vox(), "exit vox");
		check_eq(GameActive, cnc_event_td_game_active_get(), "exit game active");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::OPTIONS);
		rust = cnc_event_td_new_type(EventClass::OPTIONS);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(SpecialDialog, cnc_event_td_special_dialog_get(), "options dialog");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::GAMESPEED, 9);
		rust = cnc_event_td_new_general(EventClass::GAMESPEED, 9);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq((long long)Options.GameSpeed, cnc_event_td_options_game_speed_get(),
		         "gamespeed");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	// --- RESPONSE_TIME / TIMING / PROCESS_TIME / invalid ------------------------------------------------------
	reset_both(0, 100);
	{
		EventClass *cpp = new EventClass(EventClass::RESPONSE_TIME);
		void *rust = cnc_event_td_new_type(EventClass::RESPONSE_TIME);
		cpp->Data.FrameInfo.Delay = 7;
		cnc_event_td_set_data_frameinfo_delay(rust, 7);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq((long long)MPlayerMaxAhead, cnc_event_td_mplayer_max_ahead_get(),
		         "response max ahead");
		check_str(CNC_Event_DebugLast, cnc_event_td_debug_last(), "response debug");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass(EventClass::TIMING);
		rust = cnc_event_td_new_type(EventClass::TIMING);
		cpp->Data.Timing.DesiredFrameRate = 30;
		cpp->Data.Timing.MaxAhead = 12;
		cnc_event_td_set_data_timing(rust, 30, 12);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(NewMaxAheadFrame1, cnc_event_td_new_max_ahead1_get(), "timing window1");
		check_eq(NewMaxAheadFrame2, cnc_event_td_new_max_ahead2_get(), "timing window2");
		check_eq(DesiredFrameRate, cnc_event_td_desired_frame_rate_get(), "timing desired");
		check_eq((long long)MPlayerMaxAhead, cnc_event_td_mplayer_max_ahead_get(), "timing max ahead");
		delete cpp;
		cnc_event_td_destroy(rust);

		Special.IsFromWChat = 1;
		cnc_event_td_special_set_bits(1u << 27);
		DDEServer.Heartbeat = 8400;
		cnc_event_td_dde_heartbeat_set(8400);
		cpp = new EventClass(EventClass::TIMING);
		rust = cnc_event_td_new_type(EventClass::TIMING);
		cpp->Data.Timing.DesiredFrameRate = 30;
		cpp->Data.Timing.MaxAhead = 4;
		cnc_event_td_set_data_timing(rust, 30, 4);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq((long long)MPlayerMaxAhead, cnc_event_td_mplayer_max_ahead_get(),
		         "timing wchat max ahead");
		delete cpp;
		cnc_event_td_destroy(rust);

		MPlayerCount = 2;
		cnc_event_td_mplayer_count_set(2);
		MPlayerID[1] = 9;
		cnc_event_td_mplayer_id_set(1, 9);
		cpp = new EventClass(EventClass::PROCESS_TIME);
		rust = cnc_event_td_new_type(EventClass::PROCESS_TIME);
		cpp->MPlayerID = 9;
		cnc_event_td_set(rust, 4, 9);
		cpp->Data.ProcessTime.AverageTicks = 0x123;
		cnc_event_td_set_data_process_time(rust, 0x123);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(TheirProcessTime[1], cnc_event_td_their_process_time(1), "process time slot");
		check_eq(TheirProcessTime[0], cnc_event_td_their_process_time(0), "process time other");
		delete cpp;
		cnc_event_td_destroy(rust);

		cpp = new EventClass();
		rust = cnc_event_td_new_default();
		cpp->Type = (EventClass::EventType)30;
		cnc_event_td_set(rust, 0, 30);
		cpp->MPlayerID = 3;
		cnc_event_td_set(rust, 4, 3);
		cpp->Execute();
		cnc_event_td_execute(rust);
		check_eq(CNC_Event_DebugCalls, cnc_event_td_debug_calls(), "invalid debug calls");
		check_str(CNC_Event_DebugLast, cnc_event_td_debug_last(), "invalid debug last");
		delete cpp;
		cnc_event_td_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures == 0 ? "all ok" : "FAILED", checks, failures);
	return failures == 0 ? 0 : 1;
}
