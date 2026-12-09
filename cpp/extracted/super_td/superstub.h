// The closure `SUPER.CPP` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/SUPER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model, and its own header includes `ftimer.h`. Measured: the unit
// is 137 own live lines, its only `*Class` is `SuperClass` itself, and the live
// lines reach nothing but:
//
//   * `VoxType` and `VOX_NONE` (`DEFINES.H:2326-2428`);
//   * `TCountDownTimerClass` (`FTIMER.H:41-87`), which `SuperClass::Control`
//     carries and whose `Started`/`DelayTime` count against the game frame
//     clock;
//   * `Frame`, the clock the timer reads (`EXTERNS.H:112`, `extern long Frame`);
//   * `Speak(VoxType)` (`FUNCTION.H:325`), the voice announcer;
//   * `Fixed_To_Cardinal` and `Cardinal_To_Fixed` (`JSHELL.H:221-242`), the
//     two fixed-point scalers `Anim_Stage` uses.
//
// Every name is transcribed from a header in the tree. Two of them are MSVC
// inline-assembly in the shipped tree and are spelled here statement for
// statement:
//
//   * `Fixed_To_Cardinal` is `mul edx; add eax,080h; test eax,0FF000000h;
//     jz ok; mov eax,000FFFFFFh; ok: shr eax,8` -- a 32-bit multiply truncated
//     to the low half, `+ 0x80`, `0xFFFF` when the high byte test trips, else
//     `>> 8`. This is the same body `cpp/extracted/coord_td/coordstub.h`
//     carries.
//   * `Cardinal_To_Fixed` is `or ebx,ebx; jz fini; shl eax,8; xor edx,edx;
//     div ebx; fini:` -- **base zero returns the cardinal unchanged**, otherwise
//     `(cardinal << 8) / base` in 32-bit unsigned arithmetic. The zero case is
//     easy to lose and `Anim_Stage` can reach it when `RechargeTime` is zero.
//
// The timer is `FTIMER.H`'s, narrowed to the members the unit reaches
// (`Set`/`Expired`/`Time`/the `long` conversion, and the `Control = n` forms).
// The shipped tree relies on the converting constructor plus the implicit copy
// assignment for `Control = n`; the explicit `operator=(long)` below is the
// same `Set`, spelled so the translator has a body to lower. The frame clock is
// the shipped four-byte `long`, pinned to `int32_t` here so the C++ and Rust
// halves count the same width on this 64-bit host.
#ifndef SUPERSTUB_H
#define SUPERSTUB_H

#include <stdint.h>

/* `DEFINES.H:2326-2428`, verbatim. */
typedef enum VoxType : char {
	VOX_NONE=-1,
	VOX_ACCOMPLISHED,
	VOX_FAIL,
	VOX_NO_FACTORY,
	VOX_CONSTRUCTION,
	VOX_UNIT_READY,
	VOX_NEW_CONSTRUCT,
	VOX_DEPLOY,
	VOX_DEAD_GDI,
	VOX_DEAD_NOD,
	VOX_DEAD_CIV,
	VOX_NO_CASH,
	VOX_CONTROL_EXIT,
	VOX_REINFORCEMENTS,
	VOX_CANCELED,
	VOX_BUILDING,
	VOX_LOW_POWER,
	VOX_NO_POWER,
	VOX_NEED_MO_MONEY,
	VOX_BASE_UNDER_ATTACK,
	VOX_INCOMING_MISSILE,
	VOX_ENEMY_PLANES,
	VOX_INCOMING_NUKE,
	VOX_UNABLE_TO_BUILD,
	VOX_PRIMARY_SELECTED,
	VOX_NOD_CAPTURED,
	VOX_GDI_CAPTURED,
	VOX_ION_CHARGING,
	VOX_ION_READY,
	VOX_NUKE_AVAILABLE,
	VOX_NUKE_LAUNCHED,
	VOX_UNIT_LOST,
	VOX_STRUCTURE_LOST,
	VOX_NEED_HARVESTER,
	VOX_SELECT_TARGET,
	VOX_AIRSTRIKE_READY,
	VOX_NOT_READY,
	VOX_TRANSPORT_SIGHTED,
	VOX_TRANSPORT_LOADED,
	VOX_PREPARE,
	VOX_NEED_MO_CAPACITY,
	VOX_SUSPENDED,
	VOX_REPAIRING,
	VOX_ENEMY_STRUCTURE,
	VOX_GDI_STRUCTURE,
	VOX_NOD_STRUCTURE,
	VOX_ENEMY_UNIT,
	VOX_COUNT,
	VOX_FIRST=0
} VoxType;

/* `EXTERNS.H:112`'s `extern long Frame`, pinned to the Win32 four-byte width. */
typedef int32_t cnc_long;
extern cnc_long Frame;

/* `FTIMER.H:41-87`, narrowed to the reached surface. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set=0) {
			Set(set);
		}
		~TCountDownTimerClass(void) {}

		operator cnc_long(void) const {return Time();}

		void Set(cnc_long set) {
			Started = Frame;
			DelayTime = set;
		}
		void Clear(void) {
			Started = -1;
			DelayTime = 0;
		}
		cnc_long Get_Start(void) const {return(Started);}
		cnc_long Get_Delay(void) const {return(DelayTime);}
		bool Active(void) const {return(Started != -1);}
		int Expired(void) const {return (Time() == 0);}
		cnc_long Time(void) const {
			cnc_long remain = DelayTime - (Frame-Started);
			if (remain < 0) remain = 0;
			return(remain);
		}
		TCountDownTimerClass &operator=(cnc_long set) {
			Set(set);
			return(*this);
		}

	protected:
		cnc_long Started;
		cnc_long DelayTime;
};

/* `JSHELL.H:221-231`'s `Fixed_To_Cardinal`, statement for statement: a 32-bit
** multiply truncated to the low half, `+ 0x80`, `0xFFFF` when the high byte
** test trips, else `>> 8`. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `JSHELL.H:234-242`'s `Cardinal_To_Fixed`, statement for statement. Note the
** shipped divide-by-zero guard: a zero base returns the cardinal unchanged. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	uint32_t value = (uint32_t)cardinal;
	if (base == 0) {
		return ((unsigned)value);
	}
	value <<= 8;
	return ((unsigned)(value / (uint32_t)base));
}

/* `FUNCTION.H:325`'s voice announcer, at the one-argument call the unit makes. */
void Speak(VoxType voice);

#endif
