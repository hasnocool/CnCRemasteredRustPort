// Differential harness for the Red Alert `TerrainClass`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/terrain \
//     -isystem cpp/win32shim cpp/harness/terrain_diff.cpp \
//     cpp/extracted/terrain/terrain.cpp cpp/extracted/terrain/terrainstub.cpp \
//     rust/target/release/libcnc_terrain.a -lpthread -ldl -lm \
//     -o /tmp/cnc_terrain_diff

#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#define protected public
#include "terrain.h"
#undef private
#undef protected

struct CNC_Terrain_Record {
	int ObjectMark_Calls;
	int ObjectMark_Return;
	int ObjectLimbo_Calls;
	int ObjectLimbo_Return;
	int ObjectUnlimbo_Calls;
	unsigned ObjectUnlimbo_LastCoord;
	int ObjectUnlimbo_LastDir;
	int ObjectUnlimbo_Return;
	int ObjectAI_Calls;
	int DetachAll_Calls;
	int TakeDamage_Calls;
	int TakeDamage_LastDamageIn;
	int TakeDamage_DamageOut;
	int TakeDamage_LastDistance;
	int TakeDamage_LastWarhead;
	int TakeDamage_LastForced;
	int TakeDamage_SourceNull;
	int TakeDamage_Return;
	int MapPickUp_Calls;
	int MapPickUp_LastCell;
	int MapPickUp_LastId;
	int MapPlaceDown_Calls;
	int MapPlaceDown_LastCell;
	int MapPlaceDown_LastId;
	int MapRefresh_Calls;
	int MapRefresh_LastCell;
	int MapRefresh_FirstValue;
	int MapZoneReset_Calls;
	int MapZoneReset_LastFlags;
	int CellClear_Calls;
	int CellClear_LastSpeed;
	int CellClear_Return;
	int CellClearFloat_Return;
	int CellSpread_Calls;
	int CellSpread_LastCell;
	int CellSpread_LastFlag;
	int AnimCtor_Calls;
	int AnimCtor_LastType;
	unsigned AnimCtor_LastCoord;
	int AnimCtor_LastDuration;
	int AnimAttach_Calls;
	int AnimAttach_LastType;
	int ShortenAnims_Calls;
	int DrawShape_Calls;
	int DrawShape_LastShapenum;
	int DrawShape_LastX;
	int DrawShape_LastY;
	int DrawShape_LastWindow;
	int DrawShape_LastFlags;
	int DrawShape_TheaterAtCall;
	int DrawShape_FadingIsMap;
	int DrawShape_GhostIsMap;
	int DrawShape_ShapeNull;
	int BuildFrameCount_Calls;
	int BuildFrameCount_Return;
	int PoolAllocate_Calls;
	int PoolFree_Calls;
	int PoolFreeAll_Calls;
	int IsSelected_Return;
	int GetImageData_Null;
	unsigned GetImageData_Value;
	int AsCoord_Calls;
	unsigned AsCoord_Value;
	int IniClear_Calls;
	char IniClear_LastSection[16];
	int IniPut_Calls;
	char IniPut_LastSection[16];
	char IniPut_LastEntry[16];
	int IniPut_LastTerrain;
	int IniPut_TerrainLog[32];
	char IniPut_EntryLog[32][16];
	int TypePtr_Calls;
};

extern "C" {
const CNC_Terrain_Record *CNC_Terrain_Record_Get(void);
void CNC_Terrain_Record_Reset(void);
void CNC_Terrain_Set_GameActive(int);
void CNC_Terrain_Set_DebugMap(int);
void CNC_Terrain_Set_Frame(long);
void CNC_Terrain_Set_GrowthRate(long);
void CNC_Terrain_Set_Theater(int);
void CNC_Terrain_Set_Type(int,int,unsigned,int,int,int,int,int);
void CNC_Terrain_Set_ImageNull(int);
void CNC_Terrain_Set_RadarIcon(int,int);
void CNC_Terrain_Set_CellClearReturn(int);
void CNC_Terrain_Set_CellClearFloatReturn(int);
void CNC_Terrain_Set_CellMonolith(int,int);
int CNC_Terrain_Get_CellMonolith(int);
void CNC_Terrain_Set_Overlap(int,int);
void CNC_Terrain_Set_Occupy(int,int);
void CNC_Terrain_Set_ObjectMarkReturn(int);
void CNC_Terrain_Set_ObjectLimboReturn(int);
void CNC_Terrain_Set_ObjectUnlimboReturn(int);
void CNC_Terrain_Set_TakeDamageReturn(int);
void CNC_Terrain_Set_TakeDamageDamageOut(int);
void CNC_Terrain_Set_BuildFrameCountReturn(int);
void CNC_Terrain_Set_IsSelectedReturn(int);
void CNC_Terrain_Set_AsCoordValue(unsigned);
void CNC_Terrain_Set_IniEntry(int,int,const char*);
int CNC_Terrain_Pool_Used(int);

void *cnc_terrain_create(int8_t,int16_t);
void cnc_terrain_destroy(void*);
unsigned char cnc_terrain_take_damage(void*,int*,int,int8_t,int,int);
unsigned cnc_terrain_mark(void*,unsigned char);
void cnc_terrain_draw_it(const void*,int,int,unsigned char);
unsigned char cnc_terrain_can_enter_cell(const void*,int16_t,int8_t);
unsigned cnc_terrain_catch_fire(void*);
void cnc_terrain_fire_out(void*);
void cnc_terrain_ai(void*);
unsigned cnc_terrain_unlimbo(void*,unsigned,int);
unsigned cnc_terrain_limbo(void*);
void cnc_terrain_start_to_crumble(void*);
unsigned cnc_terrain_center_coord(const void*);
unsigned cnc_terrain_sort_y(const void*);
unsigned cnc_terrain_target_coord(const void*);
unsigned char *cnc_terrain_radar_icon(void*,int16_t);
void cnc_terrain_init(void);
void *cnc_terrain_ini_create(void);
void cnc_terrain_ini_destroy(void*);
void cnc_terrain_read_ini(void*);
void cnc_terrain_write_ini(void*);
void cnc_terrain_set_coord(void*,unsigned);
void cnc_terrain_set_strength(void*,int16_t);
void cnc_terrain_set_height(void*,int);
void cnc_terrain_set_is_active(void*,unsigned);
void cnc_terrain_set_is_in_limbo(void*,unsigned);
void cnc_terrain_set_stage(void*,unsigned);
void cnc_terrain_set_rate(void*,int);
void cnc_terrain_set_timer(void*,long,long);
void cnc_terrain_set_is_on_fire(void*,unsigned);
void cnc_terrain_set_is_crumbling(void*,unsigned);
int cnc_terrain_get_id(const void*);
unsigned cnc_terrain_get_coord(const void*);
int16_t cnc_terrain_get_strength(const void*);
unsigned cnc_terrain_get_is_active(const void*);
unsigned cnc_terrain_get_is_in_limbo(const void*);
unsigned cnc_terrain_get_stage(const void*);
unsigned cnc_terrain_get_is_on_fire(const void*);
unsigned cnc_terrain_get_is_crumbling(const void*);
int8_t cnc_terrain_get_class_type(const void*);
void cnc_terrain_record_reset(void);
const CNC_Terrain_Record *cnc_terrain_record_get(void);
void cnc_terrain_set_game_active(int);
void cnc_terrain_set_debug_map(int);
void cnc_terrain_set_frame(long);
void cnc_terrain_set_growth_rate(long);
void cnc_terrain_set_theater(int);
void cnc_terrain_set_type(int,int8_t,unsigned,int,int,int,unsigned char,int);
void cnc_terrain_set_image_null(int);
void cnc_terrain_set_radar_icon(int,int);
void cnc_terrain_set_cell_clear_return(int);
void cnc_terrain_set_cell_clear_float_return(int);
void cnc_terrain_set_cell_monolith(int16_t,int);
int cnc_terrain_get_cell_monolith(int16_t);
void cnc_terrain_set_overlap(int,int);
void cnc_terrain_set_occupy(int,int);
void cnc_terrain_set_object_mark_return(int);
void cnc_terrain_set_object_limbo_return(int);
void cnc_terrain_set_object_unlimbo_return(int);
void cnc_terrain_set_take_damage_return(int);
void cnc_terrain_set_take_damage_damage_out(int);
void cnc_terrain_set_build_frame_count_return(int);
void cnc_terrain_set_is_selected_return(int);
void cnc_terrain_set_as_coord_value(unsigned);
void cnc_terrain_set_ini_entry(int,int,const char*);
int cnc_terrain_pool_used(int);
}

static int Checks = 0;
static int Failures = 0;

#define CHECK_EQ(name, got, want) do { \
	Checks++; \
	long long g_ = (long long)(got); long long w_ = (long long)(want); \
	if (g_ != w_) { Failures++; printf("FAIL %s: got %lld want %lld\n", name, g_, w_); } \
} while (0)

static void ResetBoth(void)
{
	CNC_Terrain_Record_Reset();
	cnc_terrain_record_reset();
}

static void CheckRecords(const char *name)
{
	const CNC_Terrain_Record *a = CNC_Terrain_Record_Get();
	const CNC_Terrain_Record *b = cnc_terrain_record_get();
	char buf[160];
#define RC(field) do { snprintf(buf,sizeof buf,"%s.%s",name,#field); CHECK_EQ(buf,a->field,b->field); } while(0)
	RC(ObjectMark_Calls); RC(ObjectMark_Return); RC(ObjectLimbo_Calls); RC(ObjectLimbo_Return);
	RC(ObjectUnlimbo_Calls); RC(ObjectUnlimbo_LastCoord); RC(ObjectUnlimbo_LastDir); RC(ObjectUnlimbo_Return);
	RC(ObjectAI_Calls); RC(DetachAll_Calls); RC(TakeDamage_Calls); RC(TakeDamage_LastDamageIn);
	RC(TakeDamage_DamageOut); RC(TakeDamage_LastDistance); RC(TakeDamage_LastWarhead); RC(TakeDamage_LastForced);
	RC(TakeDamage_SourceNull); RC(TakeDamage_Return);
	RC(MapPickUp_Calls); RC(MapPickUp_LastCell); RC(MapPickUp_LastId);
	RC(MapPlaceDown_Calls); RC(MapPlaceDown_LastCell); RC(MapPlaceDown_LastId);
	RC(MapRefresh_Calls); RC(MapRefresh_LastCell); RC(MapRefresh_FirstValue);
	RC(MapZoneReset_Calls); RC(MapZoneReset_LastFlags);
	RC(CellClear_Calls); RC(CellClear_LastSpeed); RC(CellClear_Return); RC(CellClearFloat_Return);
	RC(CellSpread_Calls); RC(CellSpread_LastCell); RC(CellSpread_LastFlag);
	RC(AnimCtor_Calls); RC(AnimCtor_LastType); RC(AnimCtor_LastCoord); RC(AnimCtor_LastDuration);
	RC(AnimAttach_Calls); RC(AnimAttach_LastType); RC(ShortenAnims_Calls);
	RC(DrawShape_Calls); RC(DrawShape_LastShapenum); RC(DrawShape_LastX); RC(DrawShape_LastY);
	RC(DrawShape_LastWindow); RC(DrawShape_LastFlags); RC(DrawShape_TheaterAtCall);
	RC(DrawShape_FadingIsMap); RC(DrawShape_GhostIsMap); RC(DrawShape_ShapeNull);
	RC(BuildFrameCount_Calls); RC(BuildFrameCount_Return);
	RC(PoolAllocate_Calls); RC(PoolFree_Calls); RC(PoolFreeAll_Calls);
	RC(IsSelected_Return); RC(GetImageData_Null); RC(GetImageData_Value);
	RC(AsCoord_Calls); RC(AsCoord_Value);
	RC(IniClear_Calls); RC(IniPut_Calls); RC(IniPut_LastTerrain); RC(TypePtr_Calls);
#undef RC
	snprintf(buf,sizeof buf,"%s.IniClear_LastSection",name);
	CHECK_EQ(buf,strcmp(a->IniClear_LastSection,b->IniClear_LastSection)==0,1);
	snprintf(buf,sizeof buf,"%s.IniPut_LastSection",name);
	CHECK_EQ(buf,strcmp(a->IniPut_LastSection,b->IniPut_LastSection)==0,1);
	snprintf(buf,sizeof buf,"%s.IniPut_LastEntry",name);
	CHECK_EQ(buf,strcmp(a->IniPut_LastEntry,b->IniPut_LastEntry)==0,1);
	for (int i = 0; i < 32; i++) {
		snprintf(buf,sizeof buf,"%s.IniPut_TerrainLog[%d]",name,i);
		CHECK_EQ(buf,a->IniPut_TerrainLog[i],b->IniPut_TerrainLog[i]);
		snprintf(buf,sizeof buf,"%s.IniPut_EntryLog[%d]",name,i);
		CHECK_EQ(buf,strcmp(a->IniPut_EntryLog[i],b->IniPut_EntryLog[i])==0,1);
	}
}

static void SetTypeBoth(int index,int type,unsigned center,int theater,int water,int immune,int armor,int maxs)
{
	CNC_Terrain_Set_Type(index,type,center,theater,water,immune,armor,maxs);
	cnc_terrain_set_type(index,(int8_t)type,center,theater,water,immune,(unsigned char)armor,maxs);
}

int main(void)
{
	// --- constructor, no cell ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		CHECK_EQ("ctor.coord",cnc_terrain_get_coord(r),(long)c->Coord);
		CHECK_EQ("ctor.strength",cnc_terrain_get_strength(r),(long)c->Strength);
		CHECK_EQ("ctor.active",cnc_terrain_get_is_active(r),(long)c->IsActive);
		CHECK_EQ("ctor.limbo",cnc_terrain_get_is_in_limbo(r),(long)c->IsInLimbo);
		CHECK_EQ("ctor.id",cnc_terrain_get_id(r),(long)c->ID);
		CHECK_EQ("ctor.type",cnc_terrain_get_class_type(r),(long)c->Class->Type);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("ctor");

	// --- constructor, bad theater deletes ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_Theater(1); cnc_terrain_set_theater(1);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,100);
		void *r = cnc_terrain_create(TERRAIN_TREE1,100);
		CHECK_EQ("ctor_bad.active",cnc_terrain_get_is_active(r),(long)c->IsActive);
		// Both already deleted themselves via the ctor; do not delete again
		// (the Rust wrapper box intentionally leaks here).
	}
	CheckRecords("ctor_bad");

	// --- constructor, good theater unlimbos ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,100);
		void *r = cnc_terrain_create(TERRAIN_TREE1,100);
		CHECK_EQ("ctor_good.active",cnc_terrain_get_is_active(r),(long)c->IsActive);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("ctor_good");

	// --- Take_Damage ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_TakeDamageReturn(RESULT_DESTROYED); cnc_terrain_set_take_damage_return(RESULT_DESTROYED);
	CNC_Terrain_Set_TakeDamageDamageOut(0); cnc_terrain_set_take_damage_damage_out(0);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		int dc = 9, dr = 9;
		ResultType rc = c->Take_Damage(dc,3,WARHEAD_HE,NULL,true);
		unsigned char rr = cnc_terrain_take_damage(r,&dr,3,WARHEAD_HE,1,1);
		CHECK_EQ("td.res",rr,(long)rc);
		CHECK_EQ("td.dmg",dr,dc);
		CHECK_EQ("td.crumbling",cnc_terrain_get_is_crumbling(r),(long)c->IsCrumbling);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("td");

	// --- Mark ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_Overlap(0,7); cnc_terrain_set_overlap(0,7);
	CNC_Terrain_Set_Occupy(0,9); cnc_terrain_set_occupy(0,9);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		CNC_Terrain_Set_ObjectMarkReturn(0); cnc_terrain_set_object_mark_return(0);
		CHECK_EQ("mark.fail",cnc_terrain_mark(r,MARK_UP), c->Mark(MARK_UP)?1:0);
		CNC_Terrain_Set_ObjectMarkReturn(1); cnc_terrain_set_object_mark_return(1);
		CHECK_EQ("mark.up",cnc_terrain_mark(r,MARK_UP), c->Mark(MARK_UP)?1:0);
		CHECK_EQ("mark.down",cnc_terrain_mark(r,MARK_DOWN), c->Mark(MARK_DOWN)?1:0);
		CHECK_EQ("mark.change",cnc_terrain_mark(r,MARK_CHANGE), c->Mark(MARK_CHANGE)?1:0);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("mark");

	// --- Draw_It ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		c->Draw_It(10,20,WINDOW_MAIN); cnc_terrain_draw_it(r,10,20,WINDOW_MAIN);
		c->Strength = 1; cnc_terrain_set_strength(r,1);
		CNC_Terrain_Set_DebugMap(1); cnc_terrain_set_debug_map(1);
		CNC_Terrain_Set_IsSelectedReturn(1); cnc_terrain_set_is_selected_return(1);
		c->Draw_It(10,20,WINDOW_MAIN); cnc_terrain_draw_it(r,10,20,WINDOW_MAIN);
		CNC_Terrain_Set_ImageNull(1); cnc_terrain_set_image_null(1);
		c->Draw_It(10,20,WINDOW_MAIN); cnc_terrain_draw_it(r,10,20,WINDOW_MAIN);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("draw");

	// --- Can_Enter_Cell ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_Occupy(0,0); cnc_terrain_set_occupy(0,0);
	CNC_Terrain_Set_Occupy(1,32767); cnc_terrain_set_occupy(1,32767);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		CHECK_EQ("enter.oob",cnc_terrain_can_enter_cell(r,20000,FACING_NONE),(long)c->Can_Enter_Cell(20000,FACING_NONE));
		CHECK_EQ("enter.ok",cnc_terrain_can_enter_cell(r,100,FACING_NONE),(long)c->Can_Enter_Cell(100,FACING_NONE));
		CNC_Terrain_Set_CellClearReturn(0); cnc_terrain_set_cell_clear_return(0);
		CHECK_EQ("enter.no",cnc_terrain_can_enter_cell(r,100,FACING_NONE),(long)c->Can_Enter_Cell(100,FACING_NONE));
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("enter");

	// --- Catch_Fire / Fire_Out ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		CHECK_EQ("catch.ok",cnc_terrain_catch_fire(r), c->Catch_Fire()?1:0);
		CHECK_EQ("catch.onfire",cnc_terrain_get_is_on_fire(r),(long)c->IsOnFire);
		CHECK_EQ("catch.again",cnc_terrain_catch_fire(r), c->Catch_Fire()?1:0);
		c->Strength = 0; cnc_terrain_set_strength(r,0);
		c->Fire_Out(); cnc_terrain_fire_out(r);
		CHECK_EQ("fireout.onfire",cnc_terrain_get_is_on_fire(r),(long)c->IsOnFire);
		CHECK_EQ("fireout.crumbling",cnc_terrain_get_is_crumbling(r),(long)c->IsCrumbling);
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("fire");

	// --- Limbo / coords / radar ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_RadarIcon(2,2); cnc_terrain_set_radar_icon(2,2);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		c->Height = 100; cnc_terrain_set_height(r,100);
		CHECK_EQ("coord.center",cnc_terrain_center_coord(r),(long)c->Center_Coord());
		CHECK_EQ("coord.sorty",cnc_terrain_sort_y(r),(long)c->Sort_Y());
		CHECK_EQ("coord.target",cnc_terrain_target_coord(r),(long)c->Target_Coord());
		unsigned char *ic = c->Radar_Icon(258);
		unsigned char *ir = cnc_terrain_radar_icon(r,258);
		CHECK_EQ("radar.nullmatch",(ic==NULL),(ir==NULL));
		if (ic && ir) CHECK_EQ("radar.byte",*ir,*ic);
		CHECK_EQ("radar.oob",(cnc_terrain_radar_icon(r,259)==NULL),(c->Radar_Icon(259)==NULL));
		c->IsInLimbo = 0; cnc_terrain_set_is_in_limbo(r,0);
		CNC_Terrain_Set_CellMonolith(257,1); cnc_terrain_set_cell_monolith(257,1);
		CHECK_EQ("limbo.ret",cnc_terrain_limbo(r), c->Limbo()?1:0);
		CHECK_EQ("limbo.mono",cnc_terrain_get_cell_monolith(257), CNC_Terrain_Get_CellMonolith(257));
		delete c;
		cnc_terrain_destroy(r);
	}
	CheckRecords("limbo");

	// --- AI mine + crumble delete ---
	ResetBoth();
	SetTypeBoth(TERRAIN_MINE,TERRAIN_MINE,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_GrowthRate(2); cnc_terrain_set_growth_rate(2);
	CNC_Terrain_Set_Frame(1800); cnc_terrain_set_frame(1800);
	CNC_Terrain_Set_AsCoordValue(XY_Coord(256,512)); cnc_terrain_set_as_coord_value(XY_Coord(256,512));
	{
		TerrainClass *c = new TerrainClass(TERRAIN_MINE,-1);
		void *r = cnc_terrain_create(TERRAIN_MINE,-1);
		c->AI(); cnc_terrain_ai(r);
		c->IsCrumbling = 1; cnc_terrain_set_is_crumbling(r,1);
		c->Set_Rate(5); cnc_terrain_set_rate(r,5);
		c->TimerStarted = 0; c->TimerDelay = 0; cnc_terrain_set_timer(r,0,0);
		CNC_Terrain_Set_BuildFrameCountReturn(3); cnc_terrain_set_build_frame_count_return(3);
		c->Set_Stage(1); cnc_terrain_set_stage(r,1);
		c->AI(); cnc_terrain_ai(r);
		CHECK_EQ("ai.active",cnc_terrain_get_is_active(r),(long)c->IsActive);
		CHECK_EQ("ai.stage",cnc_terrain_get_stage(r),(long)c->Stage);
		// Both deleted themselves in AI; do not delete again (wrapper leaks).
	}
	CheckRecords("ai");

	// --- Read/Write INI ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	CNC_Terrain_Set_IniEntry(0,TERRAIN_TREE1,"300"); cnc_terrain_set_ini_entry(0,TERRAIN_TREE1,"300");
	CNC_Terrain_Set_IniEntry(1,TERRAIN_NONE,"400"); cnc_terrain_set_ini_entry(1,TERRAIN_NONE,"400");
	{
		CCINIClass ic, ir;
		TerrainClass::Read_INI(ic);
		cnc_terrain_read_ini(cnc_terrain_ini_create());
		TerrainClass::Write_INI(ic);
		// Rust write needs its own ini handle; create+write (leaks handle intentionally tiny).
		void *rini = cnc_terrain_ini_create();
		cnc_terrain_write_ini(rini);
		// A fresh not-in-limbo object on both sides, then write again.
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		c->IsInLimbo = 0; cnc_terrain_set_is_in_limbo(r,0);
		TerrainClass::Write_INI(ic);
		cnc_terrain_write_ini(rini);
		delete c;
		cnc_terrain_destroy(r);
		cnc_terrain_ini_destroy(rini);
	}
	CheckRecords("ini");

	// --- Init + destructor ---
	ResetBoth();
	SetTypeBoth(TERRAIN_TREE1,TERRAIN_TREE1,XY_Coord(1,2),1,0,0,ARMOR_WOOD,10);
	{
		TerrainClass *c = new TerrainClass(TERRAIN_TREE1,-1);
		void *r = cnc_terrain_create(TERRAIN_TREE1,-1);
		c->IsInLimbo = 0; cnc_terrain_set_is_in_limbo(r,0);
		c->Coord = XY_Coord(256,512); cnc_terrain_set_coord(r,XY_Coord(256,512));
		delete c;
		cnc_terrain_destroy(r);
		TerrainClass::Init();
		cnc_terrain_init();
	}
	CheckRecords("init");

	printf("terrain_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
