#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// TIBERIANDAWN/TEAMTYPE.H verbatim apart from de-virtualisation.
#ifndef TEAMTYPE_TD_H
#define TEAMTYPE_TD_H
#include "teamtypestub.h"
typedef enum TeamMissionType : char {
	TMISSION_NONE=-1, TMISSION_ATTACKBASE, TMISSION_ATTACKUNITS, TMISSION_ATTACKCIVILIANS,
	TMISSION_RAMPAGE, TMISSION_DEFENDBASE, TMISSION_MOVE, TMISSION_MOVECELL,
	TMISSION_RETREAT, TMISSION_GUARD, TMISSION_LOOP, TMISSION_ATTACKTARCOM,
	TMISSION_UNLOAD, TMISSION_COUNT, TMISSION_FIRST=0
} TeamMissionType;
typedef struct TeamMissionTag { TeamMissionType Mission; int Argument; } TeamMissionStruct;
class AbstractTypeClass {
	public:
		char IniName[9];
		int Name;
		AbstractTypeClass(void) {}
		AbstractTypeClass(int name, char const * ini) {
			Name = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		}
		void Set_Name(char const *buf) const {
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		}
		RTTIType What_Am_I(void) const { return RTTI_ABSTRACTTYPE; }
		unsigned short Get_Ownable(void) const { return 0xffff; }
		int Full_Name(void) const { return Name; }
};
class TeamTypeClass : public AbstractTypeClass {
	public:
		enum TeamTypeClassEnums { MAX_TEAM_CLASSCOUNT=5, MAX_TEAM_MISSIONS=20 };
		TeamTypeClass(void);
		~TeamTypeClass(void) {}
		static void Init(void);
		static void Read_INI(char *buffer);
		void Fill_In(char *name, char *entry);
		static void Write_INI(char *buffer, bool refresh);
		static void Read_Old_INI(char *buffer);
		static char * INI_Name(void) {return "TeamTypes";}
		bool Load(FileClass & file);
		bool Save(FileClass & file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
		static TeamTypeClass *As_Pointer(char *name);
		void Remove(void);
		TeamClass *Create_One_Of(void) const;
		void Destroy_All_Of(void) const;
		static char const *Name_From_Mission(TeamMissionType order);
		static TeamMissionType Mission_From_Name(char const *name);
		static TeamTypeClass const *Suggested_New_Team(HouseClass *house, cnc_long utypes, cnc_long itypes, bool alerted);
		TARGET As_Target(void) const;
		void *operator new(size_t);
		static void operator delete(void *ptr);
		int Validate(void) const;
		unsigned IsActive:1;
		unsigned IsRoundAbout:1;
		unsigned IsLearning:1;
		unsigned IsSuicide:1;
		unsigned IsAutocreate:1;
		unsigned IsMercenary:1;
		unsigned IsPrebuilt:1;
		unsigned IsReinforcable:1;
		unsigned IsTransient:1;
		int RecruitPriority;
		unsigned char InitNum;
		unsigned char MaxAllowed;
		unsigned char Fear;
		HousesType House;
		int MissionCount;
		TeamMissionStruct MissionList[MAX_TEAM_MISSIONS];
		unsigned char ClassCount;
		TechnoTypeClass const *Class[MAX_TEAM_CLASSCOUNT];
		unsigned char DesiredNum[MAX_TEAM_CLASSCOUNT];
		unsigned char SaveLoadPadding[32];
	private:
		static char const *TMissions[TMISSION_COUNT];
		static void *VTable;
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
class TriggerHeap {
	public:
		TriggerHeap(void) : ActiveCount(0) { for (int i=0;i<64;i++) P[i]=0; }
		int Count(void) const { return ActiveCount; }
		TriggerClass *Ptr(int i) const { return P[i]; }
		TriggerClass *P[64];
		int ActiveCount;
};
extern TriggerHeap Triggers;
class TeamHeap {
	public:
		TeamHeap(void) : ActiveCount(0) { for (int i=0;i<64;i++) P[i]=0; }
		int Count(void) const { return ActiveCount; }
		TeamClass *Ptr(int i) const { return P[i]; }
		TeamClass *P[64];
		int ActiveCount;
};
extern TeamHeap Teams;
#endif
