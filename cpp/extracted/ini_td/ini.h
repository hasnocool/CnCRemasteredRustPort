// `TIBERIANDAWN/INI.CPP`'s own declarations, as `FUNCTION.H` carries them.
//
// The shipped file includes only `function.h`; the extraction routes it at
// this header, whose stub (`inistub.h`) de-virtualises the scenario surface
// the live bodies reach. Measured (`tools/measure_units.py --defines
// shipped TIBERIANDAWN/INI.CPP`): 1060 own live lines (1081 with the
// umbrella on), class set AircraftClass, BuildingClass, CCFileClass,
// HouseClass, HouseTypeClass, InfantryClass, ObjectClass, OverlayClass,
// SmudgeClass, TeamTypeClass, TechnoClass, TemplateClass, TerrainClass,
// TriggerClass, UnitClass.
#ifndef INI_H
#define INI_H

#include "inistub.h"

void Set_Scenario_Name(char *buf, int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
bool Read_Scenario_Ini(char *root, bool fresh);
bool Read_Scenario_Ini_File(char *scenario_file_name, char *bin_file_name, const char *root, bool fresh);
bool Read_Movies_From_Scenario_Ini(char *root, bool fresh);
void Write_Scenario_Ini(char *root);
int Scan_Place_Object(ObjectClass *obj, CELL cell);

#endif
