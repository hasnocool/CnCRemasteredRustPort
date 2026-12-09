// The closure `bar.cpp` needs from the object model.
//
// `REDALERT/BAR.CPP` is `ProgressBarClass`: a filled/background bargraph with an
// optional outline. It includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **71 own live lines** and reaches
// exactly one class of its own, `ProgressBarClass`; there is no base class to
// flatten. What the live lines reach through the umbrella is:
//
//   * `fixed` -- the shipped `FIXED.H` value, of which the unit uses the two
//     constructors, `operator unsigned`, `operator * (int)`, `operator -` and
//     `operator >=`. The class is 245 lines; this closure carries the members
//     the unit uses and no more, with the `(int, int)` constructor transcribed
//     body-verbatim from `REDALERT/FIXED.CPP:56-63`.
//   * `Hide_Mouse` / `Show_Mouse` -- `WIN32LIB/MOUSE.H:114-115`.
//   * `LogicPage` -- `WIN32LIB/DRAWBUFF.H:62`'s `GraphicViewPortClass *`, whose
//     `Fill_Rect` and `Draw_Line` are `WIN32LIB/GBUFFER.H:297-299`.
//
// The drawing is not this unit's arithmetic. The display calls are declared
// here and defined as recorders for the C++ side in the differential harness
// and for the Rust side in `rust/cnc_bar/src/lib.rs`, so the painted arguments
// are observable without a screen.
//
// Widths: `fixed` stores one `unsigned int` (32 bits), as the shipped class
// does on the Win32 target and on this host. `CurrentValue`/`LastDisplayCurrent`
// are therefore four bytes each.
#ifndef BARSTUB_H
#define BARSTUB_H

// `WWSTD.H`'s `ColorType`, first entry; only its width matters here.
typedef unsigned char ColorType;

// `FIXED.H:82-176`, narrowed to the members `bar.cpp` reaches.
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		// The default constructor must not touch the data members in any way.
		fixed(void) {}

		// Copy constructor.
		fixed(fixed const & rvalue) {Data.Raw = rvalue.Data.Raw;}

		// `FIXED.CPP:56-63`, body verbatim.
		fixed(int numerator, int denominator)
		{
			if (denominator == 0) {
				Data.Raw = 0U;
			} else {
				Data.Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
				                          / denominator);
			}
		}

		// Conversion constructor to get fixed point from integer.
		fixed(int value) {Data.Composite.Fraction = 0U;Data.Composite.Whole = (unsigned short)value;}

		// Convert to integer when implicitly required.
		operator unsigned (void) const
		{
			return (unsigned)(((unsigned long long)Data.Raw + (PRECISION >> 1)) / PRECISION);
		}

		fixed & operator -= (fixed const & rvalue)
		{
			Data.Raw -= rvalue.Data.Raw;
			return (*this);
		}

		fixed & operator *= (int rvalue)
		{
			Data.Raw *= (unsigned int)rvalue;
			return (*this);
		}

		const fixed operator * (int rvalue) const {return fixed(*this) *= rvalue;}
		const fixed operator - (fixed const & rvalue) const {return fixed(*this) -= rvalue;}

		bool operator >= (fixed const & rvalue) const {return (Data.Raw >= rvalue.Data.Raw);}

	private:
		union {
			unsigned int Raw;
			struct {
				unsigned short Fraction;
				unsigned short Whole;
			} Composite;
		} Data;
};

// `WIN32LIB/GBUFFER.H:297-299`'s display surface, narrowed to the two calls the
// bargraph makes. The bodies are recorders.
class GraphicViewPortClass
{
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
};

// `WIN32LIB/DRAWBUFF.H:62`.
extern GraphicViewPortClass *LogicPage;

// `WIN32LIB/MOUSE.H:114-115`, declared only.
void Hide_Mouse(void);
void Show_Mouse(void);

#endif
