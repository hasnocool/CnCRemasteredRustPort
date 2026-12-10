// Stub closure for REDALERT/MCI.CPP (cnc_mci): the reached slice of
// the Win32 MCI surface -- <windows.h> shim types plus the MCI_*
// parameter structs, command/capability constants and the scripted
// mciSendCommand recorder. MCI's body sits under #ifdef MCIMPEG,
// which the shipped DEFINES.H leaves commented out; this stub
// defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mcistub.cpp is translated with the unit; lib.rs
// mirrors the record accessors.
#ifndef MCISTUB_H
#define MCISTUB_H

#define MCIMPEG 1

#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef uint32_t MCIERROR;
typedef UINT MCIDEVICEID;

#define MCI_ALL_DEVICE_ID ((UINT)-1)

// MCI command ids (mmsystem.h / digitalv.h values).
#define MCI_OPEN 0x0803
#define MCI_CLOSE 0x0804
#define MCI_SYSINFO 0x0904
#define MCI_INFO 0x0905
#define MCI_GETDEVCAPS 0x0906

// MCI command flags (distinct bits; both sides share this header).
#define MCI_WAIT 0x0002
#define MCI_OPEN_TYPE 0x2000
#define MCI_SYSINFO_QUANTITY 0x0100
#define MCI_SYSINFO_NAME 0x0200
#define MCI_INFO_PRODUCT 0x0100
#define MCI_GETDEVCAPS_ITEM 0x0100

// MCI_GETDEVCAPS dwItem values (stub-local small ids).
#define MCI_GETDEVCAPS_DEVICE_TYPE 1
#define MCI_GETDEVCAPS_CAN_EJECT 2
#define MCI_GETDEVCAPS_CAN_PLAY 3
#define MCI_GETDEVCAPS_CAN_RECORD 4
#define MCI_GETDEVCAPS_CAN_SAVE 5
#define MCI_GETDEVCAPS_COMPOUND_DEVICE 6
#define MCI_GETDEVCAPS_HAS_AUDIO 7
#define MCI_GETDEVCAPS_HAS_VIDEO 8
#define MCI_GETDEVCAPS_USES_FILES 9

// MCI_DEVTYPE_* type ids (stub-local small ids).
#define MCI_DEVTYPE_ANIMATION 1
#define MCI_DEVTYPE_CD_AUDIO 2
#define MCI_DEVTYPE_DAT 3
#define MCI_DEVTYPE_DIGITAL_VIDEO 4
#define MCI_DEVTYPE_OTHER 5
#define MCI_DEVTYPE_OVERLAY 6
#define MCI_DEVTYPE_SCANNER 7
#define MCI_DEVTYPE_SEQUENCER 8
#define MCI_DEVTYPE_VCR 9
#define MCI_DEVTYPE_VIDEODISC 10
#define MCI_DEVTYPE_WAVEFORM_AUDIO 11

typedef struct tagMCI_OPEN_PARMS {
	uint32_t dwCallback;
	UINT wDeviceID;
	LPCSTR lpstrDeviceType;
	LPCSTR lpstrElementName;
	LPCSTR lpstrAlias;
} MCI_OPEN_PARMS;

typedef struct tagMCI_GENERIC_PARMS {
	uint32_t dwCallback;
} MCI_GENERIC_PARMS;

typedef struct tagMCI_SYSINFO_PARMS {
	uint32_t dwCallback;
	LPSTR lpstrReturn;
	uint32_t dwRetSize;
	uint32_t dwNumber;
} MCI_SYSINFO_PARMS;

typedef struct tagMCI_INFO_PARMS {
	uint32_t dwCallback;
	LPSTR lpstrReturn;
	uint32_t dwRetSize;
} MCI_INFO_PARMS;

typedef struct tagMCI_GETDEVCAPS_PARMS {
	uint32_t dwCallback;
	uint32_t dwReturn;
	uint32_t dwItem;
} MCI_GETDEVCAPS_PARMS;

#ifdef __cplusplus
extern "C" {
#endif
MCIERROR mciSendCommand(UINT wDeviceID, UINT wCommand, uint32_t dwFlags, DWORD_PTR dwParam);
#ifdef __cplusplus
}
#endif

struct McistubRecord {
	int SendCalls;
	unsigned int LastDevice;
	unsigned int LastCommand;
	uint32_t LastFlags;
	unsigned long long LastParam;
	int SysinfoResult;
	unsigned int SysinfoCount;
	int SysinfoNumber; // last dwNumber seen (NAME path)
	uint32_t SysinfoRetSize;
	int InfoResult;
	char ProductName[128];
	int OpenResult;
	unsigned int OpenDeviceID;
	int CloseResult;
	int CapsResult;
	uint32_t CapsValues[16];
	int CapsCalls;
	char DeviceNames[8][64];
	int DeviceNameCount;
};

#ifdef __cplusplus
extern "C" {
#endif
struct McistubRecord *CNC_MCI_Record_Get(void);
void CNC_MCI_Record_Reset(void);
void CNC_MCI_Sysinfo_Set(int result, unsigned int count);
void CNC_MCI_Info_Set(int result, char const *product);
void CNC_MCI_Open_Set(int result, unsigned int device_id);
void CNC_MCI_Close_Set(int result);
void CNC_MCI_Caps_Set(int result, unsigned int item, uint32_t value);
void CNC_MCI_DeviceName_Set(int index1based, char const *name);
#ifdef __cplusplus
}
#endif

#endif
