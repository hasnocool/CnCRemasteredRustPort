#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// REDALERT/EVENT.H narrowed to the members QUEUE.CPP reaches, plus
// QUEUE.H's QueueClass<T,size> (FIFO bodies in queuestub.cpp, explicit
// instantiations for the OutList/DoList sizes) and the queue globals.
#ifndef QUEUE_LOCAL_H
#define QUEUE_LOCAL_H
#include "queuestub.h"

class EventClass {
	public:
		typedef enum EventType : unsigned char {
			EMPTY, ALLY, MEGAMISSION, MEGAMISSION_F, IDLE, SCATTER, DESTRUCT,
			DEPLOY, PLACE, OPTIONS, GAMESPEED, PRODUCE, SUSPEND, ABANDON,
			PRIMARY, SPECIAL_PLACE, EXIT, ANIMATION, REPAIR, SELL, SELLCELL,
			SPECIAL, FRAMESYNC, MESSAGE, RESPONSE_TIME, FRAMEINFO, SAVEGAME,
			ARCHIVE, ADDPLAYER, TIMING, PROCESS_TIME, PROPOSE_DRAW, RETRACT_DRAW, LAST_EVENT
		} EventType;
		EventType Type;
		unsigned Frame : 26;
		unsigned ID : 5;
		unsigned IsExecuted : 1;
		union {
			struct { SpecialClass Data; } Options;
			struct { CELL Cell; } SellCell;
			struct { xTargetClass Whom; } Target;
			struct { AnimType What; HousesType Owner; COORDINATE Where; int Visible; } Anim;
			struct { int Value; } General;
			struct { xTargetClass Whom; MissionType Mission; xTargetClass Target; xTargetClass Destination; } MegaMission;
			struct { xTargetClass Whom; MissionType Mission; xTargetClass Target; xTargetClass Destination; SpeedType Speed; MPHType MaxSpeed; } MegaMission_F;
			struct { xTargetClass Whom; MissionType Mission; } Mission;
			struct { xTargetClass Whom; xTargetClass Where; } NavCom;
			struct { xTargetClass Whom; xTargetClass Target; } TarCom;
			struct { RTTIType Type; int ID; } Specific;
			struct { RTTIType Type; CELL Cell; } Place;
			struct { int ID; CELL Cell; } Special;
			struct { cnc_ulong CRC; unsigned short CommandCount; unsigned char Delay; } FrameInfo;
			struct { void *Pointer; cnc_ulong Size; } Variable;
			struct { unsigned short DesiredFrameRate; unsigned short MaxAhead; } Timing;
			struct { unsigned short AverageTicks; } ProcessTime;
		} Data;
		EventClass(void);
		EventClass(EventType type);
		EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination);
		EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination, SpeedType speed, MPHType maxspeed);
		void Execute(void);
		static unsigned char EventLength[LAST_EVENT];
		static char *EventNames[LAST_EVENT];
};

/* QUEUE.H verbatim semantics; Count is a plain int in this narrowed copy
** (the shipped const int is mutated through a cast in Init/Add/Next). */
template<class T, int size> class QueueClass {
	public:
		int Count;
		QueueClass(void);
		T & operator[](int index);
		T & First(void);
		void Init(void);
		int Next(void);
		int Add(T const &q);
		int Get_Head(void);
		int Get_Tail(void);
		T * Get_Array(void);
	private:
		int Head;
		int Tail;
		T Array[size];
};

extern QueueClass<EventClass, MAX_EVENTS> OutList;
extern QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;
#ifdef MIRROR_QUEUE
extern QueueClass<EventClass, (MAX_EVENTS * 64)> MirrorList;
#endif

bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination);
bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination, SpeedType speed, MPHType maxspeed);
bool Queue_Options(void);
bool Queue_Exit(void);
void Queue_AI(void);
int Add_Uncompressed_Events(void *buf, int bufsize, int frame_delay, int size, int cap);
int Add_Compressed_Events(void *buf, int bufsize, int frame_delay, int size, int cap);
int Extract_Uncompressed_Events(void *buf, int bufsize);
int Extract_Compressed_Events(void *buf, int bufsize);
void Add_CRC(cnc_ulong *crc, cnc_ulong val);
void Dump_Packet_Too_Late_Stuff(EventClass *event, ConnManClass *net, cnc_long *their_frame, unsigned short *their_sent, unsigned short *their_recv);
void Check_Mirror(void);
extern int NetMonoMode;
extern int NewMonoMode;

/* Harness controls for the two event queues (identical on the Rust side). */
extern "C" {
void CNC_Queue_ListsReset(void);
int CNC_Queue_OutCount(void);
int CNC_Queue_DoCount(void);
int CNC_Queue_OutType(int i);
int CNC_Queue_DoType(int i);
unsigned int CNC_Queue_OutFrame(int i);
unsigned int CNC_Queue_DoFrame(int i);
unsigned int CNC_Queue_OutId(int i);
unsigned int CNC_Queue_DoId(int i);
int CNC_Queue_OutExecuted(int i);
int CNC_Queue_DoExecuted(int i);
int CNC_Queue_OutWhom(int i);
int CNC_Queue_DoWhom(int i);
int CNC_Queue_OutMission(int i);
int CNC_Queue_DoMission(int i);
int CNC_Queue_OutTarget(int i);
int CNC_Queue_DoTarget(int i);
int CNC_Queue_OutDest(int i);
int CNC_Queue_DoDest(int i);
int CNC_Queue_OutSpeed(int i);
int CNC_Queue_OutMaxSpeed(int i);
cnc_ulong CNC_Queue_DoCRC(int i);
int CNC_Queue_DoCmdCount(int i);
int CNC_Queue_DoDelay(int i);
void CNC_Queue_DoAddRaw(int type, unsigned int frame, unsigned int id, int executed);
void CNC_Queue_OutAddRaw(int type, unsigned int frame, unsigned int id, int executed);
void CNC_Queue_DoSetFrameInfo(int i, cnc_ulong crc, int cmdcount, int delay);
void CNC_Queue_EventWriteFields(void *ev, int type, unsigned int frame, unsigned int id, int executed, int whom, int mission, int target, int dest);
void CNC_Queue_EventReadFields(const void *ev, int *type, unsigned int *frame, unsigned int *id, int *executed, int *whom, int *mission, int *target, int *dest);
}
#endif
