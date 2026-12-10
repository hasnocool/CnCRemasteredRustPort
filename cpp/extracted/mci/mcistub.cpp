// mcistub.cpp -- scripted MCI recorder definitions for
// REDALERT/MCI.CPP closure. Translated with the unit; lib.rs
// mirrors the record accessors.
#include "mcistub.h"
#include <cstdio>
#include <cstring>

static McistubRecord record;

extern "C" MCIERROR mciSendCommand(UINT wDeviceID, UINT wCommand, DWORD dwFlags, DWORD_PTR dwParam)
{
	record.SendCalls++;
	record.LastDevice = wDeviceID;
	record.LastCommand = wCommand;
	record.LastFlags = dwFlags;
	record.LastParam = (unsigned long long)dwParam;
	switch (wCommand) {
	case MCI_SYSINFO: {
		MCI_SYSINFO_PARMS *p = (MCI_SYSINFO_PARMS *)(void *)dwParam;
		record.SysinfoRetSize = p ? (unsigned long)p->dwRetSize : 0;
		if (dwFlags & MCI_SYSINFO_QUANTITY) {
			if (p && p->lpstrReturn) *(unsigned int *)(void *)p->lpstrReturn = record.SysinfoCount;
		} else if (dwFlags & MCI_SYSINFO_NAME) {
			record.SysinfoNumber = p ? (int)p->dwNumber : 0;
			if (p && p->lpstrReturn) {
				int idx = record.SysinfoNumber - 1;
				const char *src = (idx >= 0 && idx < 8) ? record.DeviceNames[idx] : "";
				std::snprintf(p->lpstrReturn, p->dwRetSize ? p->dwRetSize : 1, "%s", src);
			}
		}
		return (MCIERROR)record.SysinfoResult;
	}
	case MCI_INFO: {
		MCI_INFO_PARMS *p = (MCI_INFO_PARMS *)(void *)dwParam;
		if (p && p->lpstrReturn)
			std::snprintf(p->lpstrReturn, p->dwRetSize ? p->dwRetSize : 1, "%s", record.ProductName);
		return (MCIERROR)record.InfoResult;
	}
	case MCI_OPEN:
		if (dwParam) ((MCI_OPEN_PARMS *)(void *)dwParam)->wDeviceID = record.OpenDeviceID;
		return (MCIERROR)record.OpenResult;
	case MCI_CLOSE:
		return (MCIERROR)record.CloseResult;
	case MCI_GETDEVCAPS: {
		record.CapsCalls++;
		MCI_GETDEVCAPS_PARMS *p = (MCI_GETDEVCAPS_PARMS *)(void *)dwParam;
		if (p && p->dwItem < 16) p->dwReturn = (DWORD)record.CapsValues[p->dwItem];
		return (MCIERROR)record.CapsResult;
	}
	default:
		return 0;
	}
}

extern "C" {
McistubRecord *CNC_MCI_Record_Get(void) { return &record; }
void CNC_MCI_Record_Reset(void) { memset(&record, 0, sizeof(record)); }
void CNC_MCI_Sysinfo_Set(int result, unsigned int count)
{
	record.SysinfoResult = result;
	record.SysinfoCount = count;
}
void CNC_MCI_Info_Set(int result, char const *product)
{
	record.InfoResult = result;
	if (product) std::snprintf(record.ProductName, sizeof(record.ProductName), "%s", product);
}
void CNC_MCI_Open_Set(int result, unsigned int device_id)
{
	record.OpenResult = result;
	record.OpenDeviceID = device_id;
}
void CNC_MCI_Close_Set(int result) { record.CloseResult = result; }
void CNC_MCI_Caps_Set(int result, unsigned int item, unsigned long value)
{
	record.CapsResult = result;
	if (item < 16) record.CapsValues[item] = value;
}
void CNC_MCI_DeviceName_Set(int index1based, char const *name)
{
	if (index1based >= 1 && index1based <= 8 && name) {
		std::snprintf(record.DeviceNames[index1based - 1],
			sizeof(record.DeviceNames[0]), "%s", name);
		if (index1based > record.DeviceNameCount) record.DeviceNameCount = index1based;
	}
}
} /* extern "C" */
