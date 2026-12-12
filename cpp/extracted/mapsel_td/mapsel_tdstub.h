#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `mapsel_td.cpp` needs from the object model -- the Tiberian
// Dawn copy.
//
// `TIBERIANDAWN/MAPSEL.CPP` includes `function.h` (the umbrella) and
// `textblit.h`. Measured under shipped defines: 785 own live lines; the
// `*Class` set reached is CCFileClass, GraphicBufferClass,
// GraphicViewPortClass, MixFileClass, MultiStagePrintClass and
// ScorePrintClass. The chain is de-virtualised here:
//
//   * `GraphicBufferClass`/`GraphicViewPortClass` carry real pixel storage
//     (so `Bit_It_In_Scale`'s shuffle copy is the shipped arithmetic) plus
//     a recorder: every clear/blit/fill/new/delete is logged.
//   * The animation/mix/sample/palette/font layer, the keyboard and mouse,
//     the theme/options/blit-list singletons and the player/scenario
//     globals are scripted recorders in `mapsel_tdstub.cpp` (C++) and in
//     the translated stub (Rust). `IRandom` is a fixed LCG here so both
//     sides shuffle identically; the shipped `IRandom` body is not this
//     unit's arithmetic.
//   * `Alloc_Object` registers `ScorePrintClass` objects in `ScoreObjs`
//     (the shipped list `Print_Statistics` waits on); each
//     `Call_Back_Delay` retires the oldest score object, which is the
//     scripted lifetime both sides share.
//
// Shipped values pinned here, from the Tiberian Dawn headers: colors
// `TBLACK` 0 .. `BLACK` 12 (`WIN32LIB/WWSTD.H`); `HOUSE_GOOD` 0
// (`DEFINES.H`); `SCEN_DIR_EAST` 0 / `SCEN_DIR_WEST` 1 and
// `SCEN_VAR_A` 0.. (`DEFINES.H`); `THEME_NONE` -1, `THEME_MAP1` 36
// (`DEFINES.H`); `TIMER_SECOND` 60, `FADE_PALETTE_MEDIUM`
// `TIMER_SECOND/4` (`DEFINES.H`); `MAXSCOREOBJS` 8 (`DEFINES.H`);
// `WINDOW_MAIN` 0 (`DEFINES.H`); `SHAPE_WIN_REL` 0x10, `SHAPE_CENTER`
// 0x20 (`WIN32LIB/SHAPE.H`); `WSA_OPEN_FROM_MEM` 0, `WSA_OPEN_TO_PAGE`
// `WSA_OPEN_DIRECT` 2 (`WIN32LIB/WSA.H`); `KN_LMOUSE` 0x1001
// (`WIN32LIB/KEYBOARD.H`: `VK_LBUTTON` 1 | `WWKEY_VK_BIT` 0x1000); the
// `TXT_*` ids from `CONQUER.H` (`TXT_MAP_NEXT_MISS2` is only referenced
// under `#if (GERMAN | FRENCH)`, never shipped English, so it is pinned
// to 0 and never compiled).

#ifndef MAPSEL_TD_STUB_H
#define MAPSEL_TD_STUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

typedef enum ColorType {
	TBLACK = 0,
	PURPLE,
	CYAN,
	GREEN,
	LTGREEN,
	YELLOW,
	PINK,
	BROWN,
	RED,
	LTCYAN,
	LTBLUE,
	BLUE,
	BLACK,
	GREY,
	LTGREY,
	WHITE
} ColorType;

typedef enum HousesType {
	HOUSE_NONE = -1,
	HOUSE_GOOD = 0,
	HOUSE_BAD = 1,
	HOUSE_NEUTRAL = 2,
	HOUSE_JP = 3,
	HOUSE_MULTI1 = 4,
	HOUSE_MULTI2 = 5,
	HOUSE_MULTI3 = 6,
	HOUSE_MULTI4 = 7,
	HOUSE_MULTI5 = 8,
	HOUSE_MULTI6 = 9,
	HOUSE_COUNT = 10,
	HOUSE_FIRST = HOUSE_GOOD
} HousesType;

typedef enum ScenarioDirType {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST = 0,
	SCEN_DIR_WEST = 1,
	SCEN_DIR_COUNT = 2,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarType {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A = 0,
	SCEN_VAR_B = 1,
	SCEN_VAR_C = 2,
	SCEN_VAR_D = 3,
	SCEN_VAR_COUNT = 4,
	SCEN_VAR_LOSE = 5,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef enum ThemeType {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_AIRSTRIKE = 0,
	THEME_80MX,
	THEME_CHRG,
	THEME_CREP,
	THEME_DRIL,
	THEME_DRON,
	THEME_FIST,
	THEME_RECON,
	THEME_VOICE,
	THEME_HEAVYG,
	THEME_J1,
	THEME_JDI_V2,
	THEME_RADIO,
	THEME_RAIN,
	THEME_AOI,
	THEME_CCTHANG,
	THEME_DIE,
	THEME_FWP,
	THEME_IND,
	THEME_IND2,
	THEME_JUSTDOIT,
	THEME_LINEFIRE,
	THEME_MARCH,
	THEME_MECHMAN,
	THEME_NOMERCY,
	THEME_OTP,
	THEME_PROWL,
	THEME_PRP,
	THEME_ROUT,
	THEME_HEART,
	THEME_STOPTHEM,
	THEME_TROUBLE,
	THEME_WARFARE,
	THEME_BFEARED,
	THEME_IAM,
	THEME_WIN1,
	THEME_MAP1,
	THEME_VALKYRIE,
	THEME_COUNT,
	THEME_LAST = THEME_BFEARED,
	THEME_FIRST = 0
} ThemeType;

typedef enum WSAOpenType {
	WSA_OPEN_FROM_MEM = 0,
	WSA_OPEN_TO_PAGE = 2
} WSAOpenType;

typedef enum GBC_Enum {
	GBC_NONE = 0
} GBC_Enum;

#define TIMER_SECOND 60
#define FADE_PALETTE_MEDIUM (TIMER_SECOND/4)
#define MAXSCOREOBJS 8
#define WINDOW_MAIN 0
#define SHAPE_WIN_REL 0x0010
#define SHAPE_CENTER 0x0020
#define KN_LMOUSE 0x1001
#define TXT_MAP_NEXT_MISS2 0

#define TXT_ANALYZING 743
#define TXT_ENHANCING_IMAGE 748
#define TXT_ENHANCING_IMAGE_DATA 744
#define TXT_ESTABLISHING_TRADITIONAL_BOUNDARIES 746
#define TXT_FOR_VISUAL_REFERENCE 747
#define TXT_ISOLATING_OPERATIONAL_THEATER 745
#define TXT_MAP_A00 374
#define TXT_MAP_A01 375
#define TXT_MAP_A02 376
#define TXT_MAP_A03 377
#define TXT_MAP_A04 378
#define TXT_MAP_A05 379
#define TXT_MAP_A06 380
#define TXT_MAP_A07 381
#define TXT_MAP_A08 382
#define TXT_MAP_A09 383
#define TXT_MAP_A10 384
#define TXT_MAP_A11 385
#define TXT_MAP_A12 386
#define TXT_MAP_A13 387
#define TXT_MAP_A14 388
#define TXT_MAP_A15 389
#define TXT_MAP_A16 390
#define TXT_MAP_ARMY0 565
#define TXT_MAP_ARMY1 566
#define TXT_MAP_ARMY2 567
#define TXT_MAP_ARMY3 568
#define TXT_MAP_ARMY4 569
#define TXT_MAP_ARMY5 570
#define TXT_MAP_C00 391
#define TXT_MAP_C01 392
#define TXT_MAP_C02 393
#define TXT_MAP_C03 394
#define TXT_MAP_C04 395
#define TXT_MAP_C05 396
#define TXT_MAP_C06 397
#define TXT_MAP_C07 398
#define TXT_MAP_C08 399
#define TXT_MAP_C09 400
#define TXT_MAP_C10 401
#define TXT_MAP_C11 402
#define TXT_MAP_C12 403
#define TXT_MAP_C13 404
#define TXT_MAP_C14 405
#define TXT_MAP_C15 406
#define TXT_MAP_C16 407
#define TXT_MAP_C17 408
#define TXT_MAP_C18 409
#define TXT_MAP_C19 410
#define TXT_MAP_C20 411
#define TXT_MAP_C21 412
#define TXT_MAP_C22 413
#define TXT_MAP_C23 414
#define TXT_MAP_C24 415
#define TXT_MAP_C25 416
#define TXT_MAP_C26 417
#define TXT_MAP_C27 418
#define TXT_MAP_C28 419
#define TXT_MAP_C29 420
#define TXT_MAP_C30 421
#define TXT_MAP_C31 422
#define TXT_MAP_C32 423
#define TXT_MAP_C33 424
#define TXT_MAP_C34 425
#define TXT_MAP_C35 426
#define TXT_MAP_CLICK2 576
#define TXT_MAP_COUNTRYNAME0 518
#define TXT_MAP_COUNTRYNAME1 519
#define TXT_MAP_COUNTRYNAME10 528
#define TXT_MAP_COUNTRYNAME11 529
#define TXT_MAP_COUNTRYNAME12 530
#define TXT_MAP_COUNTRYNAME13 531
#define TXT_MAP_COUNTRYNAME14 532
#define TXT_MAP_COUNTRYNAME15 533
#define TXT_MAP_COUNTRYNAME16 534
#define TXT_MAP_COUNTRYNAME17 535
#define TXT_MAP_COUNTRYNAME18 536
#define TXT_MAP_COUNTRYNAME19 537
#define TXT_MAP_COUNTRYNAME2 520
#define TXT_MAP_COUNTRYNAME20 538
#define TXT_MAP_COUNTRYNAME21 539
#define TXT_MAP_COUNTRYNAME22 540
#define TXT_MAP_COUNTRYNAME23 541
#define TXT_MAP_COUNTRYNAME24 542
#define TXT_MAP_COUNTRYNAME25 543
#define TXT_MAP_COUNTRYNAME26 544
#define TXT_MAP_COUNTRYNAME27 545
#define TXT_MAP_COUNTRYNAME28 546
#define TXT_MAP_COUNTRYNAME29 547
#define TXT_MAP_COUNTRYNAME3 521
#define TXT_MAP_COUNTRYNAME30 548
#define TXT_MAP_COUNTRYNAME31 549
#define TXT_MAP_COUNTRYNAME32 550
#define TXT_MAP_COUNTRYNAME33 551
#define TXT_MAP_COUNTRYNAME34 552
#define TXT_MAP_COUNTRYNAME4 522
#define TXT_MAP_COUNTRYNAME5 523
#define TXT_MAP_COUNTRYNAME6 524
#define TXT_MAP_COUNTRYNAME7 525
#define TXT_MAP_COUNTRYNAME8 526
#define TXT_MAP_COUNTRYNAME9 527
#define TXT_MAP_GDI 500
#define TXT_MAP_GDISTAT0 506
#define TXT_MAP_GDISTAT1 507
#define TXT_MAP_GDISTAT2 508
#define TXT_MAP_GDISTAT3 509
#define TXT_MAP_GDISTAT4 510
#define TXT_MAP_GDISTAT5 511
#define TXT_MAP_GDISTAT6 512
#define TXT_MAP_GDP00 427
#define TXT_MAP_GDP01 428
#define TXT_MAP_GDP02 429
#define TXT_MAP_GDP03 430
#define TXT_MAP_GDP04 431
#define TXT_MAP_GDP05 432
#define TXT_MAP_GDP06 433
#define TXT_MAP_GDP07 434
#define TXT_MAP_GDP08 435
#define TXT_MAP_GDP09 436
#define TXT_MAP_GDP10 437
#define TXT_MAP_GDP11 438
#define TXT_MAP_GDP12 439
#define TXT_MAP_GDP13 440
#define TXT_MAP_GDP14 441
#define TXT_MAP_GDP15 442
#define TXT_MAP_GDP16 443
#define TXT_MAP_GDP17 444
#define TXT_MAP_GDP18 445
#define TXT_MAP_GDP19 446
#define TXT_MAP_GDP20 447
#define TXT_MAP_GDP21 448
#define TXT_MAP_GDP22 449
#define TXT_MAP_GDP23 450
#define TXT_MAP_GDP24 451
#define TXT_MAP_GDP25 452
#define TXT_MAP_GDP26 453
#define TXT_MAP_GDP27 454
#define TXT_MAP_GDP28 455
#define TXT_MAP_GDP29 456
#define TXT_MAP_GOVT0 553
#define TXT_MAP_GOVT1 554
#define TXT_MAP_GOVT10 563
#define TXT_MAP_GOVT11 564
#define TXT_MAP_GOVT2 555
#define TXT_MAP_GOVT3 556
#define TXT_MAP_GOVT4 557
#define TXT_MAP_GOVT5 558
#define TXT_MAP_GOVT6 559
#define TXT_MAP_GOVT7 560
#define TXT_MAP_GOVT8 561
#define TXT_MAP_GOVT9 562
#define TXT_MAP_LMH0 577
#define TXT_MAP_LMH1 578
#define TXT_MAP_LMH2 579
#define TXT_MAP_LOCATE 502
#define TXT_MAP_MILITARY0 571
#define TXT_MAP_MILITARY1 572
#define TXT_MAP_MILITARY2 573
#define TXT_MAP_MILITARY3 574
#define TXT_MAP_MILITARY4 575
#define TXT_MAP_NEXT_MISSION 503
#define TXT_MAP_NOD 501
#define TXT_MAP_NODSTAT0 513
#define TXT_MAP_NODSTAT1 514
#define TXT_MAP_NODSTAT2 515
#define TXT_MAP_NODSTAT3 516
#define TXT_MAP_NODSTAT4 517
#define TXT_MAP_P01 338
#define TXT_MAP_P02 339
#define TXT_MAP_P03 340
#define TXT_MAP_P04 341
#define TXT_MAP_P05 342
#define TXT_MAP_P06 343
#define TXT_MAP_P07 344
#define TXT_MAP_P08 345
#define TXT_MAP_P09 346
#define TXT_MAP_P10 347
#define TXT_MAP_P11 348
#define TXT_MAP_P12 349
#define TXT_MAP_P13 350
#define TXT_MAP_P14 351
#define TXT_MAP_P15 352
#define TXT_MAP_P16 353
#define TXT_MAP_P17 354
#define TXT_MAP_P18 355
#define TXT_MAP_P19 356
#define TXT_MAP_P20 357
#define TXT_MAP_P21 358
#define TXT_MAP_P22 359
#define TXT_MAP_P23 360
#define TXT_MAP_P24 361
#define TXT_MAP_P25 362
#define TXT_MAP_P26 363
#define TXT_MAP_P27 364
#define TXT_MAP_P28 365
#define TXT_MAP_P29 366
#define TXT_MAP_P30 367
#define TXT_MAP_P31 368
#define TXT_MAP_P32 369
#define TXT_MAP_P33 370
#define TXT_MAP_P34 371
#define TXT_MAP_P35 372
#define TXT_MAP_P36 373
#define TXT_MAP_PC00 457
#define TXT_MAP_PC01 458
#define TXT_MAP_PC02 459
#define TXT_MAP_PC03 460
#define TXT_MAP_PC04 461
#define TXT_MAP_PC05 462
#define TXT_MAP_PC06 463
#define TXT_MAP_PC07 464
#define TXT_MAP_PC08 465
#define TXT_MAP_PC10 467
#define TXT_MAP_PC11 468
#define TXT_MAP_PC12 469
#define TXT_MAP_PC13 470
#define TXT_MAP_PC14 471
#define TXT_MAP_PC15 472
#define TXT_MAP_PC16 473
#define TXT_MAP_PC17 474
#define TXT_MAP_PC18 475
#define TXT_MAP_PC19 476
#define TXT_MAP_PC20 477
#define TXT_MAP_PC21 478
#define TXT_MAP_PC22 479
#define TXT_MAP_PC23 480
#define TXT_MAP_PC24 481
#define TXT_MAP_PC25 482
#define TXT_MAP_PC26 483
#define TXT_MAP_PC27 484
#define TXT_MAP_PC28 485
#define TXT_MAP_PC29 486
#define TXT_MAP_PC30 487
#define TXT_MAP_PC31 488
#define TXT_MAP_PC32 489
#define TXT_MAP_PC33 490
#define TXT_MAP_PC34 491
#define TXT_MAP_PC35 492
#define TXT_MAP_PC36 493
#define TXT_MAP_PC37 494
#define TXT_MAP_PC38 495
#define TXT_MAP_PC39 496
#define TXT_MAP_PC40 497
#define TXT_MAP_PC41 498
#define TXT_MAP_PC42 499
#define TXT_MAP_SELECT 504
#define TXT_MAP_TO_ATTACK 505
#define TXT_READING_IMAGE_DATA 742

typedef int KeyNumType;

// The differential record. The layout is repeated verbatim in
// `mapsel_tdstub.cpp`, `cpp/harness/mapsel_td_diff.cpp` and the crate.
enum CNC_MapselTD_EventCode {
	EV_NewBuffer = 1,
	EV_DeleteBuffer,
	EV_Clear,
	EV_FillRect,
	EV_Blit,
	EV_BlitWhole,
	EV_PutPixel,
	EV_SetFont,
	EV_SetFontPalette,
	EV_SetPalette,
	EV_FadePalette,
	EV_IncreaseLum,
	EV_ReadInterpPal,
	EV_WriteInterpPal,
	EV_Interp2X,
	EV_PlaySample,
	EV_OpenAnim,
	EV_AnimateFrame,
	EV_CloseAnim,
	EV_Retrieve,
	EV_QueueSong,
	EV_NormalizeSound,
	EV_KeyboardClear,
	EV_AllocScore,
	EV_AllocMulti,
	EV_LoadUncompress,
	EV_CCDrawShape,
	EV_SetLogicPage,
	EV_FileRead,
	EV_EraseMouse,
	EV_BlitListClear,
	EV_HideMouse,
	EV_ShowMouse,
	EV_WaitVertBlank,
	EV_StopSpeaking,
	EV_IsSpeaking
};

struct CNC_MapselTD_Event {
	int Code;
	int A;
	int B;
	int C;
	int D;
	int E;
};

struct CNC_MapselTD_Record {
	int MouseStateCalls;
	int Overflow;
	int DelayCalls;
	cnc_long DelayTotal;
	int CallbackCalls;
	int KeyboardClears;
	int KeyboardChecks;
	int KeyboardGets;
	int EventsCount;
	CNC_MapselTD_Event Events[8192];
};

// `WIN32LIB/GBUFFER.H`'s viewport, as the module uses it.
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		GraphicViewPortClass(int w, int h);

		int Get_Width(void);
		int Get_Height(void);
		int Get_Pixel(int x, int y);
		void Put_Pixel(int x, int y, int color);
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
		void Clear(void);
		void Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h);
		void Blit(GraphicViewPortClass & dest);
		int Lock(void);
		void Unlock(void);

		int Width;
		int Height;
		unsigned char * Pixels;
		int CNC_ID;
};

// `WIN32LIB/GBUFFER.H`'s buffer.
class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int w, int h);
		GraphicBufferClass(int w, int h, void * buffer);
		GraphicBufferClass(int w, int h, GBC_Enum flags);
		~GraphicBufferClass(void);
};

// `CCFILE.H`'s file, narrowed to the name and the read.
class CCFileClass {
	public:
		CCFileClass(char const * name);
		void Read(void * buffer, int size);
		char Name[64];
};

class MixFileClass {
	public:
		static void const * Retrieve(char const * name);
};

// `WIN32LIB/KEYBOARD.H`'s statics.
class KeyboardClass {
	public:
		static void Clear(void);
		static int Check(void);
		static int Get(void);
};
typedef KeyboardClass Keyboard;

// `WIN32LIB/MOUSE.H`'s mouse.
class MouseClass {
	public:
		void Erase_Mouse(GraphicBufferClass * page, int forced);
};
extern MouseClass * WWMouse;

// `THEME.H`'s theme singleton.
class ThemeClass {
	public:
		void Queue_Song(int theme);
};
extern ThemeClass Theme;

// `OPTIONS.H`'s options singleton.
class OptionsClass {
	public:
		int Normalize_Sound(int volume);
};
extern OptionsClass Options;

// The blit list singleton.
class BlitListClass {
	public:
		void Clear(void);
};
extern BlitListClass BlitList;

// The countdown timer the unit waits on.
class CDTimerClass {
	public:
		int Time(void);
		void Set(int value);
};
extern CDTimerClass CountDownTimer;

// The player house, narrowed to its type's house id.
class HouseTypeClass {
	public:
		HouseTypeClass(void);
		HousesType House;
};

class HouseClass {
	public:
		HouseClass(void);
		HouseTypeClass * Class;
};
extern HouseClass * PlayerPtr;

// The score printer objects `Alloc_Object` registers.
class ScorePrintClass {
	public:
		ScorePrintClass(int text, int x, int y, char const * pal);
		ScorePrintClass(char const * text, int x, int y, char const * pal);
		int Kind;
		int TextId;
		char Text[64];
		int X;
		int Y;
		char const * Pal;
};

class MultiStagePrintClass {
	public:
		MultiStagePrintClass(char const * text, int x, int y, char const * pal);
		char Text[64];
		int X;
		int Y;
		char const * Pal;
};

extern void * ScoreObjs[MAXSCOREOBJS];

void * Alloc_Object(ScorePrintClass * object);
void * Alloc_Object(MultiStagePrintClass * object);

extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass SysMemPage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass * PseudoSeenBuff;
extern GraphicBufferClass * TextPrintBuffer;

extern unsigned char * BlackPalette;
extern unsigned char * Palette;
extern unsigned char * CurrentPalette;
extern unsigned char * InterpolationPalette;
extern int InterpolationPaletteChanged;

extern int Scenario;
extern ScenarioDirType ScenDir;
extern ScenarioVarType ScenVar;
extern int ControlQ;
extern void * ScoreFontPtr;

void * Set_Font(void * font);
void Set_Font_Palette(char const * pal);
void Set_Palette(unsigned char * pal);
void Increase_Palette_Luminance(unsigned char * pal, int r, int g, int b, int lum);
void Read_Interpolation_Palette(char const * name);
void Write_Interpolation_Palette(char const * name);
void Interpolate_2X_Scale(GraphicBufferClass * src, GraphicViewPortClass * dest, char const * palname);
void Fade_Palette_To(unsigned char * pal, int time, void (*callback)(void));
char const * Text_String(int id);
int String_Pixel_Width(char const * text);
void Call_Back(void);
void Call_Back_Delay(int time);
int IRandom(int min, int max);
void Wait_Vert_Blank(void);
void Hide_Mouse(void);
void Show_Mouse(void);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
int Get_Mouse_State(void);
void Play_Sample(void const * sample, int volume, int priority);
void * Open_Animation(char const * name, char * buffer, cnc_long size, WSAOpenType flags, unsigned char * pal);
int Get_Animation_Frame_Count(void * handle);
void Animate_Frame(void * handle, GraphicBufferClass & page, int frame);
void Close_Animation(void * handle);
void Load_Uncompress(CCFileClass file, GraphicBufferClass & src, GraphicBufferClass & dest);
void CC_Draw_Shape(void const * shape, int index, int x, int y, int window, int flags, int param1, int param2);
GraphicViewPortClass * Set_Logic_Page(GraphicBufferClass & page);
int Is_Speaking(void);
void Stop_Speaking(void);
unsigned char Buffer_Get_Pixel(GraphicBufferClass * page, int x, int y);
void Buffer_Put_Pixel(GraphicBufferClass * page, int x, int y, unsigned char color);

// The scripted environment and the record, for the harness.
extern "C" {
const CNC_MapselTD_Record *CNC_MapselTD_Record_Get(void);
void CNC_MapselTD_Record_Reset(void);
void CNC_MapselTD_Set_House(int house);
void CNC_MapselTD_Set_Scenario(int scenario);
void CNC_MapselTD_Set_Scen_Dir(int dir);
void CNC_MapselTD_Set_Mouse(int x, int y);
void CNC_MapselTD_Set_Mouse_State(int state);
void CNC_MapselTD_Arm_Click_After_Clears(int clears, int key);
void CNC_MapselTD_Set_Control_Q(int value);
void CNC_MapselTD_Set_Countdown(int value);
void CNC_MapselTD_Reset_Rng(unsigned seed);
void CNC_MapselTD_Set_Click_Pixel(int x, int y, int color);
void CNC_MapselTD_Push_Key(int key);
int CNC_MapselTD_Scen_Dir(void);
int CNC_MapselTD_Scen_Var(void);
}

#endif
