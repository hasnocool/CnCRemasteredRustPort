// Stub model for `REDALERT/DLLInterface.cpp` (5264 own live lines,
// shipped defines; Lane H2 follow-up).
//
// The umbrella route walls at `win32lib/ddraw.h:46 CLSID_DirectDraw`
// (cpp2rust abort, Lane H1), so `function.h` is routed to this header.
// The header carries, in order: the original scalar/COM surface
// (win32shim windows.h types, INVALID_HANDLE_VALUE, SAFEARRAY/HRESULT,
// CELL/COORDINATE, the scenario/house enums, SHAPE_BUFFER_SIZE,
// MAP_MAX_CELL_*); the vendor `DLLInterface.h` pack(1) body verbatim
// (CNC*Struct wire types and request enums); the vendor DEFINES.H
// enums the TU reaches, verbatim (RTTI/Diff/VQ/SpecialWeapon/Theme/
// Mission/BState/Cloak/Action/MPH/PlayerColor/Struct/Overlay/
// Infantry/Unit/Vessel/Aircraft/Smudge/Anim/Land/Radar/Mark/Window/
// Facing/Dir/Speed/Voc/Vox/Template/Warhead, plus SESSION.H GameEnum);
// and a flattened recorder model of the game-core slice the TU
// reaches (House/Object/Techno/Foot/Building/Unit/Infantry/Vessel/
// Aircraft/Anim/Bullet/Overlay/Smudge/Terrain and their *TypeClass
// counterparts, Factory, Cell, Event, SidebarGlyphx, Map/Session/
// Scen/Rule/Special/Logic, the heap/queue/vector containers, and the
// free-function surface). Recorder methods return fixed defaults;
// fields are plain storage. `dllinterfacestub.cpp` defines the
// globals and free functions. The TU is verbatim apart from routing
// (`function.h` -> `dllinterface.h`, umbrella includes dropped) and
// one respell: the redundant `enum ContextType;` forward declaration
// is dropped because the stub defines the complete enum (cpp2rust
// aborts on the incomplete-enum redeclaration; verified by bisection).
// `tools/prepare_dllinterface.py` asserts all of this.
#ifndef DLLINTERFACE_STUB_H
#define DLLINTERFACE_STUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#ifndef INVALID_HANDLE_VALUE
#define INVALID_HANDLE_VALUE ((void *)-1)
#endif

#define _MAX_PATH 260
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define SHAPE_BUFFER_SIZE 131072L
#define REFRESH_EOL 32767
#define MAP_MAX_CELL_WIDTH 128
#define MAP_MAX_CELL_HEIGHT 128

typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

typedef enum ScenarioPlayerEnum : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_SPAIN,
	SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirEnum : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarEnum : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef short CELL;
typedef unsigned int COORDINATE;

// Win32 `long`/`unsigned long` are 32-bit on the shipped target;
// Linux `long` is 64-bit. Pin every Win32 long in this stub to
// cnc_long/cnc_ulong (the drawmisc cnc_long pattern) so the Rust
// translation sees i32/u32, matching the shipped ABI. Genuine
// 64-bit wire fields (`__int64`/`unsigned __int64` in the vendor
// pack(1) body) are NOT pinned: they stay i64/u64.
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;

typedef cnc_long HRESULT;
typedef struct tagSAFEARRAYBOUND {
	cnc_long lLbound;
	cnc_ulong cElements;
} SAFEARRAYBOUND;
typedef struct tagSAFEARRAY {
	unsigned short vt;
	unsigned int dims;
	cnc_ulong cElements;
	void *data;
} SAFEARRAY;
#define VT_UI1 17
#define VT_I4 3
#define SUCCEEDED(hr) ((hr) >= 0)
SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds);
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData);
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa);

#define CNC_DLL_API_VERSION 0x102

// --- vendor DLLInterface.h pack(1) body (verbatim) ---
#define MAX_EXPORT_CELLS (128 * 128)
struct CarryoverObjectStruct;
#pragma pack(push)
#pragma pack(1)




/**************************************************************************************
**
** Game state request types
**
**
*/
enum GameStateRequestEnum {
	GAME_STATE_NONE,
	GAME_STATE_STATIC_MAP,
	GAME_STATE_DYNAMIC_MAP,
	GAME_STATE_LAYERS,
	GAME_STATE_SIDEBAR,
	GAME_STATE_PLACEMENT,
	GAME_STATE_SHROUD,
	GAME_STATE_OCCUPIER,
	GAME_STATE_PLAYER_INFO
};




/**************************************************************************************
**
** Static map data (tiles)
**
**
*/
struct CNCStaticCellStruct {
	char	TemplateTypeName[32];
	int	IconNumber;
};



enum CnCTheaterType {
	CNC_THEATER_NONE=-1,
	CNC_THEATER_DESERT,
	CNC_THEATER_JUNGLE,
	CNC_THEATER_TEMPERATE,
	CNC_THEATER_WINTER,

	CNC_THEATER_COUNT,
	CNC_THEATER_FIRST=0
};


struct CNCMapDataStruct {
	int	MapCellX;
	int	MapCellY;
	int	MapCellWidth;
	int	MapCellHeight;
	int	OriginalMapCellX;
	int	OriginalMapCellY;
	int	OriginalMapCellWidth;
	int	OriginalMapCellHeight;

	CnCTheaterType Theater;
	char ScenarioName[_MAX_FNAME+_MAX_EXT];

	CNCStaticCellStruct StaticCells[MAX_EXPORT_CELLS];
};




/**************************************************************************************
**
**  Object type enum
**
**
*/
#define DLL_LAYER_COUNT 4

enum DllObjectTypeEnum {
	UNKNOWN,
	INFANTRY,
	UNIT,
	AIRCRAFT,
	BUILDING,
	TERRAIN,
	ANIM,
	BULLET,
	OVERLAY,
	SMUDGE,
	OBJECT,
	SPECIAL,
	INFANTRY_TYPE,
	UNIT_TYPE,
	AIRCRAFT_TYPE,
	BUILDING_TYPE,
	VESSEL,
	VESSEL_TYPE
};





/**************************************************************************************
**
**  Object action types
**
**
*/
enum DllActionTypeEnum : unsigned char {
	DAT_NONE,
	DAT_MOVE,
	DAT_NOMOVE,
	DAT_ENTER,
	DAT_SELF,
	DAT_ATTACK,
	DAT_ATTACK_OUT_OF_RANGE,
	DAT_GUARD,
	DAT_SELECT,
	DAT_CAPTURE,
	DAT_SABOTAGE,
	DAT_HEAL,
	DAT_DAMAGE,
	DAT_TOGGLE_PRIMARY,
	DAT_CANT_DEPLOY,
	DAT_REPAIR,
	DAT_CANT_REPAIR
};





/**************************************************************************************
**
**  Object state data
**
**
*/

#define MAX_OCCUPY_CELLS 36
#define MAX_OBJECT_PIPS 18
#define MAX_OBJECT_LINES 3
#define MAX_HOUSES 32

struct CNCObjectLineStruct {
	int X;
	int Y;
	int X1;
	int Y1;
	int Frame;
	unsigned char Color;
};

#define CNC_OBJECT_ASSET_NAME_LENGTH 16
struct CNCObjectStruct {
	void				*CNCInternalObjectPointer;
	char				TypeName[CNC_OBJECT_ASSET_NAME_LENGTH];
	char 				AssetName[CNC_OBJECT_ASSET_NAME_LENGTH];		// CNC uses 8.3 filenames, so it shouldn't need to be bigger than 9
	DllObjectTypeEnum	Type;
	int					ID;
	int					BaseObjectID;
	DllObjectTypeEnum	BaseObjectType;
	int					PositionX;
	int					PositionY;
	int					Width;
	int					Height;
	int					Altitude;
	int					SortOrder;
	int					Scale;
	int					DrawFlags;
	short				MaxStrength;
	short				Strength;
	unsigned short		ShapeIndex;
	unsigned short		CellX;
	unsigned short		CellY;
	unsigned short		CenterCoordX;
	unsigned short		CenterCoordY;
	short				SimLeptonX;
	short				SimLeptonY;
	unsigned char		DimensionX;
	unsigned char		DimensionY;
	unsigned char		Rotation;
	unsigned char		MaxSpeed;
	char				Owner;
	char				RemapColor;
	char				SubObject;
	bool				IsSelectable;
	unsigned int		IsSelectedMask;
	bool				IsRepairing;
	bool				IsDumping;
	bool				IsTheaterSpecific;
	unsigned int		FlashingFlags;
	unsigned char		Cloak;
	bool				CanRepair;
	bool				CanDemolish;
	bool				CanDemolishUnit;
	short				OccupyList[MAX_OCCUPY_CELLS];
	int					OccupyListLength;
	int					Pips[MAX_OBJECT_PIPS];
	int					NumPips;
	int					MaxPips;
	CNCObjectLineStruct	Lines[MAX_OBJECT_LINES];
	int					NumLines;
	bool				RecentlyCreated;
	bool				IsALoaner;
	bool				IsFactory;
	bool				IsPrimaryFactory;
	bool				IsDeployable;
	bool				IsAntiGround;
	bool				IsAntiAircraft;
	bool				IsSubSurface;
	bool				IsNominal;
	bool				IsDog;
	bool				IsIronCurtain;
	bool				IsInFormation;
	bool				CanMove[MAX_HOUSES];
	bool				CanFire[MAX_HOUSES];
	bool				CanDeploy;
	bool				CanHarvest;
	bool				CanPlaceBombs;
	bool				IsFixedWingedAircraft;
	bool				IsFake;
	unsigned char		ControlGroup;
	unsigned int		VisibleFlags;
	unsigned int		SpiedByFlags;
	char 				ProductionAssetName[CNC_OBJECT_ASSET_NAME_LENGTH];
	const char*			OverrideDisplayName;
	DllActionTypeEnum	ActionWithSelected[MAX_HOUSES];

	static const unsigned int VISIBLE_FLAGS_ALL = 0xffffffff;
};

struct CNCObjectListStruct {
	int					Count;
	CNCObjectStruct	Objects[1];		// Variable length
};




/**************************************************************************************
**
**  Placement validity data
**
**  Used to pass back info about tructure placement validity
*/
struct CNCPlacementCellInfoStruct {
	bool	PassesProximityCheck;			// If the structure was placed in this cell, does that satisfy the proximity check for the whole structure?
	bool	GenerallyClear;					// Is this cell generally clear of obstructions that would prevent placement?
};

struct CNCPlacementInfoStruct {
	int								Count;
	CNCPlacementCellInfoStruct CellInfo[1];		// Variable length
};





/**************************************************************************************
**
**  Sidebar/construction state data
**
**
*/
enum DllSuperweaponTypeEnum {
	SW_NONE,
	SW_UNKNOWN,

	//TD values
	SW_NUKE,
	SW_AIR_STRIKE,
	SW_ION_CANNON,

	//RA values
	SW_SONAR_PULSE,
	SW_CHRONOSPHERE,
	SW_PARA_BOMB,
	SW_PARA_INFANTRY,
	SW_SPY_MISSION,
	SW_IRON_CURTAIN,
	SW_GPS,
	SW_CHRONOSPHERE_DESTINATION
};

struct CNCSidebarEntryStruct {
	char							AssetName[16];						// CNC uses 8.3 filenames, so it shouldn't need to be bigger than 9
	int							BuildableType;						// This is the original buildable type that should be passed back if we want to start/cancel construction
	int							BuildableID;	   				// This is the original buildable id that should be passed back if we want to start/cancel construction
	DllObjectTypeEnum			Type;									// Type converted to shared enum
	DllSuperweaponTypeEnum	SuperWeaponType;
	int							Cost;									// Cost to construct
	int							PowerProvided;						// Power cost to construct
	int							BuildTime;							// Cost to construct
	float							Progress;							// Construction progress (0.0 - 1.0)
	short							PlacementList[MAX_OCCUPY_CELLS];	// Which cells this structure occupies for placement (if structure)
	int							PlacementListLength;					// How many cells
	bool							Completed;							// Construction has completed
	bool							Constructing;						// Is it currently constructing
	bool							ConstructionOnHold;				// Is the current construction on hold
	bool							Busy;									// Is the associated factory busy
	bool							BuildableViaCapture;				// Is this buildable due to the capture of a structure of a different faction. This will be false for captured structures of the same faction (ActLike)
	bool							Fake;									// Is this a fake structure?
};


struct CNCSidebarStruct {
	int							EntryCount[2];			// Counts for the left and right columns
	int							Credits;			  		// Amount of currency available (excluding Tiberium)
	int							CreditsCounter;		// Visible credits to display in the sidebar (includes count up/down logic)
	int							Tiberium;				// Amount of Tiberium in reserve
	int							MaxTiberium;			// Maximum amount of Tiberium storage available
	int							PowerProduced;
	int							PowerDrained;
	int							MissionTimer;
	unsigned int	  			UnitsKilled;				// Total count of enemy units killed by this player; Includes Infantry, Vehicles, Aircraft
	unsigned int	  			BuildingsKilled;        // Total count of enemy structures killed by this player
	unsigned int	  			UnitsLost;              // Total count player-owned units killed/lost
	unsigned int	  			BuildingsLost;          // Total count player-owned structures killed/lost
	unsigned int				TotalHarvestedCredits;  // Complete total of gained credits over the match (does not include starting credits)
	bool							RepairBtnEnabled;
	bool							SellBtnEnabled;
	bool							RadarMapActive;

	CNCSidebarEntryStruct	Entries[1];			// Variable length column entries
};



enum SidebarRequestEnum {
	SIDEBAR_REQUEST_START_CONSTRUCTION,
	SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
	SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
	SIDEBAR_REQUEST_START_PLACEMENT,
	SIDEBAR_REQUEST_PLACE,
	SIDEBAR_CANCEL_PLACE,
	SIDEBAR_CLICK_REPAIR,
	SIDEBAR_REQUEST_ENABLE_QUEUE,
	SIDEBAR_REQUEST_DISABLE_QUEUE,
	SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI,
	SIDEBAR_REQUEST_CANCEL_CONSTRUCTION_MULTI
};

enum SuperWeaponRequestEnum {
	SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON
};
enum ControlGroupRequestEnum {
	CONTROL_GROUP_REQUEST_CREATE,
	CONTROL_GROUP_REQUEST_TOGGLE,
	CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION,
};


/**************************************************************************************
**
**  Input events sent into the DLL
**
**
*/
enum InputRequestEnum {
	INPUT_REQUEST_NONE,
	INPUT_REQUEST_MOUSE_MOVE,
	INPUT_REQUEST_MOUSE_LEFT_CLICK,
	INPUT_REQUEST_MOUSE_RIGHT_DOWN,
	INPUT_REQUEST_MOUSE_RIGHT_CLICK,
	INPUT_REQUEST_MOUSE_AREA,
	INPUT_REQUEST_MOUSE_AREA_ADDITIVE,
	INPUT_REQUEST_SELL_AT_POSITION,
	INPUT_REQUEST_SELECT_AT_POSITION,
	INPUT_REQUEST_COMMAND_AT_POSITION,
	INPUT_REQUEST_SPECIAL_KEYS,
	INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION,
};


/**************************************************************************************
**
**  Structure Requests Repair, Sell
**
**
*/
enum StructureRequestEnum {
	INPUT_STRUCTURE_NONE,
	INPUT_STRUCTURE_REPAIR_START,
	INPUT_STRUCTURE_REPAIR,
	INPUT_STRUCTURE_SELL_START,
	INPUT_STRUCTURE_SELL,
	INPUT_STRUCTURE_CANCEL,
};


/**************************************************************************************
**
**  Unit Requests Scatter, Select Next, Select Previous, Guard Mode, Stop
**
**
*/
enum UnitRequestEnum {
	INPUT_UNIT_NONE,
	INPUT_UNIT_SCATTER,
	INPUT_UNIT_SELECT_NEXT,
	INPUT_UNIT_SELECT_PREVIOUS,
	INPUT_UNIT_GUARD_MODE,
	INPUT_UNIT_STOP,
	INPUT_UNIT_FORMATION_TOGGLE,		// RA Only
	INPUT_UNIT_QUEUED_MOVEMENT_ON, 	// RA Only
	INPUT_UNIT_QUEUED_MOVEMENT_OFF,	// RA Only
};


/**************************************************************************************
**
**  Game Action Requests
**
**
*/
enum GameRequestEnum {
	INPUT_GAME_MOVIE_DONE,
	INPUT_GAME_LOADING_DONE,
};


/**************************************************************************************
**
**  Beacon Requests
**
**
*/
enum BeaconRequestEnum {
	INPUT_BEACON_NONE,
	INPUT_BEACON_PLACE,
};


/**************************************************************************************
**
**  Special Keys
**
**
*/
enum SpecialKeyRequestEnum {
	INPUT_SPECIAL_KEY_CTRL =	0b00000001,
	INPUT_SPECIAL_KEY_ALT =		0b00000010,
	INPUT_SPECIAL_KEY_SHIFT =	0b00000100,
};



/**************************************************************************************
**
**  Non-static map data.
**
**  Per-cell smudges and overlays. Smudges are used for things like craters and structure bibs that draw under units.
**  Overlays are things like walls and tiberium that can't move from the cell but aren't flat like smudges.
**
**
*/
struct CNCDynamicMapEntryStruct {
	char						AssetName[16];
	int						PositionX;
	int						PositionY;
	int						Width;
	int						Height;
	short						Type;
	char						Owner;
	int						DrawFlags;
	unsigned char			CellX;
	unsigned char			CellY;
	unsigned char			ShapeIndex;
	bool						IsSmudge;
	bool						IsOverlay;
	bool						IsResource;
	bool						IsSellable;
	bool						IsTheaterShape;
	bool						IsFlag;
};

struct CNCDynamicMapStruct {
	bool							VortexActive;
	int								VortexX;
	int								VortexY;
	int								VortexWidth;
	int								VortexHeight;
	int								Count;
	CNCDynamicMapEntryStruct	Entries[1];			// Variable length
};





/**************************************************************************************
**
**  Event data
**
**  Used to call back into the GlyphX engine for one-time events like sound effect triggers
**
**
*/
enum EventCallbackType {
	CALLBACK_EVENT_INVALID = -1,
	CALLBACK_EVENT_SOUND_EFFECT = 0,
	CALLBACK_EVENT_SPEECH,
	CALLBACK_EVENT_GAME_OVER,
	CALLBACK_EVENT_DEBUG_PRINT,
	CALLBACK_EVENT_MOVIE,
	CALLBACK_EVENT_MESSAGE,
	CALLBACK_EVENT_UPDATE_MAP_CELL,
	CALLBACK_EVENT_ACHIEVEMENT,
	CALLBACK_EVENT_STORE_CARRYOVER_OBJECTS,
	CALLBACK_EVENT_SPECIAL_WEAPON_TARGETTING,
	CALLBACK_EVENT_BRIEFING_SCREEN,
	CALLBACK_EVENT_CENTER_CAMERA,
	CALLBACK_EVENT_PING
};


struct GameOverMultiPlayerStatsStruct
{
	GameOverMultiPlayerStatsStruct()
	:
		GlyphXPlayerID( 0 ),
		IsHuman( false ),
		WasHuman( false ),
		IsWinner( false ),
		ResourcesGathered( 0 ),
		TotalUnitsKilled( 0 ),
		TotalStructuresKilled( 0 ),
		Efficiency( 0 ),
		Score( 0 )
	{
	}
	__int64 GlyphXPlayerID;
	bool IsHuman;
	bool WasHuman;
	bool IsWinner;
	int ResourcesGathered;
	int TotalUnitsKilled;
	int TotalStructuresKilled;
	int Efficiency; // AKA Economy
	int Score;
};

#define GAME_OVER_MULTIPLAYER_MAX_PLAYERS_TRACKED	8


enum EventCallbackMessageEnum {
	MESSAGE_TYPE_DIRECT = 0,
	MESSAGE_TYPE_PLAYER_DEFEATED,
	MESSAGE_TYPE_COMPUTER_TAUNT,
	MESSAGE_TYPE_PLAYER_DISCONNECTED
};

struct EventCallbackStruct {

	EventCallbackStruct::EventCallbackStruct(void) : EventType(CALLBACK_EVENT_INVALID), GlyphXPlayerID(0) { }

	EventCallbackType EventType;

	__int64 GlyphXPlayerID;

	union {

		struct SoundEffectEvent {
			int SFXIndex;
			int Variation;
			int PixelX;
			int PixelY;
			int PlayerID;		//TO_FIX
			char SoundEffectName[ 16 ];
			int SoundEffectPriority;
			int SoundEffectContext;
		} SoundEffect;

		struct SpeechEvent {
			int SpeechIndex;
			int PlayerID;		//TO_FIX
			char SpeechName[ 16 ];
		} Speech;

		struct GameOverEvent {
			bool Multiplayer;
			//
			// Single-player data
			//
			bool IsHuman;
			bool PlayerWins; //This should specify player id
			const char* MovieName;
			const char* MovieName2;
			const char* MovieName3;
			const char* MovieName4;
			const char* AfterScoreMovieName;
			int Score;
			int Leadership;
			int Efficiency;
			int CategoryTotal;
			int NODKilled;
			int GDIKilled;
			int CiviliansKilled;
			int NODBuildingsDestroyed;
			int GDIBuildingsDestroyed;
			int CiviliansBuildingsDestroyed;
			int RemainingCredits;
			int SabotagedStructureType;
			int TimerRemaining;
			//
			// Multi-player data
			//
			int MultiPlayerTotalPlayers;
			GameOverMultiPlayerStatsStruct MultiPlayerPlayersData[ GAME_OVER_MULTIPLAYER_MAX_PLAYERS_TRACKED ];
		} GameOver;

		struct DebugPrintEvent {
			const char *PrintString;
		} DebugPrint;

		struct MovieEvent {
			const char* MovieName;
			int Theme;
			bool Immediate;
		} Movie;

		struct MessageEvent {
			const char* Message;
			float TimeoutSeconds;
			EventCallbackMessageEnum MessageType;
			__int64 MessageParam1;
		} Message;

		struct UpdateMapCellEvent {
			int CellX;
			int CellY;
			char TemplateTypeName[32];
		} UpdateMapCell;

		struct AchievementEvent {
			const char* AchievementType;
			const char* AchievementReason;
		} Achievement;

		struct StoreCarryoverObjectsEvent {
			const CarryoverObjectStruct* CarryoverList;
		} CarryoverObjects;

		struct SpecialWeaponTargettingEvent {
			int Type;
			int ID;
			char Name[16];
			DllSuperweaponTypeEnum WeaponType;
		} SpecialWeaponTargetting;

		struct CenterCameraEvent {
			int CoordX;
			int CoordY;
		} CenterCamera;

		struct PingEvent {
			int CoordX;
			int CoordY;
		} Ping;
	};

};








/**************************************************************************************
**
**  Multiplayer setup data
**
**  Used to pass multiplayer setup info into the C&C code from the GlyphX engine
**
**
*/



struct CNCMultiplayerOptionsStruct {
	//int MPlayerPrefColor;				// preferred color index for this player
	//int MPlayerColorIdx;					// actual color index of this player
	//CnCHousesType MPlayerHouse;		// House of this player (GDI/NOD)
	//unsigned char MPlayerLocalID;		// ID of this player
	int MPlayerCount;						// # of human players in this game
	int MPlayerBases;						// 1 = bases are on for this scenario
	int MPlayerCredits;					// # credits everyone gets
	int MPlayerTiberium;					// >0 = tiberium enabled for this scenario
	int MPlayerGoodies;					// 1 = goodies enabled for this scenario
	int MPlayerGhosts;					// 1 = houses with no players will still play
	int MPlayerSolo;						// 1 = allows a single-player net game
	int MPlayerUnitCount;				// # units for non-base multiplayer scenarios
	bool IsMCVDeploy;						// MCV undeploys instead of selling
	bool SpawnVisceroids;				// Do visceroids spawn
	bool EnableSuperweapons;			// Are superweapons available
	bool MPlayerShadowRegrow;
	bool MPlayerAftermathUnits;
	bool CaptureTheFlag;
	bool DestroyStructures;				// New early win condition via destroying all a player's structures
	bool ModernBalance;
};



struct CNCSpiedInfoStruct {
	int Power;
	int Drain;
	int Money;
};


struct CNCPlayerInfoStruct {
	char					Name[64];
	unsigned char		House;
	int					ColorIndex;
	unsigned __int64	GlyphxPlayerID;
	int					Team;
	int					StartLocationIndex;
	unsigned char		HomeCellX;
	unsigned char		HomeCellY;
	bool					IsAI;
	unsigned int		AllyFlags;
	bool					IsDefeated;
	unsigned int		SpiedPowerFlags;
	unsigned int		SpiedMoneyFlags;
	CNCSpiedInfoStruct	SpiedInfo[MAX_HOUSES];
	int					SelectedID;
	DllObjectTypeEnum	SelectedType;
	DllActionTypeEnum	ActionWithSelected[MAX_EXPORT_CELLS];
	unsigned int		ActionWithSelectedCount;
	unsigned int		ScreenShake;
	bool				IsRadarJammed;
};


//
enum GameRequestType {
	GAME_REQUEST_MOVIE_DONE,
};


/**************************************************************************************
**
**  Rules configuration data
**
**
*/
struct CNCDifficultyDataStruct
{
	float FirepowerBias;
	float GroundspeedBias;
	float AirspeedBias;
	float ArmorBias;
	float ROFBias;
	float CostBias;
	float BuildSpeedBias;

	float RepairDelay;
	float BuildDelay;

	bool IsBuildSlowdown;
	bool IsWallDestroyer;
	bool IsContentScan;
};

struct CNCRulesDataStruct
{
	CNCDifficultyDataStruct Difficulties[3];
};


/**************************************************************************************
**
**  Debug input interface
**
**
*/

enum DebugRequestEnum {
	DEBUG_REQUEST_SPAWN_OBJECT,
	DEBUG_REQUEST_END_GAME,
	DEBUG_REQUEST_UNSHROUD,
	DEBUG_REQUEST_SUPERWEAPON_RECHARGE,
	DEBUG_REQUEST_KILL_OBJECT,
	DEBUG_REQUEST_END_PRODUCTION,
	DEBUG_REQUEST_ADD_RESOURCES,
	DEBUG_REQUEST_UNLOCK_BUILDABLES,
	DEBUG_REQUEST_FORCE_CRASH,
	DEBUG_REQUEST_SET_GLOBAL_FLAG,
};






/**************************************************************************************
**
**  Shroud data.
**
**  Per-cell shroud info
**
**
*/
struct CNCShroudEntryStruct {
	char			ShadowIndex;
	bool			IsVisible;
	bool			IsMapped;
	bool			IsJamming;
};

struct CNCShroudStruct {
	int							Count;
	CNCShroudEntryStruct		Entries[1];			// Variable length
};






/**************************************************************************************
**
**  Occupier data.
**
**  Per-cell occupier info
**
**
*/
struct CNCOccupierObjectStruct {
	DllObjectTypeEnum			Type;
	int							ID;
};

struct CNCOccupierEntryHeaderStruct {
	int							Count;
};

struct CNCOccupierHeaderStruct {
	int							Count;
};




/**************************************************************************************
**
**  Carryover object.
**
**  Used to store object data that persists between missions
**
**
*/
struct CarryoverObjectStruct
{
	CarryoverObjectStruct() : Next(0) {}

	CarryoverObjectStruct* Next;

	int RTTI;
	int Type;
	int Cell;
	int Strength;
	int House;
};




/*
** End of strict structure packing
**
**
*/
#pragma pack(pop)

// --- vendor DEFINES.H: RTTIType (verbatim) ---
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,

	RTTI_COUNT
} RTTIType;

// --- vendor DEFINES.H: DiffType (verbatim) ---
typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,

	DIFF_COUNT,
	DIFF_FIRST=0
} DiffType;

// --- vendor DEFINES.H: VQType (verbatim) ---
typedef enum VQType {
	VQ_NONE=-1,
	VQ_AAGUN,
	VQ_MIG,
	VQ_SFROZEN,
	VQ_AIRFIELD,
	VQ_BATTLE,
	VQ_BMAP,
	VQ_BOMBRUN,
	VQ_DPTHCHRG,
	VQ_GRVESTNE,
	VQ_MONTPASS,
	VQ_MTNKFACT,
	VQ_CRONTEST,
	VQ_OILDRUM,
	VQ_ALLYEND,
	VQ_RADRRAID,
	VQ_SHIPYARD,
	VQ_SHORBOMB,
	VQ_SITDUCK,
	VQ_SLNTSRVC,
	VQ_SNOWBASE,
	VQ_EXECUTE,
	VQ_TITLE,				// Low res.
	VQ_NUKESTOK,
	VQ_V2ROCKET,
	VQ_SEARCH,
	VQ_BINOC,
	VQ_ELEVATOR,
	VQ_FROZEN,
	VQ_MCV,
	VQ_SHIPSINK,
	VQ_SOVMCV,
	VQ_TRINITY,
	VQ_ALLYMORF,
	VQ_APCESCPE,
	VQ_BRDGTILT,
	VQ_CRONFAIL,
	VQ_STRAFE,
	VQ_DESTROYR,
	VQ_DOUBLE,
	VQ_FLARE,
	VQ_SNSTRAFE,
	VQ_LANDING,
	VQ_ONTHPRWL,
	VQ_OVERRUN,
	VQ_SNOWBOMB,
	VQ_SOVCEMET,
	VQ_TAKE_OFF,
	VQ_TESLA,
	VQ_SOVIET8,
	VQ_SPOTTER,
	VQ_SCENE1,
	VQ_SCENE2,
	VQ_SCENE4,
	VQ_SOVFINAL,
	VQ_ASSESS,
	VQ_SOVIET10,
	VQ_DUD,
	VQ_MCV_LAND,
	VQ_MCVBRDGE,
	VQ_PERISCOP,
	VQ_SHORBOM1,
	VQ_SHORBOM2,
	VQ_SOVBATL,
	VQ_SOVTSTAR,
	VQ_AFTRMATH,
	VQ_SOVIET11,
	VQ_MASASSLT,
	VQ_REDINTRO,		// High res
	VQ_SOVIET1,
	VQ_SOVIET2,
	VQ_SOVIET3,
	VQ_SOVIET4,
	VQ_SOVIET5,
	VQ_SOVIET6,
	VQ_SOVIET7,
	VQ_INTRO_MOVIE,
	VQ_AVERTED,
	VQ_COUNTDWN,
	VQ_MOVINGIN,
	VQ_ALLIED10,
	VQ_ALLIED12,
	VQ_ALLIED5,
	VQ_ALLIED6,
	VQ_ALLIED8,
	VQ_TANYA1,
	VQ_TANYA2,
	VQ_ALLY10B,
	VQ_ALLY11,
	VQ_ALLY14,
	VQ_ALLY9,
	VQ_SPY,
	VQ_TOOFAR,
	VQ_SOVIET12,
	VQ_SOVIET13,
	VQ_SOVIET9,
	VQ_BEACHEAD,
	VQ_SOVIET14,
	VQ_SIZZLE,
	VQ_SIZZLE2,
	VQ_ANTEND,
	VQ_ANTINTRO,

	//2019/11/12 JAS - Added for Retaliation movies
	VQ_RETALIATION_ALLIED1,
	VQ_RETALIATION_ALLIED2,
	VQ_RETALIATION_ALLIED3,
	VQ_RETALIATION_ALLIED4,
	VQ_RETALIATION_ALLIED5,
	VQ_RETALIATION_ALLIED6,
	VQ_RETALIATION_ALLIED7,
	VQ_RETALIATION_ALLIED8,
	VQ_RETALIATION_ALLIED9,
	VQ_RETALIATION_ALLIED10,

	VQ_RETALIATION_SOVIET1,
	VQ_RETALIATION_SOVIET2,
	VQ_RETALIATION_SOVIET3,
	VQ_RETALIATION_SOVIET4,
	VQ_RETALIATION_SOVIET5,
	VQ_RETALIATION_SOVIET6,
	VQ_RETALIATION_SOVIET7,
	VQ_RETALIATION_SOVIET8,
	VQ_RETALIATION_SOVIET9,
	VQ_RETALIATION_SOVIET10,
	VQ_RETALIATION_WINA,
	VQ_RETALIATION_WINS,
	VQ_RETALIATION_ANTS,

	VQ_COUNT,
	VQ_FIRST=0
} VQType;

// --- vendor DEFINES.H: SpecialWeaponType (verbatim) ---
typedef enum SpecialWeaponType : char {
	SPC_NONE=-1,
	SPC_SONAR_PULSE,			// Momentarily reveals submarines.
	SPC_NUCLEAR_BOMB,			//	Tactical nuclear weapon.
	SPC_CHRONOSPHERE,			// Paradox device, for teleportation
	SPC_PARA_BOMB,				// Parachute bomb delivery.
	SPC_PARA_INFANTRY,		// Parachute reinforcement delivery.
	SPC_SPY_MISSION,			// Spy plane to take photo recon mission.
	SPC_IRON_CURTAIN,			// Bestow invulnerability on a unit/building
	SPC_GPS,						// give allies free unjammable radar.

	SPC_COUNT,
	SPC_FIRST=0,
	SPC_ANY=1
} SpecialWeaponType;

// --- vendor DEFINES.H: ThemeType (verbatim) ---
typedef enum ThemeType : char {
	THEME_QUIET=-3,
	THEME_PICK_ANOTHER=-2,
	THEME_NONE=-1,
	THEME_BIGF,
	THEME_CRUS,
	THEME_FAC1,
	THEME_FAC2,
	THEME_HELL,
	THEME_RUN1,
	THEME_SMSH,
	THEME_TREN,
	THEME_WORK,
	THEME_AWAIT,
	THEME_DENSE_R,
	THEME_FOGGER1A,
	THEME_MUD1A,
	THEME_RADIO2,
	THEME_ROLLOUT,
	THEME_SNAKE,
	THEME_TERMINAT,
	THEME_TWIN,
	THEME_VECTOR1A,

	THEME_MAP,
	THEME_SCORE,
	THEME_INTRO,
	THEME_CREDITS,

	THEME_2ND_HAND,
	THEME_ARAZOID,
	THEME_BACKSTAB,
	THEME_CHAOS2,
	THEME_SHUT_IT,
	THEME_TWINMIX1,
	THEME_UNDER3,
	THEME_VR2,

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	THEME_BOG,
	THEME_FLOAT_V2,
	THEME_GLOOM,
	THEME_GRNDWIRE,
	THEME_RPT,
	THEME_SEARCH,
	THEME_TRACTION,
	THEME_WASTELND,
#endif

	THEME_COUNT,
	THEME_LAST=(int)THEME_COUNT-1,
	THEME_FIRST=0
} ThemeType;

// --- vendor DEFINES.H: MissionType (verbatim) ---
typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_QMOVE,				// A queue list movement mission.
	MISSION_RETREAT,			// Return home for R & R.
	MISSION_GUARD,				// Stay still.
	MISSION_STICKY,			// Stay still -- never recruit.
	MISSION_ENTER,				// Move into object cooperatively.
	MISSION_CAPTURE,			//	Move into in order to capture.
	MISSION_HARVEST,			// Hunt for and collect nearby Tiberium.
	MISSION_GUARD_AREA,		// Active guard of area.
	MISSION_RETURN,			// Head back to refinery.
	MISSION_STOP,				// Sit still.
	MISSION_AMBUSH,			// Wait until discovered.
	MISSION_HUNT,				// Active search and destroy.
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,			// Sit around and don't appear like a threat.

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

// --- vendor DEFINES.H: BStateType (verbatim) ---
typedef enum BStateType : char {
	BSTATE_NONE=-1,
	BSTATE_CONSTRUCTION,		// Construction animation.
	BSTATE_IDLE,				// Idle animation.
	BSTATE_ACTIVE,				// Animation when building is "doing its thing".
	BSTATE_FULL,				// Special alternate active state.
	BSTATE_AUX1,				// Auxiliary animation.
	BSTATE_AUX2,				// Auxiliary animation.

	BSTATE_COUNT
} BStateType;

// --- vendor DEFINES.H: CloakType (verbatim) ---
typedef enum CloakType : unsigned char {
	UNCLOAKED,			// Completely visible (normal state).
	CLOAKING,			// In process of cloaking.
	CLOAKED,				// Completely cloaked (invisible).
	UNCLOAKING			// In process of uncloaking.
} CloakType;

// --- vendor DEFINES.H: ActionType (verbatim) ---
typedef enum ActionType : unsigned char {
	ACTION_NONE,			// Either undefined action or "do nothing".
	ACTION_MOVE,			// Can move there or at least try to.
	ACTION_NOMOVE,			// Special case for movable object, but illegal mouse position.
	ACTION_ENTER,			// Special case for infantry->APC or vehicle->Repair facility.
	ACTION_SELF,			// Self select special case.
	ACTION_ATTACK,			// Can attack or fire upon it in some fashion.
	ACTION_HARVEST,		// Special harvest mode.
	ACTION_SELECT,			// Would change selection to specified object.
	ACTION_TOGGLE_SELECT,// Toggles select state of the object.
	ACTION_CAPTURE,		// The unit will try to capture the object.
	ACTION_REPAIR,			// The target object should be repaired.
	ACTION_SELL,			// The target building should be sold back.
	ACTION_SELL_UNIT,		// The target unit should be sold back.
	ACTION_NO_SELL,  		// No sell or no repair.
	ACTION_NO_REPAIR,		// No sell or no repair.
	ACTION_SABOTAGE,		// The unit will try to sabotage/destroy the object.
	ACTION_PARA_BOMB,		// Parachute bomb strike.
	ACTION_PARA_INFANTRY,// Parachute infantry strike.
	ACTION_PARA_SABOTEUR,// Parachute saboteur strike.
	ACTION_NUKE_BOMB,		// That target object should be blasted.
	ACTION_AIR_STRIKE,	// That target object should be blasted.
	ACTION_CHRONOSPHERE,	// That target object should be teleported.
	ACTION_CHRONO2,		// Teleport it to the given coordinates now.
	ACTION_IRON_CURTAIN,	// That target object should be invulnerable.
	ACTION_SPY_MISSION,	// Photo recon mission.
	ACTION_GUARD_AREA,	// Guard the area/object clicked on.
	ACTION_HEAL,			// Heal the infantryman clicked on.
	ACTION_DAMAGE,			// Enter and damage building.
	ACTION_GREPAIR,		// Enter and complete repair building.
	ACTION_NO_DEPLOY,
	ACTION_NO_ENTER,
	ACTION_NO_GREPAIR,
	ACTION_TOGGLE_PRIMARY,	// Toggle the primary status of the factory.

	ACTION_COUNT
} ActionType;

// --- vendor DEFINES.H: MPHType (verbatim) ---
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,				//	2
	MPH_KINDA_SLOW=6,				//	3
	MPH_SLOW=8,						//	4
	MPH_SLOW_ISH=10,				// 5
	MPH_MEDIUM_SLOW=12,			// 6
	MPH_MEDIUM=18,					// 9
	MPH_MEDIUM_FAST=30,			// 12
	MPH_MEDIUM_FASTER=35,		// 14
	MPH_FAST=40,					// 16
	MPH_ROCKET=60,					// 24
	MPH_VERY_FAST=100,			// 40
	MPH_LIGHT_SPEED=255			// 100
} MPHType;

// --- vendor DEFINES.H: PlayerColorType (verbatim) ---
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,		//This is actually the red scheme used in the dialogs
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,

	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

// --- vendor DEFINES.H: StructType (verbatim) ---
typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_ADVANCED_TECH,
	STRUCT_IRON_CURTAIN,
	STRUCT_WEAP,
	STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX,
	STRUCT_CAMOPILLBOX,
	STRUCT_RADAR,
	STRUCT_GAP,
	STRUCT_TURRET,
	STRUCT_AAGUN,
	STRUCT_FLAME_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_SOVIET_TECH,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TENT,
	STRUCT_KENNEL,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_MISSION,
	STRUCT_SHIP_YARD,
	STRUCT_SUB_PEN,
	STRUCT_MSLO,
	STRUCT_FORWARD_COM,
	STRUCT_TESLA,

	/*
	**	All buildings that are never used as a prerequisite
	**	for construction, follow this point. Typically, this is
	**	limited to civilian structures. Also, the following
	**	buildings are NEVER used in the availability bit field
	**	record that each house maintains. i.e., STRUCTF_????
	**	bit checking will never occur with the following
	**	building types.
	*/
	STRUCT_FAKEWEAP,
	STRUCT_FAKECONST,
	STRUCT_FAKE_YARD,
	STRUCT_FAKE_PEN,
	STRUCT_FAKE_RADAR,

	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,
	STRUCT_FENCE,

	STRUCT_AVMINE,
	STRUCT_APMINE,
	STRUCT_V01,
	STRUCT_V02,
	STRUCT_V03,
	STRUCT_V04,
	STRUCT_V05,
	STRUCT_V06,
	STRUCT_V07,
	STRUCT_V08,
	STRUCT_V09,
	STRUCT_V10,
	STRUCT_V11,
	STRUCT_V12,
	STRUCT_V13,
	STRUCT_V14,
	STRUCT_V15,
	STRUCT_V16,
	STRUCT_V17,
	STRUCT_V18,
	STRUCT_PUMP,
	STRUCT_V20,
	STRUCT_V21,
	STRUCT_V22,
	STRUCT_V23,
	STRUCT_V24,
	STRUCT_V25,
	STRUCT_V26,
	STRUCT_V27,
	STRUCT_V28,
	STRUCT_V29,
	STRUCT_V30,
	STRUCT_V31,
	STRUCT_V32,
	STRUCT_V33,
	STRUCT_V34,
	STRUCT_V35,
	STRUCT_V36,
	STRUCT_V37,
	STRUCT_BARREL,
	STRUCT_BARREL3,

#ifdef FIXIT_ANTS
	STRUCT_QUEEN,
	STRUCT_LARVA1,
	STRUCT_LARVA2,
#endif

	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

// --- vendor DEFINES.H: OverlayType (verbatim) ---
typedef enum OverlayType : char {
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

// --- vendor DEFINES.H: InfantryType (verbatim) ---
typedef enum InfantryType : char {
	INFANTRY_NONE=-1,
	INFANTRY_E1,				// Mini-gun armed.
	INFANTRY_E2,				// Grenade thrower.
	INFANTRY_E3,				// Rocket launcher.
	INFANTRY_E4,				// Flame thrower equipped.
	INFANTRY_RENOVATOR,		// Engineer.
	INFANTRY_TANYA,			// Saboteur.
	INFANTRY_SPY,				// Spy.
	INFANTRY_THIEF,			// Thief.
	INFANTRY_MEDIC,			// Field Medic.
	INFANTRY_GENERAL,			// Field Marshal.
	INFANTRY_DOG,				// Soviet attack dog

	INFANTRY_C1,				// Civilian
	INFANTRY_C2,				// Civilian
	INFANTRY_C3,				// Civilian
	INFANTRY_C4,				// Civilian
	INFANTRY_C5,				// Civilian
	INFANTRY_C6,				// Civilian
	INFANTRY_C7,				// Civilian
	INFANTRY_C8,				// Civilian
	INFANTRY_C9,				// Civilian
	INFANTRY_C10,				// Nikumba
	INFANTRY_EINSTEIN,		// Einstein
	INFANTRY_DELPHI,			// Agent "Delphi"
	INFANTRY_CHAN,				// Dr. Chan

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CounterStrike II only!
	INFANTRY_SHOCK,			// Shock Trooper
	INFANTRY_MECHANIC,
#endif

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	INFANTRY_RA_COUNT = INFANTRY_SHOCK
#endif
} InfantryType;

// --- vendor DEFINES.H: UnitType (verbatim) ---
typedef enum UnitType : char {
	UNIT_NONE=-1,
	UNIT_HTANK,					// Mammoth tank.
	UNIT_MTANK,					// Heavy tank.
	UNIT_MTANK2,				// Medium tank.
	UNIT_LTANK,					// Light tank ('Bradly').
	UNIT_APC,					// APC.
	UNIT_MINELAYER,			// Mine-laying vehicle.
	UNIT_JEEP,					// 4x4 jeep replacement.
	UNIT_HARVESTER,			// Resource gathering vehicle.
	UNIT_ARTY,					// Artillery unit.
	UNIT_MRJ,					// Mobile Radar Jammer.
	UNIT_MGG,					// Mobile Gap Generator
	UNIT_MCV,					// Mobile construction vehicle.
	UNIT_V2_LAUNCHER,			// V2 rocket launcher.
	UNIT_TRUCK,					// Convoy truck

#ifdef FIXIT_ANTS
	UNIT_ANT1,					// Warrior ant.
	UNIT_ANT2,					// Warrior ant.
	UNIT_ANT3,					// Warrior ant.
#endif

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CS II ONLY!
	UNIT_CHRONOTANK,			// Chrono-shifting tank
	UNIT_TESLATANK,			// Tesla-equipped tank
	UNIT_MAD,					// Timequake tank
	UNIT_DEMOTRUCK,			// Jihad truck
#ifdef FIXIT_PHASETRANSPORT	//	checked - ajw 9/28/98
	UNIT_PHASE,					// cloaking APC for special missions
#endif
#endif

	UNIT_COUNT,
	UNIT_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	UNIT_RA_COUNT = UNIT_CHRONOTANK
#endif
} UnitType;

// --- vendor DEFINES.H: VesselType (verbatim) ---
typedef enum VesselType : char {
	VESSEL_NONE=-1,

	VESSEL_SS,						// Submarine
	VESSEL_DD,						// Medium weapon patrol craft
	VESSEL_CA,						// Heavy weapon patrol craft
	VESSEL_TRANSPORT,				// Unit transporter
	VESSEL_PT,						// Light weapon patrol craft
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CS II ONLY
	VESSEL_MISSILESUB,			// Missile-equipped submarine
#endif
#ifdef FIXIT_CARRIER	//	checked - ajw 9/28/98
	VESSEL_CARRIER,
#endif

	VESSEL_COUNT,
	VESSEL_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	VESSEL_RA_COUNT = VESSEL_MISSILESUB
#endif
} VesselType;

// --- vendor DEFINES.H: AircraftType (verbatim) ---
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,			// Transport helicopter.
	AIRCRAFT_BADGER,				// Badger bomber.
	AIRCRAFT_U2,					// Photo recon plane.
	AIRCRAFT_MIG,					// Mig attack plane.
	AIRCRAFT_YAK,					// Yak attack plane.
	AIRCRAFT_LONGBOW,				// Apache gunship.
	AIRCRAFT_HIND,					// Soviet attach helicopter.

	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

// --- vendor DEFINES.H: SmudgeType (verbatim) ---
typedef enum SmudgeType : char {
	SMUDGE_NONE=-1,
	SMUDGE_CRATER1,
	SMUDGE_CRATER2,
	SMUDGE_CRATER3,
	SMUDGE_CRATER4,
	SMUDGE_CRATER5,
	SMUDGE_CRATER6,
	SMUDGE_SCORCH1,
	SMUDGE_SCORCH2,
	SMUDGE_SCORCH3,
	SMUDGE_SCORCH4,
	SMUDGE_SCORCH5,
	SMUDGE_SCORCH6,
	SMUDGE_BIB1,
	SMUDGE_BIB2,
	SMUDGE_BIB3,

	SMUDGE_COUNT,
	SMUDGE_FIRST=0
} SmudgeType;

// --- vendor DEFINES.H: AnimType (verbatim) ---
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1,					// Large fireball explosion (bulges rightward).
	ANIM_FBALL_FADE,				// Fading fireball puff.
	ANIM_FRAG1,						// Medium fragment throwing explosion -- short decay.
	ANIM_VEH_HIT1,					//	Small fireball explosion (bulges rightward).
	ANIM_VEH_HIT2,					//	Small fragment throwing explosion -- pop & sparkles.
	ANIM_VEH_HIT3,					// Small fragment throwing explosion -- burn/exp mix.
	ANIM_ART_EXP1,					// Large fragment throwing explosion -- many sparkles.
	ANIM_NAPALM1,					// Small napalm burn.
	ANIM_NAPALM2,					// Medium napalm burn.
	ANIM_NAPALM3,					// Large napalm burn.
	ANIM_SMOKE_PUFF,				// Small rocket smoke trail puff.
	ANIM_PIFF,						// Machine gun impact piffs.
	ANIM_PIFFPIFF,					// Chaingun impact piffs.
	ANIM_FIRE_SMALL,				// Small flame animation.
	ANIM_FIRE_MED,					// Medium flame animation.
	ANIM_FIRE_MED2,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY,				// Very tiny flames.
	ANIM_MUZZLE_FLASH,			// Big cannon flash (with translucency).
	ANIM_SMOKE_M,					// Smoke rising from ground.
	ANIM_BURN_SMALL,				// Small combustible fire effect (with trail off).
	ANIM_BURN_MED,					// Medium combustible fire effect (with trail off).
	ANIM_BURN_BIG,					// Large combustible fire effect (with trail off).
	ANIM_ON_FIRE_SMALL,			// Burning effect for buildings.
	ANIM_ON_FIRE_MED,				// Burning effect for buildings.
	ANIM_ON_FIRE_BIG,				// Burning effect for buildings.
	ANIM_SAM_N,
	ANIM_SAM_NE,
	ANIM_SAM_E,
	ANIM_SAM_SE,
	ANIM_SAM_S,
	ANIM_SAM_SW,
	ANIM_SAM_W,
	ANIM_SAM_NW,
	ANIM_GUN_N,
	ANIM_GUN_NE,
	ANIM_GUN_E,
	ANIM_GUN_SE,
	ANIM_GUN_S,
	ANIM_GUN_SW,
	ANIM_GUN_W,
	ANIM_GUN_NW,
	ANIM_LZ_SMOKE,
	ANIM_CRATE_DEVIATOR,			// Red finned missile.
	ANIM_CRATE_DOLLAR,			// Dollar sign.
	ANIM_CRATE_EARTH,				// Cracked Earth.
	ANIM_CRATE_EMPULSE,			// Plasma ball.
	ANIM_CRATE_INVUN,				// Orange sphere with green rings.
	ANIM_CRATE_MINE,				// Spiked mine.
	ANIM_CRATE_RAPID,				// Red skull.
	ANIM_CRATE_STEALTH,			// Cloaking sphere.
	ANIM_CRATE_MISSILE,			// Green finned missile.
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_ELECT_DIE,				// Electrocution infantryman death from Tesla coil
	ANIM_PARACHUTE,				// Parachute (designed to be attached to object).
	ANIM_DOG_ELECT_DIE,			// Electrocution dog death from Tesla coil
	ANIM_CORPSE1,
	ANIM_CORPSE2,
	ANIM_CORPSE3,
	ANIM_SPUTDOOR,
	ANIM_ATOM_BLAST,
	ANIM_CHRONO_BOX,
	ANIM_GPS_BOX,
	ANIM_INVUL_BOX,
	ANIM_PARA_BOX,
	ANIM_SONAR_BOX,
	ANIM_TWINKLE1,
	ANIM_TWINKLE2,
	ANIM_TWINKLE3,
	ANIM_FLAK,
	ANIM_WATER_EXP1,
	ANIM_WATER_EXP2,
	ANIM_WATER_EXP3,
	ANIM_CRATE_ARMOR,
	ANIM_CRATE_SPEED,
	ANIM_CRATE_FPOWER,
	ANIM_CRATE_TQUAKE,
	ANIM_PARA_BOMB,
	ANIM_MINE_EXP1,
	ANIM_FLAG,
	ANIM_BEACON,

#ifdef FIXIT_ANTS
	ANIM_ANT1_DEATH,
	ANIM_ANT2_DEATH,
	ANIM_ANT3_DEATH,
#endif

	ANIM_FIRE_SMALL_VIRTUAL,			// Small flame animation.
	ANIM_FIRE_MED_VIRTUAL,				// Medium flame animation.
	ANIM_FIRE_MED2_VIRTUAL,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY_VIRTUAL,				// Very tiny flames.
	ANIM_BEACON_VIRTUAL,		// Beacon (virtual).

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

// --- vendor DEFINES.H: LandType (verbatim) ---
typedef enum LandType : char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.
	LAND_ROUGH,		// Rocky terrain.
	LAND_RIVER,		// Rocky riverbed.

	LAND_COUNT,
	LAND_NONE=-1,
	LAND_FIRST=0
} LandType;

// --- vendor DEFINES.H: RadarEnum (verbatim) ---
typedef enum RadarEnum : unsigned char
{
	RADAR_NONE,	// Radar map doesn't exist at all
	RADAR_OFF,	// Radar map is present, but displayed as off and non-interactive
	RADAR_ON	// Radar map is present, visible, and fully interactive
} RadarEnum;

// --- vendor DEFINES.H: MarkType (verbatim) ---
typedef enum MarkType : unsigned char {
	MARK_UP,					//	Removed from the map.
	MARK_DOWN,				//	Placed on the map.
	MARK_CHANGE,			//	Altered in place on the map.
	MARK_CHANGE_REDRAW,	//	Redraw because of animation change.
	MARK_OVERLAP_DOWN,	// Mark overlap cells on the map
	MARK_OVERLAP_UP		// Clear overlap cells on the map
} MarkType;

// --- vendor DEFINES.H: WindowNumberType (verbatim) ---
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,				// Full screen window.
	WINDOW_ERROR,				// Library error window.
	WINDOW_TACTICAL,			// Tactical map window.
	WINDOW_MENU,				// Main selection menu.
	WINDOW_SIDEBAR,			// Sidebar (buildable list) window.
	WINDOW_EDITOR,				// Scenario editor window.
	WINDOW_PARTIAL,			// Partial object draw sub-window.
	WINDOW_CUSTOM,				// Window that can be altered depending on circumstances
	WINDOW_VIRTUAL				// Window that is used when we want to capture rendering information without actually rendering. ST - 1/15/2019 3:03PM
} WindowNumberType;

// --- vendor DEFINES.H: FacingType (verbatim) ---
typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,			// North
	FACING_NE,			// North-East
	FACING_E,			// East
	FACING_SE,			// South-East
	FACING_S,			// South
	FACING_SW,			// South-West
	FACING_W,			// West
	FACING_NW,			// North-West

	FACING_COUNT,			// Total of 8 directions (0..7).
	FACING_FIRST=0
} FacingType;

// --- vendor DEFINES.H: DirType (verbatim) ---
typedef enum DirType {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,		// Direction of harvester while unloading.
	DIR_SW_X2=(5<<5)-16,		// Direction of harvester while unloading.
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;

// --- vendor DEFINES.H: SpeedType (verbatim) ---
typedef enum SpeedType : char {
	SPEED_NONE=-1,

	SPEED_FOOT,					// Bipedal.
	SPEED_TRACK,				// Tracked locomotion.
	SPEED_WHEEL,				// Balloon tires.
	SPEED_WINGED,				// Lifter's, 'thopters, and rockets.
	SPEED_FLOAT,				// Ships.

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

// --- vendor DEFINES.H: VocType (verbatim) ---
typedef enum VocType : short {
	VOC_NONE=-1,

	VOC_GIRL_OKAY,			// "okay"
	VOC_GIRL_YEAH,			// "yeah?"
	VOC_GUY_OKAY,			//	"okay"
	VOC_GUY_YEAH,			// "yeah?"

	VOC_MINELAY1,			// mine layer sound
	VOC_ACKNOWL,			//	"acknowledged"
	VOC_AFFIRM,				//	"affirmative"
	VOC_AWAIT,				//	"awaiting orders"
	VOC_ENG_AFFIRM,		// Engineer: "affirmative"
	VOC_ENG_ENG,			// Engineer: "engineering"
	VOC_NO_PROB,			//	"not a problem"
	VOC_READY,				//	"ready and waiting"
	VOC_REPORT,				//	"reporting"
	VOC_RIGHT_AWAY,		//	"right away sir"
	VOC_ROGER,				//	"roger"
	VOC_UGOTIT,				//	"you got it"
	VOC_VEHIC,				//	"vehicle reporting"
	VOC_YESSIR,				//	"yes sir"

	VOC_SCREAM1,			//	short infantry scream
	VOC_SCREAM3,			//	short infantry scream
	VOC_SCREAM4,			//	short infantry scream
	VOC_SCREAM5,			//	short infantry scream
	VOC_SCREAM6,			//	short infantry scream
	VOC_SCREAM7,			//	short infantry scream
	VOC_SCREAM10,			//	short infantry scream
	VOC_SCREAM11,			//	short infantry scream
	VOC_YELL1,				//	long infantry scream

	VOC_CHRONO,				//	Chronosphere sound.
	VOC_CANNON1,			// Cannon sound (medium).
	VOC_CANNON2,			// Cannon sound (short).
	VOC_IRON1,
	VOC_ENG_MOVEOUT,		// Engineer: "movin' out"
	VOC_SONAR,				// sonar pulse
	VOC_SANDBAG,			// sand bag crunch
	VOC_MINEBLOW,
	VOC_CHUTE1,				// wind swoosh sound
	VOC_DOG_BARK,			// dog bark
	VOC_DOG_WHINE,			// dog whine
	VOC_DOG_GROWL2,		// strong dog growl
	VOC_FIRE_LAUNCH,		// fireball launch sound
	VOC_FIRE_EXPLODE,		// fireball explode sound
	VOC_GRENADE_TOSS,		// grenade toss
	VOC_GUN_5,				// 5 round gun burst (slow).
	VOC_GUN_7,				// 7 round gun burst (fast).
	VOC_ENG_YES,			// Engineer: "yes sir"
	VOC_GUN_RIFLE,			// Rifle shot.
	VOC_HEAL,				// Healing effect.
	VOC_DOOR,				// Hyrdrolic door.
	VOC_INVULNERABLE,		// Invulnerability effect.
	VOC_KABOOM1,			// Long explosion (muffled).
	VOC_KABOOM12,			// Very long explosion (muffled).
	VOC_KABOOM15,			// Very long explosion (muffled).
	VOC_SPLASH,				// Water splash
	VOC_KABOOM22,			// Long explosion (sharp).
	VOC_AACANON3,			// AA-Cannon
	VOC_TANYA_DIE,			// Tanya: scream
	VOC_GUN_5F,				// 5 round gun burst (fast).
	VOC_MISSILE_1,			// Missile with high tech effect.
	VOC_MISSILE_2,			// Long missile launch.
	VOC_MISSILE_3,			// Short missile launch.
	VOC_x6,
	VOC_GUN_5R,				// 5 round gun burst (rattles).
	VOC_BEEP,				// Generic beep sound.
	VOC_CLICK,				//	Generic click sound.
	VOC_SILENCER,			// Silencer.
	VOC_CANNON6,			// Long muffled cannon shot.
	VOC_CANNON7,			// Sharp mechanical cannon fire.
	VOC_TORPEDO,			// Torpedo launch.
	VOC_CANNON8,			// Sharp cannon fire.
	VOC_TESLA_POWER_UP,	// Hum charge up.
	VOC_TESLA_ZAP,			// Tesla zap effect.
	VOC_SQUISH,				// Squish effect.
	VOC_SCOLD,				// Scold bleep.
	VOC_RADAR_ON,			// Powering up electronics.
	VOC_RADAR_OFF,			// B movie power down effect.
	VOC_PLACE_BUILDING_DOWN,	// Building slam down sound.
	VOC_KABOOM30,			// Short explosion (HE).
	VOC_KABOOM25,			// Short growling explosion.
	VOC_x7,
	VOC_DOG_HURT,			//	Dog whine.
	VOC_DOG_YES,			// Dog 'yes sir'.
	VOC_CRUMBLE,			// Building crumble.
	VOC_MONEY_UP,			// Rising money tick.
	VOC_MONEY_DOWN,		// Falling money tick.
	VOC_CONSTRUCTION,		// Building construction sound.
	VOC_GAME_CLOSED,		// Long bleep.
	VOC_INCOMING_MESSAGE,	// Soft happy warble.
	VOC_SYS_ERROR,			// Sharp soft warble.
	VOC_OPTIONS_CHANGED,	// Mid range soft warble.
	VOC_GAME_FORMING,		// Long warble.
	VOC_PLAYER_LEFT,		// Chirp sequence.
	VOC_PLAYER_JOINED,	// Reverse chirp sequence.
	VOC_DEPTH_CHARGE,		// Distant explosion sound.
	VOC_CASHTURN,			// Airbrake.

	VOC_TANYA_CHEW,		// Tanya: "Chew on this"
	VOC_TANYA_ROCK,		// Tanya: "Let's rock"
	VOC_TANYA_LAUGH,		// Tanya: "ha ha ha"
	VOC_TANYA_SHAKE,		// Tanya: "Shake it baby"
	VOC_TANYA_CHING,		// Tanya: "Cha Ching"
	VOC_TANYA_GOT,			// Tanya: "That's all you got"
	VOC_TANYA_KISS,		// Tanya: "Kiss it bye bye"
	VOC_TANYA_THERE,		// Tanya: "I'm there"
	VOC_TANYA_GIVE,		// Tanya: "Give it to me"
	VOC_TANYA_YEA,			// Tanya: "Yea?"
	VOC_TANYA_YES,			// Tanya: "Yes sir?"
	VOC_TANYA_WHATS,		// Tanya: "What's up."
	VOC_WALLKILL2,			// Crushing wall sound.
	VOC_x8,
	VOC_TRIPLE_SHOT,		// Three quick shots in succession.
	VOC_SUBSHOW,			// Submarine surfacing.
	VOC_E_AH,				// Einstein "ah"
	VOC_E_OK,				// Einstein "ok"
	VOC_E_YES,				// Einstein "yes"
	VOC_TRIP_MINE,			// mine explosion sound

	VOC_SPY_COMMANDER,	// Spy: "commander?"
	VOC_SPY_YESSIR,		// Spy: "yes sir"
	VOC_SPY_INDEED,		// Spy: "indeed"
	VOC_SPY_ONWAY,			// Spy: "on my way"
	VOC_SPY_KING,			// Spy: "for king and country"
	VOC_MED_REPORTING,	// Medic: "reporting"
	VOC_MED_YESSIR,		// Medic: "yes sir"
	VOC_MED_AFFIRM,		// Medic: "affirmative"
	VOC_MED_MOVEOUT,		// Medic: "movin' out"
	VOC_BEEP_SELECT,		// map selection beep

	VOC_THIEF_YEA,			// Thief: "yea?"

#ifdef FIXIT_ANTS
	VOC_ANTDIE,
	VOC_ANTBITE,
#else
	VOC_x9,
	VOC_x10,
#endif

	VOC_THIEF_MOVEOUT,	// Thief: "movin' out"
	VOC_THIEF_OKAY,		// Thief: "ok"
	VOC_x11,
	VOC_THIEF_WHAT,		// Thief: "what"
	VOC_THIEF_AFFIRM,		// Thief: "affirmative"

	VOC_STAVCMDR,
	VOC_STAVCRSE,
	VOC_STAVYES,
	VOC_STAVMOV,
	VOC_BUZZY1,
	VOC_RAMBO1,
	VOC_RAMBO2,
	VOC_RAMBO3,

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	VOC_MECHYES1,
	VOC_MECHHOWDY1,
	VOC_MECHRISE1,
	VOC_MECHHUH1,
	VOC_MECHHEAR1,
	VOC_MECHLAFF1,
	VOC_MECHBOSS1,
	VOC_MECHYEEHAW1,
	VOC_MECHHOTDIG1,
	VOC_MECHWRENCH1,
	VOC_STBURN1,
	VOC_STCHRGE1,
	VOC_STCRISP1,
	VOC_STDANCE1,
	VOC_STJUICE1,
	VOC_STJUMP1,
	VOC_STLIGHT1,
	VOC_STPOWER1,
	VOC_STSHOCK1,
	VOC_STYES1,

	VOC_CHRONOTANK1,
	VOC_MECH_FIXIT1,
	VOC_MAD_CHARGE,
	VOC_MAD_EXPLODE,
	VOC_SHOCK_TROOP1,

	VOC_BEACON,

#endif
	VOC_BEACON,
	VOC_COUNT,
	VOC_FIRST=0
} VocType;

// --- vendor DEFINES.H: VoxType (verbatim) ---
typedef enum VoxType : char {
	VOX_NONE=-1,
	VOX_ACCOMPLISHED,					//	mission accomplished
	VOX_FAIL,							//	your mission has failed
	VOX_NO_FACTORY,					//	unable to comply, building in progress
	VOX_CONSTRUCTION,					//	construction complete
	VOX_UNIT_READY,					// unit ready
	VOX_NEW_CONSTRUCT,				//	new construction options
	VOX_DEPLOY,							//	cannot deploy here
	VOX_STRUCTURE_DESTROYED,		// structure destroyed
	VOX_INSUFFICIENT_POWER,			// insufficient power
	VOX_NO_CASH,						//	insufficient funds
	VOX_CONTROL_EXIT,					//	battle control terminated
	VOX_REINFORCEMENTS,				//	reinforcements have arrived
	VOX_CANCELED,						//	canceled
	VOX_BUILDING,						//	building
	VOX_LOW_POWER,						//	low power
	VOX_NEED_MO_MONEY,				//	need more funds
	VOX_BASE_UNDER_ATTACK,			//	our base is under attack
	VOX_UNABLE_TO_BUILD,				//	unable to build more
	VOX_PRIMARY_SELECTED,			//	primary building selected
#ifdef ENGLISH
	VOX_MADTANK_DEPLOYED,			// M.A.D. Tank Deployed
#else
	VOX_none3,
#endif
	VOX_none4,
	VOX_UNIT_LOST,						//	unit lost
	VOX_SELECT_TARGET,				// select target
	VOX_PREPARE,						//	enemy approaching
	VOX_NEED_MO_CAPACITY,			//	silos needed
	VOX_SUSPENDED,						//	on hold
	VOX_REPAIRING,						//	repairing
	VOX_none5,
	VOX_none6,
	VOX_AIRCRAFT_LOST,
	VOX_none7,
	VOX_ALLIED_FORCES_APPROACHING,
	VOX_ALLIED_APPROACHING,
	VOX_none8,
	VOX_none9,
	VOX_BUILDING_INFILTRATED,
	VOX_CHRONO_CHARGING,
	VOX_CHRONO_READY,
	VOX_CHRONO_TEST,
	VOX_HQ_UNDER_ATTACK,
	VOX_CENTER_DEACTIVATED,
	VOX_CONVOY_APPROACHING,
	VOX_CONVOY_UNIT_LOST,
	VOX_EXPLOSIVE_PLACED,
	VOX_MONEY_STOLEN,
	VOX_SHIP_LOST,
	VOX_SATALITE_LAUNCHED,
	VOX_SONAR_AVAILABLE,
	VOX_none10,
	VOX_SOVIET_FORCES_APPROACHING,
	VOX_SOVIET_REINFORCEMENTS,
	VOX_TRAINING,
	VOX_ABOMB_READY,
	VOX_ABOMB_LAUNCH,
	VOX_ALLIES_N,
	VOX_ALLIES_S,
	VOX_ALLIES_E,
	VOX_ALLIES_W,
	VOX_OBJECTIVE1,
	VOX_OBJECTIVE2,
	VOX_OBJECTIVE3,
	VOX_IRON_CHARGING,
	VOX_IRON_READY,
	VOX_RESCUED,
	VOX_OBJECTIVE_NOT,
	VOX_SIGNAL_N,
	VOX_SIGNAL_S,
	VOX_SIGNAL_E,
	VOX_SIGNAL_W,
	VOX_SPY_PLANE,
	VOX_FREED,
	VOX_UPGRADE_ARMOR,
	VOX_UPGRADE_FIREPOWER,
	VOX_UPGRADE_SPEED,
	VOX_MISSION_TIMER,
	VOX_UNIT_FULL,
	VOX_UNIT_REPAIRED,
	VOX_TIME_40,
	VOX_TIME_30,
	VOX_TIME_20,
	VOX_TIME_10,
	VOX_TIME_5,
	VOX_TIME_4,
	VOX_TIME_3,
	VOX_TIME_2,
	VOX_TIME_1,
	VOX_TIME_STOP,
	VOX_UNIT_SOLD,
	VOX_TIMER_STARTED,
	VOX_TARGET_RESCUED,
	VOX_TARGET_FREED,
	VOX_TANYA_RESCUED,
	VOX_STRUCTURE_SOLD,
	VOX_SOVIET_FORCES_FALLEN,
	VOX_SOVIET_SELECTED,
	VOX_SOVIET_EMPIRE_FALLEN,
	VOX_OPERATION_TERMINATED,
	VOX_OBJECTIVE_REACHED,
	VOX_OBJECTIVE_NOT_REACHED,
	VOX_OBJECTIVE_MET,
	VOX_MERCENARY_RESCUED,
	VOX_MERCENARY_FREED,
	VOX_KOSOYGEN_FREED,
	VOX_FLARE_DETECTED,
	VOX_COMMANDO_RESCUED,
	VOX_COMMANDO_FREED,
	VOX_BUILDING_IN_PROGRESS,
	VOX_ATOM_PREPPING,
	VOX_ALLIED_SELECTED,
	VOX_ABOMB_PREPPING,
	VOX_ATOM_LAUNCHED,
	VOX_ALLIED_FORCES_FALLEN,
	VOX_ABOMB_AVAILABLE,
	VOX_ALLIED_REINFORCEMENTS,
	VOX_SAVE1,
	VOX_LOAD1,

	VOX_COUNT,
	VOX_FIRST=0
} VoxType;

// --- vendor DEFINES.H: TemplateType (verbatim) ---
typedef enum TemplateType : unsigned short {
	TEMPLATE_CLEAR1,
	TEMPLATE_WATER,			// This must be the first non-clear template.
	TEMPLATE_WATER2,
	TEMPLATE_SHORE01,
	TEMPLATE_SHORE02,
	TEMPLATE_SHORE03,
	TEMPLATE_SHORE04,
	TEMPLATE_SHORE05,
	TEMPLATE_SHORE06,
	TEMPLATE_SHORE07,
	TEMPLATE_SHORE08,
	TEMPLATE_SHORE09,
	TEMPLATE_SHORE10,
	TEMPLATE_SHORE11,
	TEMPLATE_SHORE12,
	TEMPLATE_SHORE13,
	TEMPLATE_SHORE14,
	TEMPLATE_SHORE15,
	TEMPLATE_SHORE16,
	TEMPLATE_SHORE17,
	TEMPLATE_SHORE18,
	TEMPLATE_SHORE19,
	TEMPLATE_SHORE20,
	TEMPLATE_SHORE21,
	TEMPLATE_SHORE22,
	TEMPLATE_SHORE23,
	TEMPLATE_SHORE24,
	TEMPLATE_SHORE25,
	TEMPLATE_SHORE26,
	TEMPLATE_SHORE27,
	TEMPLATE_SHORE28,
	TEMPLATE_SHORE29,
	TEMPLATE_SHORE30,
	TEMPLATE_SHORE31,
	TEMPLATE_SHORE32,
	TEMPLATE_SHORE33,
	TEMPLATE_SHORE34,
	TEMPLATE_SHORE35,
	TEMPLATE_SHORE36,
	TEMPLATE_SHORE37,
	TEMPLATE_SHORE38,
	TEMPLATE_SHORE39,
	TEMPLATE_SHORE40,
	TEMPLATE_SHORE41,
	TEMPLATE_SHORE42,
	TEMPLATE_SHORE43,
	TEMPLATE_SHORE44,
	TEMPLATE_SHORE45,
	TEMPLATE_SHORE46,
	TEMPLATE_SHORE47,
	TEMPLATE_SHORE48,
	TEMPLATE_SHORE49,
	TEMPLATE_SHORE50,
	TEMPLATE_SHORE51,
	TEMPLATE_SHORE52,
	TEMPLATE_SHORE53,
	TEMPLATE_SHORE54,
	TEMPLATE_SHORE55,
	TEMPLATE_SHORE56,
	TEMPLATE_SHORECLIFF01,
	TEMPLATE_SHORECLIFF02,
	TEMPLATE_SHORECLIFF03,
	TEMPLATE_SHORECLIFF04,
	TEMPLATE_SHORECLIFF05,
	TEMPLATE_SHORECLIFF06,
	TEMPLATE_SHORECLIFF07,
	TEMPLATE_SHORECLIFF08,
	TEMPLATE_SHORECLIFF09,
	TEMPLATE_SHORECLIFF10,
	TEMPLATE_SHORECLIFF11,
	TEMPLATE_SHORECLIFF12,
	TEMPLATE_SHORECLIFF13,
	TEMPLATE_SHORECLIFF14,
	TEMPLATE_SHORECLIFF15,
	TEMPLATE_SHORECLIFF16,
	TEMPLATE_SHORECLIFF17,
	TEMPLATE_SHORECLIFF18,
	TEMPLATE_SHORECLIFF19,
	TEMPLATE_SHORECLIFF20,
	TEMPLATE_SHORECLIFF21,
	TEMPLATE_SHORECLIFF22,
	TEMPLATE_SHORECLIFF23,
	TEMPLATE_SHORECLIFF24,
	TEMPLATE_SHORECLIFF25,
	TEMPLATE_SHORECLIFF26,
	TEMPLATE_SHORECLIFF27,
	TEMPLATE_SHORECLIFF28,
	TEMPLATE_SHORECLIFF29,
	TEMPLATE_SHORECLIFF30,
	TEMPLATE_SHORECLIFF31,
	TEMPLATE_SHORECLIFF32,
	TEMPLATE_SHORECLIFF33,
	TEMPLATE_SHORECLIFF34,
	TEMPLATE_SHORECLIFF35,
	TEMPLATE_SHORECLIFF36,
	TEMPLATE_SHORECLIFF37,
	TEMPLATE_SHORECLIFF38,
	TEMPLATE_BOULDER1,
	TEMPLATE_BOULDER2,
	TEMPLATE_BOULDER3,
	TEMPLATE_BOULDER4,
	TEMPLATE_BOULDER5,
	TEMPLATE_BOULDER6,
	TEMPLATE_PATCH01,
	TEMPLATE_PATCH02,
	TEMPLATE_PATCH03,
	TEMPLATE_PATCH04,
	TEMPLATE_PATCH07,
	TEMPLATE_PATCH08,
	TEMPLATE_PATCH13,
	TEMPLATE_PATCH14,
	TEMPLATE_PATCH15,
	TEMPLATE_RIVER01,
	TEMPLATE_RIVER02,
	TEMPLATE_RIVER03,
	TEMPLATE_RIVER04,
	TEMPLATE_RIVER05,
	TEMPLATE_RIVER06,
	TEMPLATE_RIVER07,
	TEMPLATE_RIVER08,
	TEMPLATE_RIVER09,
	TEMPLATE_RIVER10,
	TEMPLATE_RIVER11,
	TEMPLATE_RIVER12,
	TEMPLATE_RIVER13,
	TEMPLATE_FALLS1,
	TEMPLATE_FALLS1A,
	TEMPLATE_FALLS2,
	TEMPLATE_FALLS2A,
	TEMPLATE_FORD1,
	TEMPLATE_FORD2,
	TEMPLATE_BRIDGE1,
	TEMPLATE_BRIDGE1D,
	TEMPLATE_BRIDGE2,
	TEMPLATE_BRIDGE2D,
	TEMPLATE_SLOPE01,
	TEMPLATE_SLOPE02,
	TEMPLATE_SLOPE03,
	TEMPLATE_SLOPE04,
	TEMPLATE_SLOPE05,
	TEMPLATE_SLOPE06,
	TEMPLATE_SLOPE07,
	TEMPLATE_SLOPE08,
	TEMPLATE_SLOPE09,
	TEMPLATE_SLOPE10,
	TEMPLATE_SLOPE11,
	TEMPLATE_SLOPE12,
	TEMPLATE_SLOPE13,
	TEMPLATE_SLOPE14,
	TEMPLATE_SLOPE15,
	TEMPLATE_SLOPE16,
	TEMPLATE_SLOPE17,
	TEMPLATE_SLOPE18,
	TEMPLATE_SLOPE19,
	TEMPLATE_SLOPE20,
	TEMPLATE_SLOPE21,
	TEMPLATE_SLOPE22,
	TEMPLATE_SLOPE23,
	TEMPLATE_SLOPE24,
	TEMPLATE_SLOPE25,
	TEMPLATE_SLOPE26,
	TEMPLATE_SLOPE27,
	TEMPLATE_SLOPE28,
	TEMPLATE_SLOPE29,
	TEMPLATE_SLOPE30,
	TEMPLATE_SLOPE31,
	TEMPLATE_SLOPE32,
	TEMPLATE_SLOPE33,
	TEMPLATE_SLOPE34,
	TEMPLATE_SLOPE35,
	TEMPLATE_SLOPE36,
	TEMPLATE_SLOPE37,
	TEMPLATE_SLOPE38,
	TEMPLATE_ROAD01,
	TEMPLATE_ROAD02,
	TEMPLATE_ROAD03,
	TEMPLATE_ROAD04,
	TEMPLATE_ROAD05,
	TEMPLATE_ROAD06,
	TEMPLATE_ROAD07,
	TEMPLATE_ROAD08,
	TEMPLATE_ROAD09,
	TEMPLATE_ROAD10,
	TEMPLATE_ROAD11,
	TEMPLATE_ROAD12,
	TEMPLATE_ROAD13,
	TEMPLATE_ROAD14,
	TEMPLATE_ROAD15,
	TEMPLATE_ROAD16,
	TEMPLATE_ROAD17,
	TEMPLATE_ROAD18,
	TEMPLATE_ROAD19,
	TEMPLATE_ROAD20,
	TEMPLATE_ROAD21,
	TEMPLATE_ROAD22,
	TEMPLATE_ROAD23,
	TEMPLATE_ROAD24,
	TEMPLATE_ROAD25,
	TEMPLATE_ROAD26,
	TEMPLATE_ROAD27,
	TEMPLATE_ROAD28,
	TEMPLATE_ROAD29,
	TEMPLATE_ROAD30,
	TEMPLATE_ROAD31,
	TEMPLATE_ROAD32,
	TEMPLATE_ROAD33,
	TEMPLATE_ROAD34,
	TEMPLATE_ROAD35,
	TEMPLATE_ROAD36,
	TEMPLATE_ROAD37,
	TEMPLATE_ROAD38,
	TEMPLATE_ROAD39,
	TEMPLATE_ROAD40,
	TEMPLATE_ROAD41,
	TEMPLATE_ROAD42,
	TEMPLATE_ROAD43,
	TEMPLATE_ROUGH01,
	TEMPLATE_ROUGH02,
	TEMPLATE_ROUGH03,
	TEMPLATE_ROUGH04,
	TEMPLATE_ROUGH05,
	TEMPLATE_ROUGH06,
	TEMPLATE_ROUGH07,
	TEMPLATE_ROUGH08,
	TEMPLATE_ROUGH09,
	TEMPLATE_ROUGH10,
	TEMPLATE_ROUGH11,
	TEMPLATE_ROAD44,
	TEMPLATE_ROAD45,
	TEMPLATE_RIVER14,
	TEMPLATE_RIVER15,
	TEMPLATE_RIVERCLIFF01,
	TEMPLATE_RIVERCLIFF02,
	TEMPLATE_RIVERCLIFF03,
	TEMPLATE_RIVERCLIFF04,
	TEMPLATE_BRIDGE_1A,
	TEMPLATE_BRIDGE_1B,
	TEMPLATE_BRIDGE_1C,
	TEMPLATE_BRIDGE_2A,
	TEMPLATE_BRIDGE_2B,
	TEMPLATE_BRIDGE_2C,
	TEMPLATE_BRIDGE_3A,
	TEMPLATE_BRIDGE_3B,
	TEMPLATE_BRIDGE_3C,
	TEMPLATE_BRIDGE_3D,
	TEMPLATE_BRIDGE_3E,
	TEMPLATE_BRIDGE_3F,
	TEMPLATE_F01,
	TEMPLATE_F02,
	TEMPLATE_F03,
	TEMPLATE_F04,
	TEMPLATE_F05,
	TEMPLATE_F06,

	// Custom interior pieces.
	TEMPLATE_ARRO0001,
	TEMPLATE_ARRO0002,
	TEMPLATE_ARRO0003,
	TEMPLATE_ARRO0004,
	TEMPLATE_ARRO0005,
	TEMPLATE_ARRO0006,
	TEMPLATE_ARRO0007,
	TEMPLATE_ARRO0008,
	TEMPLATE_ARRO0009,
	TEMPLATE_ARRO0010,
	TEMPLATE_ARRO0011,
	TEMPLATE_ARRO0012,
	TEMPLATE_ARRO0013,
	TEMPLATE_ARRO0014,
	TEMPLATE_ARRO0015,
	TEMPLATE_FLOR0001,
	TEMPLATE_FLOR0002,
	TEMPLATE_FLOR0003,
	TEMPLATE_FLOR0004,
	TEMPLATE_FLOR0005,
	TEMPLATE_FLOR0006,
	TEMPLATE_FLOR0007,
	TEMPLATE_GFLR0001,
	TEMPLATE_GFLR0002,
	TEMPLATE_GFLR0003,
	TEMPLATE_GFLR0004,
	TEMPLATE_GFLR0005,
	TEMPLATE_GSTR0001,
	TEMPLATE_GSTR0002,
	TEMPLATE_GSTR0003,
	TEMPLATE_GSTR0004,
	TEMPLATE_GSTR0005,
	TEMPLATE_GSTR0006,
	TEMPLATE_GSTR0007,
	TEMPLATE_GSTR0008,
	TEMPLATE_GSTR0009,
	TEMPLATE_GSTR0010,
	TEMPLATE_GSTR0011,
	TEMPLATE_LWAL0001,
	TEMPLATE_LWAL0002,
	TEMPLATE_LWAL0003,
	TEMPLATE_LWAL0004,
	TEMPLATE_LWAL0005,
	TEMPLATE_LWAL0006,
	TEMPLATE_LWAL0007,
	TEMPLATE_LWAL0008,
	TEMPLATE_LWAL0009,
	TEMPLATE_LWAL0010,
	TEMPLATE_LWAL0011,
	TEMPLATE_LWAL0012,
	TEMPLATE_LWAL0013,
	TEMPLATE_LWAL0014,
	TEMPLATE_LWAL0015,
	TEMPLATE_LWAL0016,
	TEMPLATE_LWAL0017,
	TEMPLATE_LWAL0018,
	TEMPLATE_LWAL0019,
	TEMPLATE_LWAL0020,
	TEMPLATE_LWAL0021,
	TEMPLATE_LWAL0022,
	TEMPLATE_LWAL0023,
	TEMPLATE_LWAL0024,
	TEMPLATE_LWAL0025,
	TEMPLATE_LWAL0026,
	TEMPLATE_LWAL0027,
	TEMPLATE_STRP0001,
	TEMPLATE_STRP0002,
	TEMPLATE_STRP0003,
	TEMPLATE_STRP0004,
	TEMPLATE_STRP0005,
	TEMPLATE_STRP0006,
	TEMPLATE_STRP0007,
	TEMPLATE_STRP0008,
	TEMPLATE_STRP0009,
	TEMPLATE_STRP0010,
	TEMPLATE_STRP0011,
	TEMPLATE_WALL0001,
	TEMPLATE_WALL0002,
	TEMPLATE_WALL0003,
	TEMPLATE_WALL0004,
	TEMPLATE_WALL0005,
	TEMPLATE_WALL0006,
	TEMPLATE_WALL0007,
	TEMPLATE_WALL0008,
	TEMPLATE_WALL0009,
	TEMPLATE_WALL0010,
	TEMPLATE_WALL0011,
	TEMPLATE_WALL0012,
	TEMPLATE_WALL0013,
	TEMPLATE_WALL0014,
	TEMPLATE_WALL0015,
	TEMPLATE_WALL0016,
	TEMPLATE_WALL0017,
	TEMPLATE_WALL0018,
	TEMPLATE_WALL0019,
	TEMPLATE_WALL0020,
	TEMPLATE_WALL0021,
	TEMPLATE_WALL0022,
	TEMPLATE_WALL0023,
	TEMPLATE_WALL0024,
	TEMPLATE_WALL0025,
	TEMPLATE_WALL0026,
	TEMPLATE_WALL0027,
	TEMPLATE_WALL0028,
	TEMPLATE_WALL0029,
	TEMPLATE_WALL0030,
	TEMPLATE_WALL0031,
	TEMPLATE_WALL0032,
	TEMPLATE_WALL0033,
	TEMPLATE_WALL0034,
	TEMPLATE_WALL0035,
	TEMPLATE_WALL0036,
	TEMPLATE_WALL0037,
	TEMPLATE_WALL0038,
	TEMPLATE_WALL0039,
	TEMPLATE_WALL0040,
	TEMPLATE_WALL0041,
	TEMPLATE_WALL0042,
	TEMPLATE_WALL0043,
	TEMPLATE_WALL0044,
	TEMPLATE_WALL0045,
	TEMPLATE_WALL0046,
	TEMPLATE_WALL0047,
	TEMPLATE_WALL0048,
	TEMPLATE_WALL0049,
	TEMPLATE_BRIDGE1H,
	TEMPLATE_BRIDGE2H,
	TEMPLATE_BRIDGE_1AX,
	TEMPLATE_BRIDGE_2AX,
	TEMPLATE_BRIDGE1X,
	TEMPLATE_BRIDGE2X,

	TEMPLATE_XTRA0001,
	TEMPLATE_XTRA0002,
	TEMPLATE_XTRA0003,
	TEMPLATE_XTRA0004,
	TEMPLATE_XTRA0005,
	TEMPLATE_XTRA0006,
	TEMPLATE_XTRA0007,
	TEMPLATE_XTRA0008,
	TEMPLATE_XTRA0009,
	TEMPLATE_XTRA0010,
	TEMPLATE_XTRA0011,
	TEMPLATE_XTRA0012,
	TEMPLATE_XTRA0013,
	TEMPLATE_XTRA0014,
	TEMPLATE_XTRA0015,
	TEMPLATE_XTRA0016,

#ifdef FIXIT_ANTS
	TEMPLATE_HILL01,
#endif


	TEMPLATE_COUNT,
	TEMPLATE_NONE=65535,
	TEMPLATE_FIRST=0
} TemplateType;

// --- vendor DEFINES.H: WarheadType (verbatim) ---
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,

	WARHEAD_SA,					// Small arms -- good against infantry.
	WARHEAD_HE,					//	High explosive -- good against buildings & infantry.
	WARHEAD_AP,					// Armor piercing -- good against armor.
	WARHEAD_FIRE,				// Incendiary -- Good against flammables.
	WARHEAD_HOLLOW_POINT,	// Sniper bullet type.
	WARHEAD_TESLA,				// Electrocution warhead for infantrymen
	WARHEAD_DOG,				// Slavering attack beast mauling infantryman
	WARHEAD_NUKE,				// Nuclear missile
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	WARHEAD_MECHANICAL,		// repair weapon for vehicles
#endif
	WARHEAD_COUNT,
	WARHEAD_FIRST=0
} WarheadType;

typedef enum GameEnum {
	GAME_NORMAL,									// not multiplayer
	GAME_MODEM,										// modem game
	GAME_NULL_MODEM,								// NULL-modem
	GAME_IPX,										// IPX Network game
	GAME_INTERNET,									// Internet H2H
	GAME_SKIRMISH,									// 1 plr vs. AI's
	GAME_TEN,										// TEN Network game
	GAME_MPATH,										// MPath Network game
	GAME_GLYPHX_MULTIPLAYER						// Multiplayer game controlled by the GLYPHX engine. ST - 5/14/2019 11:41AM
} GameType;

// =====================================================================
// Game-core stub model (Lane H2 follow-up). Recorder-style flattened
// classes: only the slice DLLInterface.cpp reaches. Methods return
// zero/default values; fields are plain storage. Implementations of
// the non-inline members live in dllinterfacestub.cpp.
// =====================================================================
#include <chrono>
template <typename To, typename Rep, typename Period, typename Clock>
std::chrono::time_point<Clock, To> floor(std::chrono::time_point<Clock, std::chrono::duration<Rep, Period> > tp) { return std::chrono::time_point_cast<To>(tp); }

#define MAX_PLAYERS 8
#define MAX_TEAMS 10
#define HOUSE_NAME_MAX 12
#define MPLAYER_NAME_MAX 12
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)
#define MAX_EVENTS 256
#define TICKS_PER_SECOND 15
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H
#define ALWAYS_RELOAD_CD 1000
#define TXT_NONE 0
#define TXT_COMPUTER 294
#define TXT_POWER_AAGUN 513
#define TXT_POWER_TESLA 514
#define TXT_LOW_POWER 515
#define TXT_INSUFFICIENT_FUNDS 555
#ifndef UNREFERENCED_PARAMETER
#define UNREFERENCED_PARAMETER(x) ((void)(x))
#endif
#define ABS(x) ((x) < 0 ? -(x) : (x))

typedef cnc_long TARGET;
#define TARGET_NONE ((TARGET)0)
typedef cnc_long fixed_t_placeholder_never_used;
typedef int LEPTON_T;

enum ContextType {
	IN_JUV = 2
};

typedef enum KeyNumType {
	KN_NONE = 0,
	KN_LMOUSE = 0x01,
	KN_RMOUSE = 0x02,
	KN_LCTRL = 0x11,
	KN_LALT = 0x12,
	KN_LSHIFT = 0x10,
	KN_RLSE_BIT = 0x800
} KeyNumType;

typedef enum LayerType {
	LAYER_NONE = -1,
	LAYER_SURFACE,
	LAYER_GROUND,
	LAYER_AIR,
	LAYER_TOP,
	LAYER_COUNT
} LayerType;

template <typename A, typename B> A min(A a, B b) { return a < b ? a : static_cast<A>(b); }
template <typename A, typename B> A max(A a, B b) { return a > b ? a : static_cast<A>(b); }
template <typename A, typename B> A MIN(A a, B b) { return a < b ? a : static_cast<A>(b); }
template <typename A, typename B> A MAX(A a, B b) { return a > b ? a : static_cast<A>(b); }
enum WindowIndexType { WINDOWX, WINDOWY, WINDOWWIDTH, WINDOWHEIGHT, WINDOWFCOL, WINDOWBCOL, WINDOWCURSORX, WINDOWCURSORY, WINDOWPADDING = 0x1000 };
#define SPC_CHRONO2 (SPC_COUNT)
#define UNIT_MAX 500
#define HOUSEF_SPAIN (1 << HOUSE_SPAIN)
#define HOUSEF_GREECE (1 << HOUSE_GREECE)
#define HOUSEF_USSR (1 << HOUSE_USSR)
#define HOUSEF_ENGLAND (1 << HOUSE_ENGLAND)
#define HOUSEF_UKRAINE (1 << HOUSE_UKRAINE)
#define HOUSEF_GERMANY (1 << HOUSE_GERMANY)
#define HOUSEF_FRANCE (1 << HOUSE_FRANCE)
#define HOUSEF_TURKEY (1 << HOUSE_TURKEY)
#define HOUSEF_GOOD (1 << HOUSE_GOOD)
#define HOUSEF_BAD (1 << HOUSE_BAD)
#define HOUSEF_NEUTRAL (1 << HOUSE_NEUTRAL)
#define HOUSEF_ALLIES (HOUSEF_ENGLAND|HOUSEF_SPAIN|HOUSEF_GREECE|HOUSEF_GERMANY|HOUSEF_FRANCE|HOUSEF_TURKEY|HOUSEF_GOOD)
inline HousesType &operator++(HousesType &v) { return v = static_cast<HousesType>(v + 1); }
inline HousesType operator++(HousesType &v, int) { HousesType old = v; ++v; return old; }
inline StructType &operator++(StructType &v) { return v = static_cast<StructType>(v + 1); }
inline StructType operator++(StructType &v, int) { StructType old = v; ++v; return old; }
inline UnitType &operator++(UnitType &v) { return v = static_cast<UnitType>(v + 1); }
inline UnitType operator++(UnitType &v, int) { UnitType old = v; ++v; return old; }
inline InfantryType &operator++(InfantryType &v) { return v = static_cast<InfantryType>(v + 1); }
inline InfantryType operator++(InfantryType &v, int) { InfantryType old = v; ++v; return old; }
inline AircraftType &operator++(AircraftType &v) { return v = static_cast<AircraftType>(v + 1); }
inline AircraftType operator++(AircraftType &v, int) { AircraftType old = v; ++v; return old; }
inline VesselType &operator++(VesselType &v) { return v = static_cast<VesselType>(v + 1); }
inline VesselType operator++(VesselType &v, int) { VesselType old = v; ++v; return old; }
inline FacingType &operator++(FacingType &v) { return v = static_cast<FacingType>(v + 1); }
inline FacingType operator++(FacingType &v, int) { FacingType old = v; ++v; return old; }

typedef enum ShapeFlagsStub : unsigned short {
	SHAPE_NORMAL = 0x0000,
	SHAPE_HORZ_REV = 0x0001,
	SHAPE_VERT_REV = 0x0002,
	SHAPE_SCALING = 0x0004,
	SHAPE_VIEWPORT_REL = 0x0010,
	SHAPE_WIN_REL = 0x0010,
	SHAPE_CENTER = 0x0020,
	SHAPE_BOTTOM = 0x0040,
	SHAPE_FADING = 0x0100,
	SHAPE_PREDATOR = 0x0200,
	SHAPE_COMPACT = 0x0400,
	SHAPE_PRIORITY = 0x0800,
	SHAPE_GHOST = 0x1000,
	SHAPE_SHADOW = 0x2000,
	SHAPE_PARTIAL = 0x4000,
	SHAPE_COLOR = 0x8000
} ShapeFlagsStub;

typedef struct NodeNameTag {
	char Name[MPLAYER_NAME_MAX];
	cnc_ulong Address;
	union {
		struct {
			unsigned char IsOpen;
			cnc_ulong LastTime;
		} Game;
		struct {
			HousesType House;
			PlayerColorType Color;
			HousesType ID;
			int ProcessTime;
		} Player;
		struct {
			cnc_ulong LastTime;
			unsigned char LastChance;
			PlayerColorType Color;
		} Chat;
	};
} NodeNameType;

struct TeamFormDataStruct {
	int TeamSpeed[HOUSE_COUNT];
	int TeamMaxSpeed[HOUSE_COUNT];
};

class HouseClass;
class ObjectClass;
class TechnoClass;
class FootClass;
class InfantryClass;
class UnitClass;
class BuildingClass;
class AircraftClass;
class VesselClass;
class AnimClass;
class BulletClass;
class OverlayClass;
class SmudgeClass;
class TerrainClass;
class ObjectTypeClass;
class TechnoTypeClass;
class FootTypeClass;
class InfantryTypeClass;
class UnitTypeClass;
class BuildingTypeClass;
class AircraftTypeClass;
class VesselTypeClass;
class OverlayTypeClass;
class SmudgeTypeClass;
class AnimTypeClass;
class HouseTypeClass;
class WeaponTypeClass;
class FactoryClass;
class CellClass;
class TemplateTypeClass;
class EventClass;
class TargetClass;
class SuperClass;
class SidebarGlyphxClass;
class GraphicBufferClass;
class GraphicViewPortClass;
class PaletteClass;
class GadgetClass;
class DisplayClass;
class SidebarClass;
class MouseClass;
class ScenarioClass;
class SessionClass;
class PlayerClass;
class GameOptionsClass;
class RulesClass;
class SpecialClass;
class LogicClass;
class CarryoverClass;
class ChronalVortexClass;
class KeyboardClass;
class ThemeClass;
class Straw;
class Pipe;
class CCFileClass;
class INIClass;
class MFCD;
class TimerClassStub;

template <typename T>
class DynamicVectorClass {
public:
	DynamicVectorClass() : count_(0) {}
	int Count() const { return count_; }
	bool Add(T value) { (void)value; return true; }
	bool Delete(T value) { (void)value; return true; }
	void Clear() { count_ = 0; }
	T &operator[](int index) { (void)index; return storage_; }
	T operator[](int index) const { (void)index; return storage_; }
private:
	int count_;
	T storage_;
};

template <typename T>
class TFixedIHeapClass {
public:
	int Count() const { return 0; }
	int Avail() const { return 0; }
	T *Ptr(int index) { (void)index; return 0; }
	T *Raw_Ptr(int index) { (void)index; return 0; }
	int ID(T *object) { (void)object; return 0; }
};

template <typename T, int MAX, int FIRST>
class DynamicVectorArrayClass {
public:
	int Count() const { return 0; }
	T operator[](int index) { (void)index; return T(); }
	DynamicVectorClass<T> &Raw(int index) { (void)index; return raw_; }
	void Set_Active_Context(HousesType house) { (void)house; }
	void Clear_All() {}
private:
	DynamicVectorClass<T> raw_;
};

template <typename T, int MAX>
class QueueClass {
public:
	int Count;
	QueueClass() : Count(0), current_(0) {}
	bool Add(T const &value) { (void)value; return true; }
	T &First() { return storage_; }
	T &operator[](int index) { (void)index; return storage_; }
	void Next() { ++current_; }
private:
	T storage_;
	int current_;
};

class TargetClass {
public:
	TargetClass() : value_(0) {}
	TargetClass(ObjectClass *object) : value_(0) { (void)object; }
	TargetClass(ObjectClass const *object) : value_(0) { (void)object; }
	TargetClass(CELL cell) : value_(cell) {}
	operator TARGET() const { return value_; }
private:
	TARGET value_;
};

class TimerClassStub {
public:
	bool Is_Active() const { return false; }
	bool Was_Started() const { return false; }
	int Value() const { return 0; }
	void Start() {}
	TimerClassStub &operator=(int value) { (void)value; return *this; }
	int operator/(int divisor) const { (void)divisor; return 0; }
};

class Straw {
public:
	int Get(void *buffer, int size) { (void)buffer; return size; }
	int Read(void *buffer, int size) { (void)buffer; return size; }
	bool Is_Available() const { return false; }
};

class Pipe {
public:
	int Put(void const *buffer, int size) { (void)buffer; return size; }
};

class CCFileClass {
public:
	CCFileClass() {}
	CCFileClass(char const *name) { (void)name; }
	int Get(void *buffer, int size) { (void)buffer; return size; }
	int Read(void *buffer, int size) { (void)buffer; return size; }
	bool Is_Available() const { return false; }
	static void Clear_Search_Drives() {}
	static void Reset_Raw_Path() {}
	static void Set_Search_Drives(char const *path) { (void)path; }
};

class INIClass {
public:
	bool Load(char const *name) { (void)name; return false; }
	bool Load(CCFileClass &file) { (void)file; return false; }
	char const *Get_String(char const *section, char const *key, char const *def) { (void)section; (void)key; return def; }
	void Get_String(char const *section, char const *key, char const *def, char *buffer, int size) { (void)section; (void)key; (void)def; (void)buffer; (void)size; }
	bool Get_Bool(char const *section, char const *key, bool def) { (void)section; (void)key; return def; }
};

class MFCD {
public:
	static void const *Retrieve(char const *name) { (void)name; return 0; }
};

class GraphicBufferClass {
public:
	GraphicBufferClass() : width_(0), height_(0) {}
	GraphicBufferClass(int width, int height) : width_(width), height_(height) {}
	void Clear(unsigned char color) { (void)color; }
	void Clear() {}
	unsigned char *Get_Buffer() { return 0; }
	cnc_long Get_Size() const { return 0; }
	int Get_Width() const { return width_; }
	int Get_Height() const { return height_; }
	GraphicBufferClass *Get_Graphic_Buffer() { return this; }
private:
	int width_;
	int height_;
};

class GraphicViewPortClass {
public:
	GraphicViewPortClass() {}
	GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height) { (void)buffer; (void)x; (void)y; (void)width; (void)height; }
	GraphicBufferClass *Get_Graphic_Buffer() { return 0; }
	void Clear() {}
	void Clear(unsigned char color) { (void)color; }
};

class PaletteClass {
public:
	unsigned char *Get_Data() { return data_; }
private:
	unsigned char data_[768];
};

class GadgetClass {
public:
	enum GadgetEnum {
		LEFTPRESS = 0x0001,
		LEFTRELEASE = 0x0004,
		RIGHTPRESS = 0x0010,
		RIGHTRELEASE = 0x0040
	};
	bool Clicked_On(KeyNumType key, int event, int x, int y) { (void)key; (void)event; (void)x; (void)y; return false; }
	bool Selection_At_Mouse(int event, KeyNumType key) { (void)event; (void)key; return false; }
	bool Command_Object(int event, KeyNumType key) { (void)event; (void)key; return false; }
};

class DisplayClass {
public:
	static GadgetClass TacButton;
	static bool IgnoreViewConstraints;
};

class SidebarClass {
public:
	void Activate(int active) { (void)active; }
};

class SidebarGlyphxClass {
public:
	struct BuildType {
		int BuildableID;
		int BuildableType;
		bool BuildableViaCapture;
		int Factory;
		BuildType() : BuildableID(0), BuildableType(0), BuildableViaCapture(false), Factory(0) {}
	};
	struct ColumnStruct {
		int BuildableCount;
		BuildType Buildables[75];
		ColumnStruct() : BuildableCount(0) {}
	};
	ColumnStruct Column[2];
	void Init_Clear(HouseClass *house) { (void)house; }
};

class SuperClass {
public:
	enum SuperEnum { ANIMATION_STAGES = 54 };
	int Anim_Stage() const { return 0; }
	bool Is_Ready() const { return false; }
	int Get_Recharge_Time() const { return 0; }
	void Forced_Charge(bool player = false) { (void)player; }
	bool IsExecuted;
	int Frame;
	SuperClass() : IsExecuted(false), Frame(0) {}
};

class ObjectTypeClass {
public:
	char IniName[32];
	char Name[64];
	int Level;
	bool IsNominal;
	bool IsSelectable;
	int MaxStrength;
	void const *ImageData;
	ObjectTypeClass() : Level(0), IsNominal(false), IsSelectable(false), MaxStrength(0), ImageData(0) { IniName[0] = 0; Name[0] = 0; }
	virtual ~ObjectTypeClass() {}
	char const *Full_Name() const { return Name; }
	char const *Graphic_Name() const { return Name; }
	void const *Get_Image_Data() const { return ImageData; }
	int Get_Ownable() const { return 0; }
	void Dimensions(int &x, int &y) const { x = 0; y = 0; }
};

class TechnoTypeClass : public ObjectTypeClass {
public:
	WeaponTypeClass *PrimaryWeapon;
	WeaponTypeClass *SecondaryWeapon;
	int MaxSpeed;
	MPHType Speed;
	int Cost;
	int Power;
	int Drain;
	bool IsFake;
	bool IsGapper;
	bool IsBase;
	bool IsInvisible;
	bool IsWall;
	int Adjacent;
	RTTIType ToBuild;
	TechnoTypeClass() : PrimaryWeapon(0), SecondaryWeapon(0), MaxSpeed(0), Speed(MPH_IMMOBILE), Cost(0), Power(0), Drain(0), IsFake(false), IsGapper(false), IsBase(false), IsInvisible(false), IsWall(false), Adjacent(0), ToBuild(RTTI_NONE) {}
	int Max_Pips() const { return 0; }
	short const *Occupy_List() const { return 0; }
	short const *Occupy_List(bool a) const { (void)a; return 0; }
	int Time_To_Build(HousesType house) const { (void)house; return 0; }
};

class FootTypeClass : public TechnoTypeClass {
};

class InfantryTypeClass : public FootTypeClass {
public:
	bool IsDog;
	bool IsBomber;
	InfantryTypeClass() : IsDog(false), IsBomber(false) {}
	static InfantryTypeClass &As_Reference(InfantryType type) { (void)type; static InfantryTypeClass instance; return instance; }
	static InfantryType From_Name(char const *name) { (void)name; return INFANTRY_NONE; }
	ObjectClass *Create_One_Of(HouseClass *house) const { (void)house; return 0; }
};

class UnitTypeClass : public FootTypeClass {
public:
	UnitType Type;
	UnitTypeClass() : Type(UNIT_NONE) {}
	static UnitTypeClass &As_Reference(UnitType type) { (void)type; static UnitTypeClass instance; return instance; }
	static UnitType From_Name(char const *name) { (void)name; return UNIT_NONE; }
	ObjectClass *Create_One_Of(HouseClass *house) const { (void)house; return 0; }
};

class BuildingTypeClass : public TechnoTypeClass {
public:
	StructType Type;
	BuildingTypeClass() : Type(STRUCT_NONE) {}
	bool Is_Factory() const { return false; }
	static BuildingTypeClass &As_Reference(StructType type) { (void)type; static BuildingTypeClass instance; return instance; }
	static StructType From_Name(char const *name) { (void)name; return STRUCT_NONE; }
	ObjectClass *Create_One_Of(HouseClass *house) const { (void)house; return 0; }
};

class AircraftTypeClass : public TechnoTypeClass {
public:
	bool IsFixedWing;
	AircraftTypeClass() : IsFixedWing(false) {}
	static AircraftTypeClass &As_Reference(AircraftType type) { (void)type; static AircraftTypeClass instance; return instance; }
	static AircraftType From_Name(char const *name) { (void)name; return AIRCRAFT_NONE; }
	ObjectClass *Create_One_Of(HouseClass *house) const { (void)house; return 0; }
};

class VesselTypeClass : public TechnoTypeClass {
public:
	static VesselTypeClass &As_Reference(VesselType type) { (void)type; static VesselTypeClass instance; return instance; }
	static VesselType From_Name(char const *name) { (void)name; return VESSEL_NONE; }
	ObjectClass *Create_One_Of(HouseClass *house) const { (void)house; return 0; }
};

class OverlayTypeClass : public ObjectTypeClass {
public:
	bool IsTheater;
	bool IsWall;
	bool IsTiberium;
	OverlayTypeClass() : IsTheater(false), IsWall(false), IsTiberium(false) {}
	static OverlayTypeClass &As_Reference(OverlayType type) { (void)type; static OverlayTypeClass instance; return instance; }
	static OverlayType From_Name(char const *name) { (void)name; return OVERLAY_NONE; }
};

class SmudgeTypeClass : public ObjectTypeClass {
public:
	bool IsBib;
	SmudgeTypeClass() : IsBib(false) {}
	static SmudgeTypeClass &As_Reference(SmudgeType type) { (void)type; static SmudgeTypeClass instance; return instance; }
	static SmudgeType From_Name(char const *name) { (void)name; return SMUDGE_NONE; }
};

class AnimTypeClass : public ObjectTypeClass {
public:
	char VirtualName[32];
	AnimTypeClass() { VirtualName[0] = 0; }
	static AnimTypeClass &As_Reference(AnimType type) { (void)type; static AnimTypeClass instance; return instance; }
	static AnimType From_Name(char const *name) { (void)name; return ANIM_NONE; }
};

class HouseTypeClass : public ObjectTypeClass {
public:
	HousesType House;
	HouseTypeClass() : House(HOUSE_NONE) {}
};

class BulletTypeClass : public ObjectTypeClass {
public:
	bool IsAntiGround;
	bool IsAntiAircraft;
	bool IsSubSurface;
	BulletTypeClass() : IsAntiGround(false), IsAntiAircraft(false), IsSubSurface(false) {}
};

class WeaponTypeClass : public ObjectTypeClass {
public:
	BulletTypeClass *Bullet;
	WeaponTypeClass() : Bullet(0) {}
};

template <typename T>
class CCPtr {
public:
	CCPtr() : ptr_(0) {}
	CCPtr(T *p) : ptr_(p) {}
	T *operator->() const { return ptr_; }
	T &operator*() const { return *ptr_; }
	operator T *() const { return ptr_; }
	bool Is_Valid() const { return ptr_ != 0; }
	CCPtr &operator=(T *p) { ptr_ = p; return *this; }
private:
	T *ptr_;
};

class ObjectClass {
public:
	CCPtr<HouseClass> House;
	bool IsInLimbo;
	bool IsDown;
	bool IsRecentlyCreated;
	bool IsTethered;
	unsigned int IsSelectedMask;
	ObjectClass *Next;
	int Strength;
	unsigned char Group;
	int XFormOffset;
	int YFormOffset;
	bool IsActive;
	int Height;
	ObjectClass() : IsInLimbo(false), IsDown(false), IsRecentlyCreated(false), IsTethered(false), IsSelectedMask(0), Next(0), Strength(0), Group(0), XFormOffset(0), YFormOffset(0), IsActive(false), Height(0) {}
	virtual ~ObjectClass() {}
	virtual ObjectTypeClass &Class_Of() const { static ObjectTypeClass instance; return instance; }
	HousesType Owner() const { return HOUSE_NONE; }
	RTTIType What_Am_I() const { return RTTI_NONE; }
	COORDINATE Center_Coord() const { return 0; }
	COORDINATE Render_Coord() const { return 0; }
	bool Is_Selected_By_Player(HouseClass *house = 0) const { (void)house; return false; }
	void Select() {}
	bool Mark(MarkType mark = MARK_CHANGE) { (void)mark; return false; }
	void Assign_Mission(MissionType mission) { (void)mission; }
	void Assign_Target(TARGET target) { (void)target; }
	void Assign_Destination(TARGET target) { (void)target; }
	void Commence() {}
	int Take_Damage(int damage, int distance, int warhead) { (void)damage; (void)distance; (void)warhead; return 0; }
	int Take_Damage(int damage, int distance, int warhead, int extra, bool flag) { (void)damage; (void)distance; (void)warhead; (void)extra; (void)flag; return 0; }
	unsigned int Apply_Temporary_Jamming_Shroud(HouseClass *house) { (void)house; return 0; }
	unsigned int Unapply_Temporary_Jamming_Shroud(HouseClass *house) { (void)house; return 0; }
	unsigned int Unapply_Temporary_Jamming_Shroud(HouseClass *house, unsigned int bits) { (void)house; (void)bits; return 0; }
	bool Is_Techno() const { return false; }
	bool Is_Foot() const { return false; }
	bool Is_Building() const { return false; }
	TARGET As_Target() const { return TARGET_NONE; }
	ActionType What_Action(CELL cell) const { (void)cell; return ACTION_NONE; }
	void Draw_It(int x, int y, int window) { (void)x; (void)y; (void)window; }
	int Sort_Y() const { return 0; }
	unsigned int Get_Visible_Flags() const { return 0; }
	virtual bool Can_Player_Move() const { return false; }
	virtual bool Can_Player_Fire() const { return false; }
	virtual bool Can_Demolish() const { return false; }
	virtual bool Can_Demolish_Unit() const { return false; }
	virtual bool Can_Repair() const { return false; }
};

class TechnoClass : public ObjectClass {
public:
	int IronCurtainCountDown;
	bool IsALoaner;
	bool IsDumping;
	unsigned char Cloak;
	TechnoClass() : IronCurtainCountDown(0), IsALoaner(false), IsDumping(false), Cloak(0) {}
	TechnoTypeClass &Class_Of() const { static TechnoTypeClass instance; return instance; }
	TechnoTypeClass *Techno_Type_Class() const { return 0; }
	bool Can_Player_Move() const { return false; }
	bool Can_Player_Fire() const { return false; }
	unsigned int Get_Flashing_Flags() const { return 0; }
	unsigned int Spied_By() const { return 0; }
	bool In_Radio_Contact() const { return false; }
	TechnoClass *Contact_With_Whom() const { return 0; }
	int Full_Name() const { return 0; }
	bool Unlimbo(CELL cell, bool placement) { (void)cell; (void)placement; return false; }
	bool Unlimbo(COORDINATE coord) { (void)coord; return false; }
	bool Unlimbo(COORDINATE coord, DirType dir) { (void)coord; (void)dir; return false; }
	bool Is_Door_Closed() const { return false; }
	bool Can_Demolish() const { return false; }
	bool Can_Repair() const { return false; }
	bool Can_Demolish_Unit() const { return false; }
	bool In_Range(TARGET target, int extra) const { (void)target; (void)extra; return false; }
	void Enter_Idle_Mode() {}
	BuildingClass *Who_Can_Build_Me(bool a, bool b) { (void)a; (void)b; return 0; }
};

class FootClass : public TechnoClass {
};

class InfantryClass : public FootClass {
public:
	InfantryTypeClass *Class;
	InfantryClass() : Class(0) {}
	InfantryClass(InfantryType type, HousesType house) : Class(0) { (void)type; (void)house; }
};

class UnitClass : public FootClass {
public:
	UnitTypeClass *Class;
	UnitClass() : Class(0) {}
	UnitClass(UnitType type, HousesType house) : Class(0) { (void)type; (void)house; }
};

class BuildingClass : public TechnoClass {
public:
	BuildingTypeClass *Class;
	FactoryClass *Factory;
	BStateType BState;
	bool IsRepairing;
	bool IsLeader;
	BuildingClass() : Class(0), Factory(0), BState(BSTATE_NONE), IsRepairing(false), IsLeader(false) {}
	BuildingClass(BuildingTypeClass const &type, HousesType house) : Class(0), Factory(0), BState(BSTATE_NONE), IsRepairing(false), IsLeader(false) { (void)type; (void)house; }
	BuildingClass(StructType type, HousesType house) : Class(0), Factory(0), BState(BSTATE_NONE), IsRepairing(false), IsLeader(false) { (void)type; (void)house; }
	bool operator==(StructType type) const { (void)type; return false; }
	void Repair(int amount) { (void)amount; }
	void Sell_Back(int amount) { (void)amount; }
};

class AircraftClass : public TechnoClass {
public:
	AircraftTypeClass *Class;
	AircraftClass() : Class(0) {}
	AircraftClass(AircraftType type, HousesType house) : Class(0) { (void)type; (void)house; }
};

class VesselClass : public TechnoClass {
public:
	VesselTypeClass *Class;
	VesselClass() : Class(0) {}
	VesselClass(VesselType type, HousesType house) : Class(0) { (void)type; (void)house; }
};

class AnimClass : public ObjectClass {
public:
	HousesType OwnerHouse;
	AnimClass() : OwnerHouse(HOUSE_NONE) {}
	bool operator==(AnimType type) const { (void)type; return false; }
};

class BulletClass : public ObjectClass {
};

class OverlayClass : public ObjectClass {
public:
	OverlayClass() {}
	OverlayClass(OverlayType type, CELL cell) { (void)type; (void)cell; }
};

class SmudgeClass : public ObjectClass {
};

class TerrainClass : public ObjectClass {
};

class FactoryClass {
public:
	enum StepEnum { STEP_COUNT = 54 };
	bool Has_Completed() const { return false; }
	bool Is_Building() const { return false; }
	int Completion() const { return 0; }
	TechnoClass *Get_Object() const { return 0; }
	int Get_Special_Item() const { return 0; }
	HouseClass *Get_House() { return 0; }
	void Force_Complete() {}
	bool IsActive;
	FactoryClass() : IsActive(false) {}
};

class DestroyedStatsClass {
public:
	int Get_Unit_Count() const { return 0; }
	int Get_Unit_Total(int index) const { (void)index; return 0; }
};

class HouseClass {
public:
	HouseTypeClass *Class;
	HousesType ActLike;
	bool IsHuman;
	bool WasHuman;
	bool IsDefeated;
	bool IsPlayerControl;
	bool IsBaseBuilding;
	bool IsStarted;
	bool IsActive;
	int IQ;
	DiffType Difficulty;
	char IniName[HOUSE_NAME_MAX];
	char InitialName[HOUSE_NAME_MAX];
	int StartLocationOverride;
	cnc_long Credits;
	cnc_long HarvestedCredits;
	cnc_long StolenBuildingsCredits;
	struct VisibleCreditsStruct { int Current; cnc_long Credits; VisibleCreditsStruct() : Current(0), Credits(0) {} };
	VisibleCreditsStruct VisibleCredits;
	int Tiberium;
	int Capacity;
	int Power;
	int Drain;
	bool Radar;
	int BScan;
	float CostBias;
	struct ControlStruct { int TechLevel; cnc_long InitialCredits; ControlStruct() : TechLevel(0), InitialCredits(0) {} };
	ControlStruct Control;
	int ScreenShakeTime;
	bool IsQueuedMovementToggle;
	bool DebugUnlockBuildables;
	unsigned int UnitsKilled[HOUSE_COUNT];
	unsigned int BuildingsKilled[HOUSE_COUNT];
	unsigned int UnitsLost;
	unsigned int BuildingsLost;
	unsigned int CurUnits;
	unsigned int CurBuildings;
	unsigned int CurInfantry;
	unsigned int CurVessels;
	unsigned int CurAircraft;
	int PointTotal;
	PlayerColorType RemapColor;
	bool IsRecalcNeeded;
	DestroyedStatsClass *DestroyedBuildings;
	DestroyedStatsClass *DestroyedInfantry;
	DestroyedStatsClass *DestroyedUnits;
	DestroyedStatsClass *DestroyedAircraft;
	int InfantryFactory;
	int UnitFactory;
	int AircraftFactory;
	int BuildingFactory;
	int VesselFactory;
	SuperClass SuperWeapon[SPC_COUNT];
	HouseClass() : Class(0), ActLike(HOUSE_NONE), IsHuman(false), WasHuman(false), IsDefeated(false), IsPlayerControl(false), IsBaseBuilding(false), IsStarted(false), IsActive(false), IQ(0), Difficulty(DIFF_NORMAL), StartLocationOverride(0), Credits(0), HarvestedCredits(0), StolenBuildingsCredits(0), Tiberium(0), Capacity(0), Power(0), Drain(0), Radar(false), BScan(0), CostBias(0), ScreenShakeTime(0), DebugUnlockBuildables(false), IsQueuedMovementToggle(false), UnitsLost(0), BuildingsLost(0), CurUnits(0), CurBuildings(0), CurInfantry(0), CurVessels(0), CurAircraft(0), PointTotal(0), RemapColor(PCOLOR_NONE), IsRecalcNeeded(false), DestroyedBuildings(0), DestroyedInfantry(0), DestroyedUnits(0), DestroyedAircraft(0), InfantryFactory(-1), UnitFactory(-1), AircraftFactory(-1), BuildingFactory(-1), VesselFactory(-1) { IniName[0] = 0; InitialName[0] = 0; }
	static HouseClass *As_Pointer(HousesType house) { (void)house; return 0; }
	cnc_long Available_Money() const { return Credits; }
	bool Is_Ally(HouseClass const *house) const { (void)house; return false; }
	bool Is_Ally(HousesType house) const { (void)house; return false; }
	void Make_Ally(HouseClass *house) { (void)house; }
	void Make_Ally(HousesType house) { (void)house; }
	bool Is_Valid() const { return true; }
	unsigned int Get_Allies() const { return 0; }
	unsigned int Get_Ally_Flags() const { return 0; }
	FactoryClass *Fetch_Factory(RTTIType type) const { (void)type; return 0; }
	bool Place_Object(RTTIType type, CELL cell) { (void)type; (void)cell; return false; }
	bool Manual_Place(BuildingClass *builder, BuildingClass *object) { (void)builder; (void)object; return false; }
	void Flag_To_Die() {}
	void Init_Data(PlayerColorType color, HousesType house, cnc_long credits) { (void)color; (void)house; (void)credits; }
	void Assign_Handicap(DiffType difficulty) { (void)difficulty; }
	void Sell_Wall(CELL cell) { (void)cell; }
};

class TemplateTypeClass : public ObjectTypeClass {
public:
	int Land_Type() const { return 0; }
};

class CellClass {
public:
	TemplateType TType;
	OverlayType Overlay;
	SmudgeType Smudge;
	unsigned char OverlayData;
	unsigned char SmudgeData;
	HousesType Owner;
	bool IsMapped;
	bool IsFlagged;
	bool IsVisibleFlag;
	CellClass() : TType(TEMPLATE_NONE), Overlay(OVERLAY_NONE), Smudge(SMUDGE_NONE), OverlayData(0), SmudgeData(0), Owner(HOUSE_NONE), IsMapped(false), IsFlagged(false), IsVisibleFlag(false) {}
	ObjectClass *Cell_Occupier() const { return 0; }
	ObjectClass *Cell_Object() const { return 0; }
	ObjectClass *Cell_Find_Object(RTTIType type) const { (void)type; return 0; }
	TemplateTypeClass *Get_Template_Info() const { static TemplateTypeClass instance; return &instance; }
	bool Get_Template_Info(char *name, int &icon, void *&image) const { (void)name; icon = 0; image = 0; return false; }
	bool Is_Clear_To_Build(MPHType speed) const { (void)speed; return false; }
	bool Is_Visible(HouseClass *house) const { (void)house; return false; }
	bool Is_Mapped(HouseClass *house) const { (void)house; return IsMapped; }
	bool Is_Jamming(HouseClass *house) const { (void)house; return false; }
	void Reduce_Tiberium(int amount) { (void)amount; }
	void Reduce_Wall(int amount) { (void)amount; }
	CellClass *Adjacent_Cell(FacingType direction) const { (void)direction; return 0; }
	CELL Cell_Number() const { return 0; }
	void Recalc_Attributes() {}
	void Redraw_Objects() {}
	bool Can_Tiberium_Germinate() const { return false; }
	void Draw_It(int x, int y, int window) { (void)x; (void)y; (void)window; }
	LandType Land_Type() const { return LAND_TIBERIUM; }
};

class EventClass {
public:
	enum EventEnum {
		ABANDON,
		PRODUCE,
		SUSPEND,
		SPECIAL_PLACE,
		SCATTER,
		IDLE
	};
	EventClass() : IsExecuted(false), Frame(0) {}
	EventClass(int type, RTTIType rtti, int id) { (void)type; (void)rtti; (void)id; IsExecuted = false; Frame = 0; }
	EventClass(int type, int id, int cell) { (void)type; (void)id; (void)cell; IsExecuted = false; Frame = 0; }
	EventClass(TargetClass target, MissionType mission) { (void)target; (void)mission; IsExecuted = false; Frame = 0; }
	EventClass(int type, TargetClass target) { (void)type; (void)target; IsExecuted = false; Frame = 0; }
	EventClass(int anim, HousesType house, COORDINATE coord, unsigned int allies) { (void)anim; (void)house; (void)coord; (void)allies; IsExecuted = false; Frame = 0; }
	void Execute() {}
	bool IsExecuted;
	unsigned int Frame;
};

class CarryoverClass {
public:
	RTTIType RTTI;
	union TypeUnion {
		StructType Building;
		UnitType Unit;
		InfantryType Infantry;
		VesselType Vessel;
		AircraftType Aircraft;
	} Type;
	CELL Cell;
	HousesType House;
	int Strength;
	CarryoverClass *Next;
	CarryoverClass() : RTTI(RTTI_NONE), Cell(0), House(HOUSE_NONE), Strength(0), Next(0) {}
	CarryoverClass(BuildingClass *building) : RTTI(RTTI_NONE), Cell(0), House(HOUSE_NONE), Strength(0), Next(0) { (void)building; }
	CarryoverClass(UnitClass *unit) : RTTI(RTTI_NONE), Cell(0), House(HOUSE_NONE), Strength(0), Next(0) { (void)unit; }
	CarryoverClass(InfantryClass *infantry) : RTTI(RTTI_NONE), Cell(0), House(HOUSE_NONE), Strength(0), Next(0) { (void)infantry; }
	CarryoverClass(VesselClass *vessel) : RTTI(RTTI_NONE), Cell(0), House(HOUSE_NONE), Strength(0), Next(0) { (void)vessel; }
	CarryoverClass *Get_Next() { return Next; }
	void Add_Tail(CarryoverClass &object) { (void)object; }
};

class ChronalVortexClass {
public:
	COORDINATE Get_Position() const { return 0; }
	bool Is_Active() const { return false; }
};

class KeyboardClass {
public:
	int MouseQX;
	int MouseQY;
	KeyboardClass() : MouseQX(0), MouseQY(0) {}
};

class ThemeClass {
};

class GameOptionsClass {
public:
	int Bases;
	int Credits;
	int Tiberium;
	int Goodies;
	int Ghosts;
	int UnitCount;
	int ScenarioIndex;
	GameOptionsClass() : Bases(0), Credits(0), Tiberium(0), Goodies(0), Ghosts(0), UnitCount(0), ScenarioIndex(0) {}
};

class PlayerClass {
public:
	char Name[MPLAYER_NAME_MAX];
	struct PlayerStruct {
		HousesType ID;
		PlayerColorType Color;
		HousesType House;
	} Player;
	PlayerClass() { Name[0] = 0; Player.ID = HOUSE_NONE; Player.Color = PCOLOR_NONE; Player.House = HOUSE_NONE; }
};

class MultiMission {
public:
	MultiMission(char const *fullname, char *name, char *digest, bool official, bool extra) { (void)fullname; (void)name; (void)digest; (void)official; (void)extra; }
};

class SessionMessagesClass {
public:
	bool Manage() { return false; }
};

class SessionClass {
public:
	GameType Type;
	DynamicVectorClass<NodeNameType *> Players;
	DynamicVectorClass<MultiMission *> Scenarios;
	SessionMessagesClass Messages;
	GameOptionsClass Options;
	int NumPlayers;
	bool Record;
	SessionClass() : Type(GAME_NORMAL), NumPlayers(0), Record(false) {}
};

class ScenarioClass {
public:
	int Waypoint[100];
	DiffType Difficulty;
	int Scenario;
	char ScenarioName[_MAX_FNAME + _MAX_EXT];
	int RandomNumber;
	TimerClassStub MissionTimer;
	TimerClassStub CarryOverTimer;
	bool IsSkipScore;
	cnc_long CarryOverMoney;
	VQType WinMovie;
	VQType LoseMovie;
	VQType WinMovie2;
	VQType WinMovie3;
	VQType WinMovie4;
	bool IsEndOfGame;
	CnCTheaterType Theater;
	bool IsToCarryOver;
	CELL Views[MAP_CELL_TOTAL];
	ScenarioClass() : Difficulty(DIFF_NORMAL), Scenario(0), RandomNumber(0), IsSkipScore(false), CarryOverMoney(0), WinMovie(VQ_NONE), LoseMovie(VQ_NONE), WinMovie2(VQ_NONE), WinMovie3(VQ_NONE), WinMovie4(VQ_NONE), IsEndOfGame(false), Theater(CNC_THEATER_NONE), IsToCarryOver(false) { ScenarioName[0] = 0; }
	void Set_Scenario_Name(int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType variation) { (void)scenario; (void)player; (void)dir; (void)variation; }
	void Set_Global_To(int name, bool value) { (void)name; (void)value; }
};

class RulesClass {
public:
	enum eHealthBarDisplayMode { HB_HIDDEN, HB_SHOW };
	enum eResourceBarDisplayMode { RB_HIDDEN, RB_SHOW };
	struct DiffStruct {
		float FirepowerBias;
		float GroundspeedBias;
		float AirspeedBias;
		float ArmorBias;
		float ROFBias;
		float CostBias;
		float BuildSpeedBias;
		float RepairDelay;
		float BuildDelay;
		bool IsBuildSlowdown;
		bool IsWallDestroyer;
		bool IsContentScan;
	};
	DiffStruct Diff[3];
	int MaxIQ;
	int MaxPlayers;
	int GPSTechLevel;
	int ParaInfantryTechLevel;
	int SpyPlaneTechLevel;
	int ParaBombTechLevel;
	int ChronoTechLevel;
	bool IsSmartDefense;
	eHealthBarDisplayMode HealthBarDisplayMode;
	eResourceBarDisplayMode ResourceBarDisplayMode;
	RulesClass() : MaxIQ(0), MaxPlayers(0), GPSTechLevel(0), ParaInfantryTechLevel(0), SpyPlaneTechLevel(0), ParaBombTechLevel(0), ChronoTechLevel(0), IsSmartDefense(false), HealthBarDisplayMode(HB_HIDDEN), ResourceBarDisplayMode(RB_HIDDEN) {}
};

class SpecialClass {
public:
	bool IsJuvenile;
	bool IsShadowGrow;
	bool IsCaptureTheFlag;
	bool IsTGrowth;
	bool IsTSpread;
	bool IsMCVDeploy;
	bool UseMCVDeploy;
	bool IsEarlyWin;
	bool ModernBalance;
	SpecialClass() : IsJuvenile(false), IsShadowGrow(false), IsCaptureTheFlag(false), IsTGrowth(false), IsTSpread(false), IsMCVDeploy(false), UseMCVDeploy(false), IsEarlyWin(false), ModernBalance(false) {}
};

class LogicClass {
public:
	int Count() const { return 0; }
	ObjectClass *operator[](int index) { (void)index; return 0; }
	void Clear_Recently_Created_Bits() {}
	void AI() {}
};

class MouseClass : public SidebarClass, public SidebarGlyphxClass {
public:
	int MapCellX;
	int MapCellY;
	int MapCellWidth;
	int MapCellHeight;
	COORDINATE TacticalCoord;
	void const *ShadowShapes;
	unsigned char ShadowTrans[256];
	HousesType PendingHouse;
	ObjectClass *PendingObject;
	TechnoTypeClass *PendingObjectPtr;
	int ZoneOffset;
	int ZoneCell;
	bool IsTargettingMode;
	MouseClass() : MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TacticalCoord(0), ShadowShapes(0), PendingHouse(HOUSE_NONE), PendingObject(0), PendingObjectPtr(0), ZoneOffset(0), ZoneCell(0), IsTargettingMode(false) { ShadowTrans[0] = 0; }
	COORDINATE Pixel_To_Coord(int x, int y) const { (void)x; (void)y; return 0; }
	COORDINATE Coord_To_Pixel(COORDINATE coord) const { (void)coord; return 0; }
	bool Coord_To_Pixel(COORDINATE coord, int &x, int &y) const { (void)coord; x = 0; y = 0; return false; }
	void Set_Tactical_Position(COORDINATE coord) { (void)coord; }
	void Flag_To_Redraw(bool redraw) { (void)redraw; }
	void Render() {}
	void Input(KeyNumType input, int x, int y) { (void)input; (void)x; (void)y; }
	void Set_Cursor_Pos(CELL cell) { (void)cell; }
	void Set_Cursor_Pos(int x, int y) { (void)x; (void)y; }
	void Set_Cursor_Shape(int shape) { (void)shape; }
	void Select_These(COORDINATE coord) { (void)coord; }
	void Select_These(COORDINATE a, COORDINATE b, bool additive) { (void)a; (void)b; (void)additive; }
	bool In_Radar(CELL cell) const { (void)cell; return false; }
	bool In_Radar(int x, int y) const { (void)x; (void)y; return false; }
	COORDINATE Center_Map() { return 0; }
	void Center_Map(COORDINATE coord) { (void)coord; }
	unsigned char Cell_Shadow(CELL cell) const { (void)cell; return 0; }
	unsigned char Cell_Shadow(CELL cell, HouseClass *house) const { (void)cell; (void)house; return 0; }
	bool Get_Jammed() const { return false; }
	bool Get_Jammed(HouseClass *house) const { (void)house; return false; }
	void Compute_Start_Pos() {}
	void Compute_Start_Pos(cnc_long &x, cnc_long &y) { x = 0; y = 0; }
	// The pristine TU declares `long x, y` locals (32-bit on Win32,
	// where they bind to the cnc_long overload above; 64-bit on
	// Linux). This forwarding overload keeps the TU compiling
	// under the shipped defines on this host. Internal recorder
	// only -- not a wire field.
	void Compute_Start_Pos(long &x, long &y) { cnc_long cx = 0, cy = 0; Compute_Start_Pos(cx, cy); x = cx; y = cy; }
	ObjectClass *Next_Object(ObjectClass *object) { (void)object; return 0; }
	ObjectClass *Prev_Object(ObjectClass *object) { (void)object; return 0; }
	void Destroy_Bridge_At(CELL cell) { (void)cell; }
	void Help_Text(int text) { (void)text; }
	void Redraw_Tab() {}
	struct LayerStruct {
		int Count() const { return 0; }
		ObjectClass *operator[](int index) { (void)index; return 0; }
		void Sort() {}
	};
	LayerStruct Layer[LAYER_COUNT];
	CellClass &operator[](CELL cell) { (void)cell; static CellClass instance; return instance; }
	CellClass const &operator[](CELL cell) const { (void)cell; static CellClass instance; return instance; }
};

typedef MouseClass MapClass;

// Globals (definitions in dllinterfacestub.cpp)
extern HouseClass *PlayerPtr;
extern MouseClass Map;
extern SessionClass Session;
extern ScenarioClass Scen;
extern RulesClass Rule;
extern KeyboardClass *Keyboard;
extern SpecialClass Special;
extern LogicClass Logic;
extern ThemeClass Theme;
extern GameOptionsClass Options;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<FactoryClass> Factories;
extern TFixedIHeapClass<HouseClass> Houses;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<OverlayClass> Overlays;
extern TFixedIHeapClass<SmudgeClass> Smudges;
extern TFixedIHeapClass<TerrainClass> Terrains;
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<VesselClass> Vessels;
extern QueueClass<EventClass, MAX_EVENTS> OutList;
extern QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;
typedef DynamicVectorArrayClass<ObjectClass *, HOUSE_COUNT, HOUSE_FIRST> SelectedObjectsType;
extern SelectedObjectsType CurrentObject;
extern CarryoverClass *Carryover;
extern ChronalVortexClass ChronalVortex;
extern PaletteClass GamePalette;
extern PaletteClass CurrentPaletteStub;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass *SeenBuff;
extern bool IsTheaterShape;
extern bool PlayerWins;
extern bool PlayerLoses;
extern bool PlayerRestarts;
extern bool AllowVoice;
extern bool OverrideNewUnitsEnabled;
extern bool NewUnitsEnabled;
extern bool TimeQuake;
extern bool IsTanyaDead;
extern bool SaveTanya;
extern bool bAftermathMultiplayer;
extern bool GameActive;
extern bool Debug_Map;
extern bool Debug_Unshroud;
extern cnc_long Frame;
extern int Seed;
extern HousesType Whom;
extern int BuildLevel;
extern int ScenarioInit;
extern void *_ShapeBuffer;
extern int _ShapeBufferSize;
extern int WindowList[WINDOW_VIRTUAL + 1][8];
extern char const *const VQName[VQ_COUNT];
extern TeamFormDataStruct TeamFormData[HOUSE_COUNT];
extern unsigned char *CurrentPalette;

// Free functions (definitions in dllinterfacestub.cpp)
COORDINATE Coord_Add(COORDINATE a, COORDINATE b);
COORDINATE XY_Coord(int x, int y);
CELL XY_Cell(int x, int y);
CELL Coord_Cell(COORDINATE coord);
int Cell_X(CELL cell);
int Cell_Y(CELL cell);
int Coord_X(COORDINATE coord);
int Coord_Y(COORDINATE coord);
COORDINATE XYP_Coord(int x, int y, int z);
COORDINATE XYP_Coord(int x, int y);
COORDINATE Cell_Coord(CELL cell);
int Pixel_To_Lepton(int pixel);
int stricmp(char const *a, char const *b);
int IRandom(int min_value, int max_value);
cnc_long fixed(unsigned int numerator, unsigned int denominator);
char const *Text_String(int id);
bool Start_Scenario(char const *name);
void Unselect_All();
void Handle_Team(int group, int mode);
bool Save_Game(char const *name, char const *type);
bool Load_Game(char const *name);
void Set_Scenario_Difficulty(int difficulty);
bool Is_Aftermath_Installed();
extern bool Debug_Force_Crash;
TARGET As_Target(CELL cell);
int Get_Build_Frame_Width(void const *shape);
int Get_Build_Frame_Height(void const *shape);
int Get_Last_Frame_Length();
void *Build_Frame(void const *shape, int frame, void *buffer);
void Buffer_Frame_To_Page(int x, int y, int width, int height, void *shape, GraphicViewPortClass &viewport, int flags, void const *ghost = 0);
void Set_Logic_Page(GraphicViewPortClass *page);
void Force_CD_Available(int value);
char *itoa(int value, char *buffer, int radix);
char *_makepath(char *path, char const *drive, char const *dir, char const *name, char const *ext);
cnc_ulong timeGetTime();
TechnoTypeClass const *Fetch_Techno_Type(RTTIType type, int id);
TechnoTypeClass const *Fetch_Techno_Type(int type, int id);
int Lepton_To_Pixel(int lepton);
void Set_Palette(unsigned char *palette);
void Queue_AI();
void Sound_Effect(int sound);
bool Target_Legal(TARGET target);
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> &selected, ObjectClass const *object);
TARGET Build_Target(RTTIType type, int id);
BuildingClass *As_Building(TARGET target);
OverlayType Random_Pick(OverlayType first, OverlayType last);
CELL Adjacent_Cell(CELL cell, FacingType direction);
void Sidebar_Glyphx_AI(HouseClass *house, KeyNumType input);
void Sidebar_Glyphx_Recalc(HouseClass *house);
bool Sidebar_Glyphx_Save(Pipe &pipe, SidebarGlyphxClass *sidebar);
bool Sidebar_Glyphx_Load(Straw &file, SidebarGlyphxClass *sidebar);
void Sidebar_Glyphx_Code_Pointers(SidebarGlyphxClass *sidebar);
void Sidebar_Glyphx_Decode_Pointers(SidebarGlyphxClass *sidebar);
template <typename T, cnc_ulong N> cnc_ulong ARRAY_SIZE(T (&array)[N]) { (void)array; return N; }


#endif
