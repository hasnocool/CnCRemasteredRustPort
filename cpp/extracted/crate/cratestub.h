#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `crate.cpp` needs from the object model.
//
// `REDALERT/CRATE.CPP` is `CrateClass`: four out-of-line members that place a
// crate on the map, pick it up, and arm the regeneration timer. It includes
// `function.h`, the umbrella that pulls in the whole object model, and measured
// the unit's live lines reach three foreign classes and two globals:
//
//   * `Map` (`MapClass`) -- `In_Radar`, `operator[]`, `Pick_Random_Location`,
//     `Nearby_Location`;
//   * `CellClass` -- the reached fields `Overlay`/`OverlayData`, and the reached
//     members `Is_Clear_To_Build` and `Redraw_Objects` (both out of line in
//     `CELL.CPP` in the shipped tree);
//   * `OverlayClass` -- `class OverlayClass : public ObjectClass`, reached only
//     through `new OverlayClass(type, cell)`, whose reached effect is
//     `OverlayClass::Mark`'s cell write;
//   * `Rule` (`RulesClass`) -- the reached fields `CrateTime` and
//     `WaterCrateChance`;
//   * `ScenarioInit`, `Frame`, `Random_Pick`, `Percent_Chance` and
//     `TICKS_PER_MINUTE`.
//
// Every one of those is flattened to the members the unit actually reaches; the
// screens, the object pool, `ObjectClass` and the rest of `MapClass`'s 2,293
// lines are not carried. The `CDTimerClass<FrameTimerClass>` the crate's header
// declares is supplied with the half of `FTIMER.H` the four members use
// (constructors, `Start`, `Stop`, `Value`, the `unsigned long` conversion), and
// its counters are pinned to the Win32 `unsigned long` width.
//
// Two stub policies are deliberate, and both are declared rather than hidden:
//
//   * `CellClass::Is_Clear_To_Build`/`Is_Clear_To_Move` reduce to the shipped
//     "an overlay blocks, otherwise the locomotion's terrain flag decides"
//     shape, with the terrain flag carried by the cell's `ClearFoot`/
//     `ClearFloat` bytes. The unit's own decisions are what the harness
//     compares; the terrain table is not this unit.
//   * `Nearby_Location` is the shipped radius scan, verbatim, over those two
//     flags, and `Pick_Random_Location` is the shipped two-coordinate pick over
//     a declared deterministic generator, so both sides consume the same
//     sequence.
//
// Widths: `CELL` is the shipped signed short (`DEFINES.H:557`), `OverlayType`
// and `SpeedType` are the shipped `char` enums, `fixed` is the shipped
// 16.16 value, `Frame` is the shipped four-byte `long`, and the timer's
// counters are four-byte unsigned.
#ifndef CRATESTUB_H
#define CRATESTUB_H

#include <stdint.h>

/* `DEFINES.H:557`: `typedef signed short CELL`, four bytes wide only in the
** uses the unit makes; pinned to the shipped 16 bits here. */
typedef int16_t CELL;

/* `DEFINES.H:3123-3124`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:514-516`. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

/* `DEFINES.H:3137-3144`: the shipped `char` enum. The crate's whole overlay
** choice is made through it, so the order is pinned. */
typedef enum SpeedType : signed char {
	SPEED_NONE=-1,

	SPEED_FOOT,					// Bipedal.
	SPEED_TRACK,				// Tracked locomotion.
	SPEED_WHEEL,				// Balloon tires.
	SPEED_WINGED,				// Lifter's, 'thopters, and rockets.
	SPEED_FLOAT,				// Ships.

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

/* `DEFINES.H:1523-1550`: the shipped `char` enum, in the shipped order. The
** crate names four of the enumerators (`OVERLAY_NONE`, `OVERLAY_WOOD_CRATE`,
** `OVERLAY_STEEL_CRATE`, `OVERLAY_WATER_CRATE`); the rest are carried so their
** numbers are the shipped ones rather than renumbered. */
typedef enum OverlayType : signed char {
	OVERLAY_NONE=-1,
	OVERLAY_SANDBAG_WALL,	// Piled sandbags.
	OVERLAY_CYCLONE_WALL,	// Chain-link fence.
	OVERLAY_BRICK_WALL,		// Solid concrete wall.
	OVERLAY_BARBWIRE_WALL,	// Barbed-wire wall.
	OVERLAY_WOOD_WALL,		// Wooden fence.
	OVERLAY_GOLD1,
	OVERLAY_GOLD2,
	OVERLAY_GOLD3,
	OVERLAY_GOLD4,
	OVERLAY_GEMS1,
	OVERLAY_GEMS2,
	OVERLAY_GEMS3,
	OVERLAY_GEMS4,
	OVERLAY_V12,				// Haystacks
	OVERLAY_V13,				// Haystack
	OVERLAY_V14,				// Wheat field
	OVERLAY_V15,				// Fallow field
	OVERLAY_V16,				//	Corn field
	OVERLAY_V17,				// Celery field
	OVERLAY_V18,				// Potato field
	OVERLAY_FLAG_SPOT,		// Flag start location.
	OVERLAY_WOOD_CRATE,		// Wooden goodie crate.
	OVERLAY_STEEL_CRATE,		//	Steel goodie crate.
	OVERLAY_FENCE,				// New fangled fence.
	OVERLAY_WATER_CRATE,		//	Water goodie crate.

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

/* `FTIMER.H`'s no-initialise tag. The crate's constructor chains to
** `CDTimerClass<FrameTimerClass>(NoInitClass())`, and `Init` immediately stops
** the timer, so the tag's body is what matters. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `FIXED.H:81`'s `fixed`, flattened to the members the crate reaches: the
** constructor from a whole number, the numerator/denominator constructor the
** shipped `RulesClass` uses, the conversion to `unsigned`, and the two ways of
** writing `fixed * int` / `int * fixed` that the timer interval and the water
** chance are computed with. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		fixed(void) : Raw(0) {}

		fixed(int value) : Raw((unsigned int)value << 16) {}

		fixed(int numerator, int denominator)
		{
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
				                     / denominator);
			}
		}

		operator unsigned(void) const
		{
			return (unsigned)(((unsigned long long)Raw + (PRECISION >> 1)) / PRECISION);
		}

		const fixed operator * (fixed const & rvalue) const
		{
			fixed result;
			result.Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw)
			                            / PRECISION);
			return (result);
		}

		int operator * (int rvalue) const
		{
			fixed result(*this);
			result.Raw *= (unsigned int)rvalue;
			return ((int)(unsigned)result);
		}

		friend int operator * (int lvalue, fixed const & rvalue)
		{
			return (fixed(lvalue) * rvalue);
		}

	private:
		unsigned int Raw;
};

/* `RULES.H:229,632`, flattened to the two fields the crate reads. The shipped
** defaults are `CrateTime(10)` and `WaterCrateChance(".2")`
** (`RULES.CPP:122,203`). */
class RulesClass {
	public:
		fixed CrateTime;
		fixed WaterCrateChance;

		RulesClass(void) : CrateTime(10), WaterCrateChance(1, 5) {}
};

/* `EXTERNS.H:315`, `GLOBALS.CPP:471`. */
extern int ScenarioInit;

/* `RULES.H`'s global, defined by `GLOBALS.CPP` in the shipped tree. */
extern RulesClass Rule;

/* `JSHELL.H:342`'s frame clock, `extern long Frame`, pinned to four bytes. */
extern int32_t Frame;

/* The deterministic stand-in for `Scen.RandomNumber`. The shipped generator is
** the scenario's; the unit's decisions are compared, so both sides consume the
** same declared sequence. */
extern uint32_t RandomSeed;

/* `JSHELL.H:342-347`. */
class FrameTimerClass
{
	public:
		int operator () (void) const {return (int)Frame;};
		operator int (void) const {return (int)Frame;};
};

/* `FTIMER.H:512-760`'s `CDTimerClass<T>`, flattened to the four members the
** crate reaches. The shipped `BasicTimerClass` base's only state is `Started`
** and its only operation is `Timer() - Started`; both live here. The `NoInit`
** constructor leaves the shipped fields alone; it stops the timer at zero
** instead, so both sides of the differential start from the same bytes (the
** game's `Crates` array is zero-initialised before construction, and the
** shipped constructor is immediately followed by `Init()`, whose only effect
** on a fresh timer is `Stop()`). The `set` constructor is the shipped body:
** `BasicTimerClass<T>(0)` sets `Started = Timer()`, and `DelayTime = set`. */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0)
			: DelayTime((uint32_t)set)
			, Started((uint32_t)(int)Timer())
			, WasStarted(false)
		{}

		CDTimerClass(NoInitClass const & x)
			: DelayTime(0)
			, Started(0xFFFFFFFFU)
			, WasStarted(false)
		{
			(void)x;
		}

		uint32_t Value(void) const
		{
			uint32_t remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				uint32_t value = (uint32_t)((int)Timer() - (int)Started);
				if (value < remain) {
					return (remain - value);
				} else {
					return (0);
				}
			}
			return (remain);
		}

		operator cnc_ulong(void) const {return (Value());}

		void Stop(void)
		{
			if (Started != 0xFFFFFFFFU) {
				DelayTime = Value();
				Started = 0xFFFFFFFFU;
			}
		}

		void Start(void)
		{
			WasStarted = true;
			if (Started == 0xFFFFFFFFU) {
				Started = (uint32_t)Timer();
			}
		}

		bool Is_Active(void) const {return (Started != 0xFFFFFFFFU);}

	private:
		T Timer;
		uint32_t DelayTime;
		uint32_t Started;
		bool WasStarted;

	public:
		/* The harness reads the countdown without a game frame. */
		uint32_t Delay(void) const {return (DelayTime);}
		bool Was_Started(void) const {return (WasStarted);}
		void Set_Delay(uint32_t value) {DelayTime = value;}
		void Set_Started(uint32_t value) {Started = value;}
};

/* `INLINE.H:952,976`: `Random_Pick` and `Percent_Chance`, over the declared
** generator. `Scen.RandomNumber` is the scenario's, not this unit's. */
inline uint32_t Crate_Random_Next(void)
{
	RandomSeed = RandomSeed * 1664525U + 1013904223U;
	return (RandomSeed >> 8);
}

inline int Random_Pick(int a, int b)
{
	if (b < a) {
		int t = a;
		a = b;
		b = t;
	}
	return (a + (int)(Crate_Random_Next() % (uint32_t)(b - a + 1)));
}

inline bool Percent_Chance(int percent)
{
	return ((int)(Crate_Random_Next() % 100U) < percent);
}

/* `INLINE.H:336,356` and `XY_Cell`: a cell packs two 7-bit coordinates into
** the shipped 16-bit `CELL`. */
inline int Cell_X(CELL cell)
{
	return ((int)(((uint16_t)cell) & 0x7FU));
}

inline int Cell_Y(CELL cell)
{
	return ((int)((((uint16_t)cell) >> 7) & 0x7FU));
}

inline CELL XY_Cell(int x, int y)
{
	return ((CELL)((x & 0x7F) | ((y & 0x7F) << 7)));
}

class MapClass;

/* `CELL.H:46`'s `CellClass`, flattened to the reached fields and the two
** reached methods. `Is_Clear_To_Build` is `CELL.CPP:460-...`'s shape: the
** shipped `ScenarioInit` shortcut, the overlay check, then the locomotion's
** terrain cost. The terrain cost is a declared per-cell flag here. */
class CellClass {
	public:
		CellClass(void)
			: Overlay(OVERLAY_NONE)
			, OverlayData(0)
			, Smudge(0)
			, IsFlagged(0)
			, ClearFoot(1)
			, ClearFloat(1)
			, RedrawCount(0)
		{}

		bool Is_Clear_To_Build(SpeedType loco = SPEED_TRACK) const
		{
			if (ScenarioInit) return (true);
			if (Overlay != OVERLAY_NONE) return (false);
			if (loco == SPEED_FLOAT) return (ClearFloat != 0);
			return (ClearFoot != 0);
		}

		bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry,
		                      bool ignorevehicles, int zone=-1, int check=0) const
		{
			(void)ignoreinfantry;
			(void)ignorevehicles;
			(void)zone;
			(void)check;
			if (Overlay != OVERLAY_NONE) return (false);
			if (loco == SPEED_FLOAT) return (ClearFloat != 0);
			return (ClearFoot != 0);
		}

		/* `CELL.CPP:378-...`'s shape: flag the icon for redraw. The shipped
		** body also walks the cell's occupiers; this unit has none and the
		** harness observes the call itself. */
		void Redraw_Objects(bool forced=false)
		{
			(void)forced;
			RedrawCount++;
		}

		OverlayType Overlay;
		unsigned char OverlayData;

		/* The shipped `Smudge` byte and the `IsFlagged` bit `Nearby_Location`
		** tests; `Nearby_Location` is called with `checkflagged` false by this
		** unit, so `IsFlagged` is only carried for the shipped spelling. */
		unsigned char Smudge;
		unsigned char IsFlagged;

		/* The terrain cost the two clearance predicates reduce to. */
		unsigned char ClearFoot;
		unsigned char ClearFloat;

		/* The differential harness's observation of `Redraw_Objects`. */
		int RedrawCount;
};

/* `MAP.H:41`'s `MapClass`, flattened to the four members the crate calls plus
** the reached map geometry. */
class MapClass {
	public:
		MapClass(void)
			: MapCellX(0)
			, MapCellY(0)
			, MapCellWidth(MAP_CELL_W)
			, MapCellHeight(MAP_CELL_H)
			, PickRandomCalls(0)
			, NearbyCalls(0)
		{}

		/* `MAP.CPP:655-674`, verbatim over `Cell_X`/`Cell_Y`. */
		bool In_Radar(CELL cell) const
		{
			if ((uint32_t)cell > (uint32_t)MAP_CELL_TOTAL) return (false);
			if ((uint32_t)(Cell_X(cell) - MapCellX) >= (uint32_t)MapCellWidth) return (false);
			if ((uint32_t)(Cell_Y(cell) - MapCellY) >= (uint32_t)MapCellHeight) return (false);
			return (true);
		}

		/* `MAP.H:120-123`. */
		CellClass & operator [] (CELL cell) {return (Cells[(uint16_t)cell]);}
		CellClass const & operator [] (CELL cell) const {return (Cells[(uint16_t)cell]);}

		/* `MAP.CPP:2196-2202`, verbatim over the declared generator. */
		CELL Pick_Random_Location(void)
		{
			PickRandomCalls++;
			int x = MapCellX + Random_Pick(0, MapCellWidth - 1);
			int y = MapCellY + Random_Pick(0, MapCellHeight - 1);
			return (XY_Cell(x, y));
		}

		/* `MAP.CPP:1696-1775`, the shipped radius scan and its ten-cell
		** `topten` buffer, over the reduced clearance predicate. */
		CELL Nearby_Location(CELL cell, SpeedType speed, int zone=-1,
		                     int check=0, bool checkflagged=false,
		                     int locationmod=0)
		{
			NearbyCalls++;
			CELL topten[10];
			int count = 0;
			int xx = Cell_X(cell);
			int yy = Cell_Y(cell);

			int left = MapCellX;
			int right = MapCellX + MapCellWidth - 1;
			int top = MapCellY;
			int bottom = MapCellY + MapCellHeight - 1;

			for (int radius = 0; radius < MAP_CELL_W; radius++) {
				CELL newcell;
				CellClass const * cellptr;

				for (int x = xx-radius; x <= xx+radius; x++) {
					if (x >= left && x <= right) {
						int y = yy-radius;
						if (y >= top) {
							newcell = XY_Cell(x, y);
							cellptr = &(*this)[newcell];
							if (In_Radar(newcell) && cellptr->Is_Clear_To_Move(speed, false, false, zone, check) && (!checkflagged || !cellptr->IsFlagged)) {
								topten[count++] = newcell;
							}
						}
						if (count == 10) break;

						y = yy+radius;
						if (y <= bottom) {
							newcell = XY_Cell(x, y);
							cellptr = &(*this)[newcell];
							if (In_Radar(newcell) && cellptr->Is_Clear_To_Move(speed, false, false, zone, check) && (!checkflagged || !cellptr->IsFlagged)) {
								topten[count++] = newcell;
							}
						}
						if (count == 10) break;
					}
				}

				if (count == 10) break;

				for (int y = yy-radius; y <= yy+radius; y++) {
					if (y >= top && y <= bottom) {
						int x = xx-radius;
						if (x >= left) {
							newcell = XY_Cell(x, y);
							cellptr = &(*this)[newcell];
							if (In_Radar(newcell) && cellptr->Is_Clear_To_Move(speed, false, false, zone, check) && (!checkflagged || !cellptr->IsFlagged)) {
								topten[count++] = newcell;
							}
						}
						if (count == 10) break;

						x = xx+radius;
						if (x <= right) {
							newcell = XY_Cell(x, y);
							cellptr = &(*this)[newcell];
							if (In_Radar(newcell) && cellptr->Is_Clear_To_Move(speed, false, false, zone, check) && (!checkflagged || !cellptr->IsFlagged)) {
								topten[count++] = newcell;
							}
						}
						if (count == 10) break;
					}
				}

				if (count > 0) break;
			}

			if (count > 0) {
				return (topten[(Frame+locationmod) % count]);
			}
			return (0);
		}

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;

		int PickRandomCalls;
		int NearbyCalls;

		CellClass Cells[MAP_CELL_TOTAL];
};

/* `EXTERNS.H:187-191`'s global, whatever its `SCENARIO_EDITOR` flavour is; the
** reached members are `MapClass`'s. */
extern MapClass Map;

/* `OVERLAY.H:46`'s `class OverlayClass : public ObjectClass`, flattened to the
** constructor the crate invokes and the reached effect of
** `OverlayClass::Mark` (`OVERLAY.CPP:200-240`): mark the overlay down on the
** cell when the cell is clear for the overlay's locomotion. */
class OverlayClass {
	public:
		OverlayClass(OverlayType type, CELL pos=-1)
		{
			if (pos != -1) {
				CellClass * cellptr = &Map[pos];
				bool clear;

				if (!ScenarioInit) {
					if (type == OVERLAY_WATER_CRATE) {
						clear = cellptr->Is_Clear_To_Move(SPEED_FLOAT, false, false);
					} else {
						if (type == OVERLAY_STEEL_CRATE || type == OVERLAY_WOOD_CRATE) {
							clear = cellptr->Is_Clear_To_Move(SPEED_TRACK, false, false);
						} else {
							clear = cellptr->Is_Clear_To_Move(SPEED_TRACK, true, true);
						}
					}
				} else {
					clear = true;
				}

				if ((ScenarioInit || cellptr->Overlay == OVERLAY_NONE) && clear) {
					cellptr->Overlay = type;
					cellptr->OverlayData = 0;
					cellptr->Redraw_Objects();
				}
			}
		}
};

#endif
