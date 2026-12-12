#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// TIBERIANDAWN/EVENT.H narrowed to the members QUEUE.CPP reaches, plus
// QUEUE.H's QueueClass<T,size> (FIFO bodies in queuestub.cpp, explicit
// instantiations for the OutList/DoList sizes) and the queue globals.
#ifndef QUEUE_TD_LOCAL_H
#define QUEUE_TD_LOCAL_H
#include "queuestub.h"

class EventClass {
	public:
		typedef enum EventType : unsigned char {
			EMPTY, ALLY, MEGAMISSION, IDLE, SCATTER, DESTRUCT, DEPLOY, PLACE,
			OPTIONS, GAMESPEED, PRODUCE, SUSPEND, ABANDON, PRIMARY,
			SPECIAL_PLACE, EXIT, ANIMATION, REPAIR, SELL, SPECIAL, FRAMESYNC,
			MESSAGE, RESPONSE_TIME, FRAMEINFO, ARCHIVE, TIMING, PROCESS_TIME,
			LAST_EVENT
		} EventType;
		EventType Type;
		unsigned Frame : 27;
		unsigned ID : 4;
		unsigned IsExecuted : 1;
		unsigned char MPlayerID;
		union {
			struct { SpecialClass Data; } Options;
			struct { TARGET Whom; } Target;
			struct { AnimType What; HousesType Owner; COORDINATE Where; int Visible; } Anim;
			struct { int Value; } General;
			struct { TARGET Whom; MissionType Mission; TARGET Target; TARGET Destination; } MegaMission;
			struct { TARGET Whom; MissionType Mission; } Mission;
			struct { TARGET Whom; TARGET Where; } NavCom;
			struct { TARGET Whom; TARGET Target; } TarCom;
			struct { RTTIType Type; int ID; } Specific;
			struct { RTTIType Type; CELL Cell; } Place;
			struct { int ID; CELL Cell; } Special;
			struct { cnc_ulong CRC; unsigned short CommandCount; unsigned char Delay; } FrameInfo;
			struct { unsigned short DesiredFrameRate; unsigned short MaxAhead; } Timing;
			struct { unsigned short AverageTicks; } ProcessTime;
		} Data;
		EventClass(void);
		EventClass(EventType type);
		EventClass(TARGET src, MissionType mission, TARGET target, TARGET destination);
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
extern QueueClass<EventClass, (MAX_EVENTS * 8)> DoList;

bool Queue_Mission(TARGET whom, MissionType mission, TARGET target, TARGET destination);
bool Queue_Options(void);
bool Queue_Exit(void);
void Queue_AI(void);
int Add_Uncompressed_Events(void *buf, int bufsize, int frame_delay, int size, int cap);
int Add_Compressed_Events(void *buf, int bufsize, int frame_delay, int size, int cap);
int Extract_Uncompressed_Events(void *buf, int bufsize);
int Extract_Compressed_Events(void *buf, int bufsize);
void Add_CRC(cnc_ulong *crc, cnc_ulong val);
void Print_CRCs(EventClass *ev);
void Dump_Packet_Too_Late_Stuff(EventClass *event);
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
int CNC_Queue_OutMPlayerId(int i);
int CNC_Queue_DoMPlayerId(int i);
cnc_ulong CNC_Queue_DoCRC(int i);
int CNC_Queue_DoCmdCount(int i);
int CNC_Queue_DoDelay(int i);
void CNC_Queue_DoAddRaw(int type, unsigned int frame, unsigned int id, int mplayerid, int executed);
void CNC_Queue_OutAddRaw(int type, unsigned int frame, unsigned int id, int mplayerid, int executed);
void CNC_Queue_DoSetFrameInfo(int i, cnc_ulong crc, int cmdcount, int delay);
void CNC_Queue_EventWriteFields(void *ev, int type, unsigned int frame, unsigned int id, int mplayerid, int executed, int whom, int mission, int target, int dest);
void CNC_Queue_EventReadFields(const void *ev, int *type, unsigned int *frame, unsigned int *id, int *mplayerid, int *executed, int *whom, int *mission, int *target, int *dest);
int CNC_Queue_EventDataOffset(void);
int CNC_Queue_FrameInfoSize(void);
}
#endif
