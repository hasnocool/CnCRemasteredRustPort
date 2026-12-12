#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#ifndef TECHNODERIVED_H
#define TECHNODERIVED_H

/* `FOOT.H:51`, de-virtualised. */
class FootClass : public TechnoClass {
	public:
		FootClass(void) : TechnoClass(RTTI_NONE, 0, HOUSE_NONE), Speed(0), NavCom(0), SuspendedNavCom(0), Team(0), Group(0), Member(0), TryTryAgain(0), HeadToCoord(0) {};
		void Scatter(COORDINATE where, bool force, bool follow);
		int Rescue_Mission(TARGET target);
		unsigned IsInitiated:1;
		unsigned IsNewNavCom:1;
		unsigned IsPlanningToLook:1;
		unsigned IsDeploying:1;
		unsigned IsFiring:1;
		unsigned IsRotating:1;
		unsigned IsDriving:1;
		unsigned IsUnloading:1;
		unsigned char Speed;
		TARGET NavCom;
		TARGET SuspendedNavCom;
		CCPtr<TeamClass> Team;
		unsigned char Group;
		FootClass * Member;
		FacingType Path[CONQUER_PATH_MAX];
		TCountDownTimerClass PathDelay;
		int TryTryAgain;
		TCountDownTimerClass BaseAttackTimer;
		COORDINATE HeadToCoord;
		int XFormOffset;
		unsigned char SaveLoadPadding[16];
};

/* `TURRET.H:40` / `DRIVE.H`'s `DriveClass`, narrowed. */
class DriveClass : public FootClass {
	public:
		DriveClass(void) : Class(0), SimLeptonX(0), SimLeptonY(0), Tiberium(0), SpeedAccum(0), TrackNumber(0), TrackIndex(0) {};
		UnitTypeClass const * Class;
		short SimLeptonX;
		short SimLeptonY;
		unsigned char Tiberium;
		unsigned IsHarvesting:1;
		unsigned IsReturning:1;
		unsigned IsTurretLockedDown:1;
		unsigned IsOnShortTrack:1;
		unsigned char SpeedAccum;
		char TrackNumber;
		char TrackIndex;
};

class TurretClass : public DriveClass {
	public:
		TCountDownTimerClass Reload;
		FacingClass SecondaryFacing;
};

/* `TARCOM.H`'s `TarComClass : TurretClass`, narrowed to no added fields. */
class TarComClass : public TurretClass {
};

/* `UNIT.H:50`, de-virtualised. */
class UnitClass : public TarComClass {
	public:
		UnitClass(void) : Class(0), Flagged(HOUSE_NONE), TiberiumUnloadRefinery(0), Gems(0), Gold(0) { RTTI = RTTI_UNIT; };
		UnitClass(UnitType type, HousesType house);
		bool Enter_Idle_Mode(void);
		bool Exit_Object(void);
		bool operator==(UnitType type) const;
		operator UnitType(void) const { return(Class ? Class->Type : UNIT_NONE); };
		bool Mark(MarkType mark);
		bool Flag_Attach(HousesType house);
		bool Flag_Remove(void);
		UnitTypeClass const * Class;
		HousesType Flagged;
		TCountDownTimerClass HarvestTimer;
		BuildingClass* TiberiumUnloadRefinery;
		int Gems;
		int Gold;
		unsigned char SaveLoadPadding[28];
};

/* `INFANTRY.H:49`, de-virtualised. */
class InfantryClass : public FootClass {
	public:
		InfantryClass(void) : Class(0), Doing((DoType)0), StopDriverFrame(0), Fear(0) { RTTI = RTTI_INFANTRY; };
		bool operator==(InfantryType type) const;
		operator InfantryType(void) const { return(Class ? Class->Type : INFANTRY_NONE); };
		InfantryTypeClass const * Class;
		DoType Doing;
		TCountDownTimerClass Comment;
		unsigned IsTechnician:1;
		unsigned IsStoked:1;
		unsigned IsProne:1;
		unsigned IsBoxing:1;
		cnc_long StopDriverFrame;
		unsigned char Fear;
		unsigned char SaveLoadPadding[32];
};

/* `AIRCRAFT.H:43`, de-virtualised over Foot plus the reached Fly fields. */
class AircraftClass : public FootClass {
	public:
		AircraftClass(void) : Class(0), Jitter(0), Altitude(0), AttacksRemaining(0), ReinforcementStart(0), SpeedAccum(0), SpeedAdd((MPHType)0) { RTTI = RTTI_AIRCRAFT; };
		bool operator==(AircraftType type) const;
		operator AircraftType(void) const { return(Class ? Class->Type : AIRCRAFT_NONE); };
		AircraftTypeClass const * Class;
		FacingClass SecondaryFacing;
		unsigned IsLanding:1;
		unsigned IsTakingOff:1;
		unsigned IsHoming:1;
		unsigned IsHovering:1;
		unsigned char Jitter;
		int Altitude;
		TCountDownTimerClass SightTimer;
		char AttacksRemaining;
		cnc_long ReinforcementStart;
		unsigned SpeedAccum;
		MPHType SpeedAdd;
		unsigned char SaveLoadPadding[28];
};

/* `VESSEL.H`, de-virtualised (RA). */
class VesselClass : public FootClass {
	public:
		VesselClass(void) : Class(0) { RTTI = RTTI_VESSEL; };
		bool operator==(VesselType type) const;
		operator VesselType(void) const { return(Class ? Class->Type : VESSEL_NONE); };
		VesselTypeClass const * Class;
		unsigned char SaveLoadPadding[16];
};

/* `BUILDING.H:55`, de-virtualised. */
class BuildingClass : public TechnoClass {
	public:
		BuildingClass(void) : TechnoClass(RTTI_BUILDING, 0, HOUSE_NONE), Class(0), Factory(0), ActLike(HOUSE_NONE), BState((BStateType)0), QueueBState((BStateType)0), WhoLastHurtMe(HOUSE_NONE), WhomToRepay(0), LastStrength(0) { RTTI = RTTI_BUILDING; };
		bool Sell_Back(int flag);
		bool operator==(StructType type) const;
		int Anti_Air(void) const;
		int Anti_Armor(void) const;
		int Anti_Infantry(void) const;
		bool Mark(MarkType mark);
		int Value(void) const;
		bool Commence(void);
		int Health_Ratio(void) const;
		bool Passes_Proximity_Check(CELL cell);
		void Update_Specials(void);
		void Update_Buildables(void);
		void Wall_Update(void);
		bool Repair(bool forced);
		bool Is_Building(void) const { return(true); };
		operator StructType(void) const { return(Class ? Class->Type : STRUCT_NONE); };
		BuildingTypeClass const * Class;
		FactoryClass * Factory;
		HousesType ActLike;
		unsigned IsReadyToCommence:1;
		unsigned IsRepairing:1;
		unsigned IsWrenchVisible:1;
		unsigned IsGoingToBlow:1;
		unsigned IsSurvivorless:1;
		unsigned IsCharging:1;
		unsigned IsCharged:1;
		unsigned IsCaptured:1;
		TCountDownTimerClass CountDown;
		BStateType BState;
		BStateType QueueBState;
		HousesType WhoLastHurtMe;
		TARGET WhomToRepay;
		int LastStrength;
		TCountDownTimerClass PlacementDelay;
		unsigned char SaveLoadPadding[32];
};


inline bool BuildingClass::operator==(StructType type) const { return(Class && Class->Type == type); }
inline bool UnitClass::operator==(UnitType type) const { return(Class && Class->Type == type); }
inline bool InfantryClass::operator==(InfantryType type) const { return(Class && Class->Type == type); }
inline bool AircraftClass::operator==(AircraftType type) const { return(Class && Class->Type == type); }
inline bool VesselClass::operator==(VesselType type) const { return(Class && Class->Type == type); }

#endif
