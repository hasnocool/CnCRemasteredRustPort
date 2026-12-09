// Differential test: the internet-statistics globals from
// REDALERT/STATS.CPP vs the cpp2rust translation.
//
// The live unit is four globals and three functions; the statistics packet
// builder is entirely `#if (0)`. The two functions drive `GameTimer`:
// `Register_Game_Start_Time` zeroes it and sets `GameTimerInUse`, and
// `Register_Game_End_Time` captures `GameTimer.Time()` into `GameEndTime` and
// clears the flag.
//
// The C++ side is the shipped `STATS.CPP` over `statstub.h`; `statstub.cpp`
// carries `WIN32LIB/TIMER.CPP`'s bodies, with `Get_Ticks` reading the two
// counters this harness sets. The Rust side is `rust/cnc_stats`, whose
// translation of the same stub reads its own counters. Both are driven with
// the same tick sequence and every value is compared against the other side.
//
// **The width trap is `long`.** The shipped timer values are four bytes on
// Win32 and eight on this 64-bit host, so the stub pins every one to
// `int32_t`; a translation that left the host width in place would still pass
// every value comparison here, which is why the globals are pinned in the
// source instead.
//
// **The whole unit is behind `#ifdef WIN32`.** The shipped build defines WIN32
// on the command line (`RedAlert.vcxproj:71`), so this harness's translation
// unit must be compiled with `-DWIN32` -- without it the reference side is
// empty and the link fails. The Rust side was generated under the same define.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>

#include "statstub.h"

// The globals and functions `STATS.CPP` defines. The game's own declarations
// are in `EXTERNS.H` and `CONQUER.CPP`; neither is in this closure.
extern bool GameTimerInUse;
extern TimerClass GameTimer;
extern int32_t GameEndTime;
extern void *PacketLater;
extern void Register_Game_Start_Time(void);
extern void Register_Game_End_Time(void);
extern void Send_Statistics_Packet(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_stats_register_game_start_time();
void cnc_stats_register_game_end_time();
void cnc_stats_send_statistics_packet();
int32_t cnc_stats_game_timer_in_use();
void cnc_stats_set_game_timer_in_use(int32_t value);
int32_t cnc_stats_game_end_time();
void cnc_stats_set_game_end_time(int32_t value);
void *cnc_stats_packet_later();
void cnc_stats_set_packet_later(void *packet);
int32_t cnc_stats_game_timer_time();
int32_t cnc_stats_game_timer_set(int32_t value, int32_t start);
void cnc_stats_set_system_ticks(int32_t value);
void cnc_stats_set_user_ticks(int32_t value);
int32_t cnc_stats_timer_system_on();
void cnc_stats_set_timer_system_on(int32_t value);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, char const *what)
{
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

template <typename A, typename B>
void check_eq(A const &a, B const &b, char const *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s: cpp=%lld rust=%lld\n", what,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

// Both clocks advance together: the C++ stub and the Rust translation read
// their own counters, and the harness gives them the same values.
void set_system_ticks(int32_t value)
{
	StatsStubSystemTicks = value;
	cnc_stats_set_system_ticks(value);
}

void set_user_ticks(int32_t value)
{
	StatsStubUserTicks = value;
	cnc_stats_set_user_ticks(value);
}

// The four globals, read on both sides.
void compare_globals(char const *what)
{
	check_eq((int)GameTimerInUse, cnc_stats_game_timer_in_use(),
	         what);
	check_eq((long)GameEndTime, (long)cnc_stats_game_end_time(), what);
}

void compare_timer(char const *what)
{
	check_eq((long)GameTimer.Time(), (long)cnc_stats_game_timer_time(),
	         what);
}

} // namespace

int main()
{
	// The initial values, before either side is driven.
	std::printf("==> initial globals\n");
	compare_globals("the globals start the same");
	check_eq((int)GameTimerInUse, 0, "GameTimerInUse starts false");
	check_eq((long)GameEndTime, 0L, "GameEndTime starts zero");
	check((void *)PacketLater == (void *)cnc_stats_packet_later(),
	      "PacketLater starts null");
	compare_timer("the timer starts at zero");

	// A game starts, time passes, the game ends: every read is compared.
	std::printf("==> start, accumulate, end\n");
	set_system_ticks(100);
	Register_Game_Start_Time();
	cnc_stats_register_game_start_time();
	compare_globals("both marked the game running");
	compare_timer("both reset the timer to zero");

	set_system_ticks(105);
	compare_timer("both accumulated five ticks");

	set_system_ticks(110);
	compare_timer("both accumulated ten ticks");

	set_system_ticks(130);
	Register_Game_End_Time();
	cnc_stats_register_game_end_time();
	compare_globals("both cleared the running flag");
	check_eq((long)GameEndTime, 30L, "the C++ capture is thirty ticks");
	check_eq((long)cnc_stats_game_end_time(), 30L,
	         "and so is the Rust capture");

	// `Register_Game_End_Time` captures `Time()` but does not stop the timer
	// (`GameTimerInUse` is only a flag), so a later read keeps accumulating.
	set_system_ticks(200);
	compare_timer("the timer keeps running after the capture");
	compare_globals("and the capture did not move");

	// Set with start: returns the value, then accumulates from there.
	std::printf("==> Set with start\n");
	set_system_ticks(50);
	check_eq((long)GameTimer.Set(7, TRUE),
	         (long)cnc_stats_game_timer_set(7, 1),
	         "both returned the set value");
	set_system_ticks(55);
	compare_timer("both accumulated from the set value");

	// Set without start: the value freezes.
	std::printf("==> Set without start\n");
	set_system_ticks(50);
	check_eq((long)GameTimer.Set(7, FALSE),
	         (long)cnc_stats_game_timer_set(7, 0),
	         "both returned the set value");
	set_system_ticks(500);
	compare_timer("both froze at the set value");

	// The game timer is BT_SYSTEM: the user counter is not what it reads.
	std::printf("==> the system counter drives the game timer\n");
	set_user_ticks(999);
	set_system_ticks(10);
	Register_Game_Start_Time();
	cnc_stats_register_game_start_time();
	set_system_ticks(13);
	compare_timer("both read the system counter");

	// PacketLater is the packet the game holds for a disconnected player.
	std::printf("==> PacketLater\n");
	int packet = 0;
	PacketLater = &packet;
	cnc_stats_set_packet_later(&packet);
	check((void *)PacketLater == (void *)cnc_stats_packet_later(),
	      "both hold the same pointer");
	PacketLater = NULL;
	cnc_stats_set_packet_later(NULL);
	check((void *)PacketLater == (void *)cnc_stats_packet_later(),
	      "both cleared it");

	// The statistics packet builder is `#if (0)`: calling it changes nothing.
	std::printf("==> Send_Statistics_Packet is empty\n");
	set_system_ticks(77);
	Register_Game_Start_Time();
	cnc_stats_register_game_start_time();
	set_system_ticks(80);
	int cpp_before = (int)GameTimer.Time();
	int rust_before = cnc_stats_game_timer_time();
	Send_Statistics_Packet();
	cnc_stats_send_statistics_packet();
	check_eq((long)GameTimer.Time(), (long)cnc_stats_game_timer_time(),
	         "the empty packet builder changed neither timer");
	check_eq((long)cpp_before, (long)GameTimer.Time(),
	         "and the C++ timer did not move");
	check_eq((long)rust_before, (long)cnc_stats_game_timer_time(),
	         "and neither did the Rust timer");

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
