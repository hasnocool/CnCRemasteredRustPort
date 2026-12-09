// The closure `super.cpp` needs from the object model.
//
// `REDALERT/SUPER.CPP` is `SuperClass`: one super weapon's charge state -- the
// timer that counts down to ready, the animation stage that follows it, the
// suspend/one-time flags, and the four EVA voices it speaks. It includes
// `function.h`, the umbrella that pulls in the whole object model; measured,
// the names its own live code actually reaches are:
//
//   * `CDTimerClass<FrameTimerClass>`, the module's `Control` member. Only the
//     countdown surface is reached: construction from a count, the conversion
//     back to a count, `Stop`, `Start`, `Is_Active` and `Value`. The frame
//     clock it is measured against is `JSHELL.H`'s `FrameTimerClass`, two
//     one-liners over `extern long Frame`.
//   * `VoxType` (`DEFINES.H:3348`), a `char`-sized enumeration; the module
//     stores four of them and passes them to `Speak`. Only `VOX_NONE`, the
//     default argument, is named by the unit.
//   * `fixed` (`FIXED.H:81`), the 16.16 fixed-point number `Anim_Stage` builds
//     to turn the remaining charge into a stage. Three spellings are reached:
//     the (numerator, denominator) constructor, the integer constructor the
//     friend `*` builds, and the multiplication/conversion that rounds.
//   * `min` (`JSHELL.H:142`), the one-liner `Anim_Stage` clamps with.
//   * `Speak` (`FUNCTION.H:478`), the EVA voice. Its definition is the
//     recorder in `superstub.cpp`; the crate routes the call onto its own
//     recorder so the two halves can be compared.
//
// **Win32 widths are pinned.** The shipped target is a 32-bit Windows build,
// where `long` and `unsigned long` are 32 bits; on this host they are 64. The
// timer's `Started`/`DelayTime`, the timer's return type, and `Frame` are all
// `long`/`unsigned long` in the shipped source, so they are spelled
// `int`/`unsigned int` here and the countdown wraps at 2^32, as it does there.
// `SuperClass`'s own members are `int`, `bool` and the four `VoxType`s, none of
// which changes width.
//
// The countdown timer is spelled as one class with the base's two fields
// flattened into it, rather than as `BasicTimerClass<T>` plus a derived
// `CDTimerClass<T>`. The shipped derived template reaches its dependent base's
// `Started` and `Timer` unqualified, which no conforming compiler accepts; the
// flattening carries exactly the two reached base members and keeps the
// shipped bodies, so the behaviour is the shipped behaviour without the
// defect.
#ifndef SUPERSTUB_H
#define SUPERSTUB_H

/* `JSHELL.H`'s frame counter: the game increments it once per frame. 32-bit,
** as the shipped `long` is. Storage in `superstub.cpp`. */
extern int Frame;

/* `FTIMER.H`'s no-initialisation tag, reached by `SuperClass`'s two defaulted
** constructors. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};
#define NOINITCLASS

/* `JSHELL.H:342`'s clock tag: every read of the timer is measured against the
** game's frame counter, so the tag carries no state of its own. */
class FrameTimerClass
{
	public:
		int operator () (void) const {return(Frame);};
		operator int (void) const {return(Frame);};
};

/* `FTIMER.H:449-491`'s `CDTimerClass<T>`, with `BasicTimerClass<T>`'s `Timer`
** and `Started` flattened in. Bodies are the shipped ones:
**
**   * the constructing count starts at `Timer() - set`, and the countdown
**     value is `set` -- so assigning a count arms it from *now*;
**   * `Value()`/the conversions answer `DelayTime - elapsed` while started,
**     never below zero, and the frozen `DelayTime` while stopped;
**   * `Stop()` freezes what is left and writes the stopped sentinel into
**     `Started`; `Start()` only rewinds `Started` when it is the sentinel, so
**     re-arming never restarts a running countdown;
**   * `Is_Active()` is "not stopped", which is true of an expired timer too --
**     that is the shipped rule `AI` depends on. */
template<class T>
class CDTimerClass {
	public:
		/* `FTIMER.H`'s countdown constructor constructs the basic timer with
		** **zero** (`BasicTimerClass<T>(0)`), not with `set`: the countdown is
		** armed from this frame and `DelayTime` is what it will count down
		** from. Constructing the base with `set` would make the timer read
		** expired the instant it was armed. */
		CDTimerClass(unsigned int set=0)
			: Started((unsigned int)Timer()), DelayTime(set), WasStarted(false) {}
		CDTimerClass(NoInitClass const &)
			: Started(0), DelayTime(0), WasStarted(false) {}

		unsigned int Value(void) const {
			unsigned int remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				unsigned int value = (unsigned int)Timer() - Started;
				if (value < remain) {
					return(remain - value);
				}
				return(0);
			}
			return(remain);
		}

		operator unsigned int (void) const {return(Value());};

		unsigned int operator () (void) const {return(Value());};

		void Stop(void) {
			if (Started != 0xFFFFFFFFU) {
				DelayTime = Value();
				Started = 0xFFFFFFFFU;
			}
		}

		void Start(void) {
			WasStarted = true;
			if (Started == 0xFFFFFFFFU) {
				Started = (unsigned int)Timer();
			}
		}

		bool Is_Active(void) const {return(Started != 0xFFFFFFFFU);};

		bool Was_Started(void) const {return(WasStarted);};

	private:
		T Timer;					// The clock tag; it carries no state.
		unsigned int Started;	// Tick the countdown was armed at, or the sentinel.
		unsigned int DelayTime;	// Ticks remaining before the countdown expires.
		bool WasStarted;			// Has the countdown ever been started?
};

/* `DEFINES.H:3348`'s EVA voice enumeration, narrowed to the only value the
** unit names. It stays `char`-sized: four of them are members of `SuperClass`. */
typedef enum VoxType : char {
	VOX_NONE=-1
} VoxType;

/* `FIXED.H:81`'s fixed-point number, narrowed to the three reached spellings.
** The shipped storage is a union of one `unsigned int` and two `unsigned
** short`s; every reached operation works on the integer, so only the integer is
** carried, and the constructors write the value that union composition would
** produce (`Whole` in the high half, `Fraction` zero on the shipped
** little-endian target). */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		/* `fixed(int value)`'s reached path: `Fraction = 0`, `Whole = value`. */
		fixed(int value) : Raw(((unsigned int)(unsigned short)value) << 16) {}

		/* `FIXED.H`'s declared (numerator, denominator) constructor, body from
		** `FIXED.CPP:56-63`: a zero denominator answers zero, and the product is
		** taken in 64 bits before the divide. */
		fixed(int numerator, int denominator)
			: Raw(denominator == 0 ? 0U
				: (unsigned int)(((unsigned long long)numerator * PRECISION) / denominator)) {}

		/* `operator unsigned`, body verbatim: round to the nearest whole. */
		operator unsigned int (void) const {
			return(unsigned int)(((unsigned long long)Raw + (PRECISION>>1)) / PRECISION);
		}

		/* `operator *= (fixed)`, body verbatim. */
		fixed & operator *= (fixed const & rvalue) {
			Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);
			return(*this);
		}

		/* The two operators the shipped friend `*` is built from. */
		const fixed operator * (fixed const & rvalue) const {return(fixed(*this) *= rvalue);}
		friend const int operator * (int lvalue, fixed const & rvalue) {return(fixed(lvalue) * rvalue);}

	private:
		unsigned int Raw;
};

/* `JSHELL.H:142`'s minimum, spelled non-template: this unit instantiates it for
** `int` exactly once, the stage clamp. Body is the shipped one. */
inline int min(int value1, int value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

/* `FUNCTION.H:478`'s EVA voice. The shipped spelling also carries a house and a
** coordinate; the unit passes only the voice, so the closure is the one
** argument. The definition is the recorder in `superstub.cpp`. */
void Speak(VoxType voice);

#endif
