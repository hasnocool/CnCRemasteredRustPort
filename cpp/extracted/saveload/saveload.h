// REDALERT/SAVELOAD.CPP declarations.
#ifndef SAVELOAD_H
#define SAVELOAD_H
#include "saveloadstub.h"
bool Save_Game(int id, char const *descr, bool save_net);
bool Save_Game(const char *file_name, const char *descr);
bool Load_Game(int id);
bool Load_Game(const char *file_name);
bool Save_Misc_Values(Pipe &file);
bool Load_Misc_Values(Straw &file);
bool Save_MPlayer_Values(Pipe &file);
bool Load_MPlayer_Values(Straw &file);
void Code_All_Pointers(void);
void Decode_All_Pointers(void);
bool Get_Savefile_Info(int id, char *buf, unsigned *scenp, HousesType *housep);
void MPlayer_Save_Message(void);
extern bool NowSavingGame;
#endif
