#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// REDALERT/TEAMTYPE.H verbatim apart from de-virtualisation.
#ifndef TEAMTYPE_H
#define TEAMTYPE_H
#include "teamtypestub.h"
typedef enum TeamMissionType : char {
	TMISSION_NONE=-1, TMISSION_ATTACK, TMISSION_ATT_WAYPT, TMISSION_FORMATION,
	TMISSION_MOVE, TMISSION_MOVECELL, TMISSION_GUARD, TMISSION_LOOP,
	TMISSION_ATTACKTARCOM, TMISSION_UNLOAD, TMISSION_DEPLOY, TMISSION_HOUND_DOG,
	TMISSION_DO, TMISSION_SET_GLOBAL, TMISSION_INVULNERABLE, TMISSION_LOAD,
	TMISSION_SPY, TMISSION_PATROL, TMISSION_COUNT, TMISSION_FIRST=0
} TeamMissionType;
inline TeamMissionType operator++(TeamMissionType &e, int) { return e = (TeamMissionType)((int)e + 1); }
class TeamMissionClass {
	public:
		TeamMissionType Mission;
		union {
			FormationType Formation;
			QuarryType Quarry;
			MissionType Mission;
			int Value;
		} Data;
};
class TeamMemberClass {
	public:
		int Quantity;
		TechnoTypeClass const * Class;
};
class AbstractTypeClass {
	public:
		char IniName[9];
		int Name;
		int ID;
		RTTIType IRTTI;
		AbstractTypeClass(void) : Name(0), ID(-1), IRTTI(RTTI_NONE) { IniName[0] = '\0'; }
		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini) : Name(name), ID(id), IRTTI(rtti) {
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		}
		void Set_Name(char const *buf) const {
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		}
		RTTIType What_Am_I(void) const { return IRTTI; }
		int Full_Name(void) const { return Name; }
};
class TeamTypeClass : public AbstractTypeClass {
	public:
		enum TeamTypeClassEnums { MAX_TEAM_CLASSCOUNT=5, MAX_TEAM_MISSIONS=20 };
		TeamTypeClass(void);
		~TeamTypeClass(void) {}
		static void *operator new(size_t);
		static void operator delete(void *ptr);
		static void Init(void);
		void Build_INI_Entry(char * buffer);
		static void Read_INI(CCINIClass & ini);
		void Fill_In(char *name, char *entry);
		static void Write_INI(CCINIClass & ini);
		static char * INI_Name(void) {return "TeamTypes";}
		static TeamTypeClass *As_Pointer(char const * name);
		TeamClass *Create_One_Of(void) const;
		void Destroy_All_Of(void) const;
		void Detach(TARGET target, bool all=true);
		static char const *Name_From_Mission(TeamMissionType order);
		static TeamMissionType Mission_From_Name(char const *name);
		static TeamTypeClass const *Suggested_New_Team(HouseClass * house, cnc_long atypes, cnc_long utypes, cnc_long itypes, cnc_long vtypes, bool alerted);
		static TeamTypeClass *From_Name(char const * name);
		unsigned IsActive:1;
		unsigned IsRoundAbout:1;
		unsigned IsSuicide:1;
		unsigned IsAutocreate:1;
		unsigned IsPrebuilt:1;
		unsigned IsReinforcable:1;
		unsigned IsTransient:1;
		int RecruitPriority;
		unsigned char InitNum;
		unsigned char MaxAllowed;
		unsigned char Fear;
		HousesType House;
		TriggerCCPtr Trigger;
		WAYPOINT Origin;
		int Number;
		int MissionCount;
		TeamMissionClass MissionList[MAX_TEAM_MISSIONS];
		int ClassCount;
		TeamMemberClass Members[MAX_TEAM_CLASSCOUNT];
		unsigned char SaveLoadPadding[32];
	private:
		static char const *TMissions[TMISSION_COUNT];
};
/* Heaps (HEAP.H narrowed). */
class TeamTypeHeap {
	public:
		TeamTypeHeap(void);
		void *Allocate(void);
		int Free(TeamTypeClass *p);
		void Free_All(void);
		int Count(void) const;
		TeamTypeClass *Ptr(int index) const;
		int ID(TeamTypeClass const *p) const;
		bool Active[TEAMTYPE_MAX];
		TeamTypeClass *Slots[TEAMTYPE_MAX];
};
extern TeamTypeHeap TeamTypes;
class TriggerTypeHeap {
	public:
		TriggerTypeHeap(void);
		TriggerTypeClass *Ptr(int id) const;
		int Logical_ID(TriggerCCPtr const & t) const;
		int ID(TriggerTypeClass const *p) const;
		TriggerTypeClass *Slots[64];
};
extern TriggerTypeHeap TriggerTypes;
class TeamHeap {
	public:
		TeamHeap(void) : ActiveCount(0) { for (int i=0;i<64;i++) P[i]=0; }
		int Count(void) const { return ActiveCount; }
		TeamClass *Ptr(int i) const { return P[i]; }
		void Unregister(TeamClass *p);
		TeamClass *P[64];
		int ActiveCount;
};
extern TeamHeap Teams;
#endif
