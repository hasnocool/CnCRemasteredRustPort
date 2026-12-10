#ifndef OBJECTDERIVED_H
#define OBJECTDERIVED_H

/* Foreign derived recorders (Techno chain + Anim), narrowed to the surface
** `OBJECT.CPP` reaches. The shipped chain is
** Abstract->Object->Stage->Mission->Cargo->Flasher->Door->Radio->Techno->
** Foot->{Infantry,Aircraft}, Techno->Building (see `TECHNO.H`/`RADIO.H`).
** Only the reached fields/methods are carried; bodies that are shipped
** elsewhere (TechnoClass::Risk/Owner, AnimClass ctor/Attach_To) are
** recorder definitions in `objectstub.cpp`, mirrored in `lib.rs`. */
class StageClass : public ObjectClass {
	public:
		StageClass(void) : ObjectClass(RTTI_NONE, 0) {};
		StageClass(NoInitClass const & x) : ObjectClass(x) {};
};

class MissionClass : public StageClass {
	public:
		MissionClass(void) : Mission(MISSION_NONE), MissionQueue(MISSION_NONE) {};
		MissionClass(NoInitClass const &) {};
		MissionType Mission;
		MissionType MissionQueue;
};

class CargoClass : public MissionClass {
	public:
		CargoClass(void) {};
};

class FlasherClass : public CargoClass {
	public:
		FlasherClass(void) {};
};

class DoorClass : public FlasherClass {
	public:
		DoorClass(void) {};
};

class RadioClass : public DoorClass {
	public:
		RadioClass(void) : Radio(0) {};
		RadioClass(NoInitClass const &) {};
		bool In_Radio_Contact(void) const {return(Radio != 0);};
		RadioClass * Radio;
};

class TechnoClass : public RadioClass {
	public:
		TechnoClass(void) : House(0), TarCom(0), IsALoaner(0) {};
		HousesType Owner(void) const;
		int Risk(void) const;
		CCPtr<HouseClass> House;
		TARGET TarCom;
		unsigned IsALoaner:1;
};

class FootClass : public TechnoClass {
	public:
		FootClass(void) {};
};

class InfantryClass : public FootClass {
	public:
		InfantryClass(void) : Class(0) {};
		InfantryTypeClass const * Class;
};

class AircraftClass : public FootClass {
	public:
		AircraftClass(void) : Class(0) {};
		AircraftTypeClass const * Class;
};

class BuildingClass : public TechnoClass {
	public:
		BuildingClass(void) : Class(0), ActLike(HOUSE_NONE), IsLeader(0) {};
		bool operator==(StructType type) const {return(Class && Class->Type == type);};
		bool operator!=(StructType type) const {return(!(*this == type));};
		BuildingTypeClass const * Class;
		HousesType ActLike;
		unsigned IsLeader:1;
};

class AnimClass : public ObjectClass {
	public:
		AnimClass(void) : ObjectClass(RTTI_NONE, 0), Object(0) {};
		AnimClass(AnimType type, COORDINATE coord);
		void Attach_To(ObjectClass * object);
		ObjectClass * Object;
};

#endif
