// TIBERIANDAWN/SAVELOAD.CPP declarations.
#ifndef SAVELOAD_TD_H
#define SAVELOAD_TD_H
#include "saveloadstub.h"
bool Save_Game(int id, char *descr);
bool Save_Game(const char *file_name, const char *descr);
bool Load_Game(int id);
bool Load_Game(const char *file_name);
bool Save_Misc_Values(FileClass &file);
bool Load_Misc_Values(FileClass &file);
void Code_All_Pointers(void);
void Decode_All_Pointers(void);
bool Read_Object(void *ptr, int class_size, FileClass &file, bool has_vtable);
bool Write_Object(void *ptr, int class_size, FileClass &file);
bool Get_Savefile_Info(int id, char *buf, unsigned *scenp, HousesType *housep);
TARGET TechnoType_To_Target(TechnoTypeClass const *ptr);
TechnoTypeClass const * Target_To_TechnoType(TARGET target);
void * Get_VTable(void *ptr, int base_size);
void Set_VTable(void *ptr, int base_size, void *vtable);
#endif
