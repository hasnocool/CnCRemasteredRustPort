// Differential harness: the shipped `IOMAP.CPP` against the Rust
// translation of the same shipped source.
//
// The C++ side is `TIBERIANDAWN/IOMAP.CPP` compiled over `iomapstub.h` --
// the occupier/target recorders, theater Init recorders and the
// Alloc/Free/Init_Cells recorders in `iomapstub.cpp`. The Rust side is
// `cnc_iomap_td` generated from the same source, driven through the
// `cnc_iomap_td_*` ABI over its global `Map`. Pointer fields are compared
// by target identity (a live object's TargetValue, or the coded
// numeric value after Code_Pointers), never by raw address.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/iomap_td \
//     -isystem cpp/win32shim cpp/harness/iomap_td_diff.cpp \
//     cpp/extracted/iomap_td/iomap.cpp cpp/extracted/iomap_td/iomapstub.cpp \
//     rust/target/release/libcnc_iomap_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_iomap_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>

#define protected public
#define private public
#include "iomap.h"
#undef protected
#undef private

extern "C" {
void stub_iomap_td_reset(void);
int stub_iomap_td_snapshot(long long * out, int len);
ObjectClass * stub_iomap_td_object(int index);
TriggerClass * stub_iomap_td_trigger(int index);
}

extern "C" {
void cnc_iomap_td_stub_reset(void);
int cnc_iomap_td_stub_snapshot(long long * out, int len);
ObjectClass * cnc_iomap_td_object(int index);
TriggerClass * cnc_iomap_td_trigger(int index);
void cnc_iomap_td_reset_global(void);
void cnc_iomap_td_alloc_cells(void);
void cnc_iomap_td_free_cells(void);
void cnc_iomap_td_init_cells(void);
int cnc_iomap_td_mouse_load(FileClass * file);
int cnc_iomap_td_mouse_save(FileClass * file);
void cnc_iomap_td_display_code_pointers(void);
void cnc_iomap_td_display_decode_pointers(void);
void cnc_iomap_td_map_code_pointers(void);
void cnc_iomap_td_map_decode_pointers(void);
void cnc_iomap_td_cell_code_pointers(short cell);
void cnc_iomap_td_cell_decode_pointers(short cell);
int cnc_iomap_td_cell_should_save(short cell);
int cnc_iomap_td_cell_load(short cell, FileClass * file);
int cnc_iomap_td_cell_save(short cell, FileClass * file);
void cnc_iomap_td_set_theater(int value);
void cnc_iomap_td_set_map_field(int field, long long value);
void cnc_iomap_td_set_cursor_size(short const * values, int len);
void cnc_iomap_td_clear_cursor_size(void);
void cnc_iomap_td_cursor_size_to_save(void);
int cnc_iomap_td_cursor_values(short * out, int len);
ObjectClass * cnc_iomap_td_new_object(void);
void cnc_iomap_td_object_set(ObjectClass * obj, int field, long long value);
long long cnc_iomap_td_object_get(ObjectClass * obj, int field);
void cnc_iomap_td_cell_set(short cell, int field, long long value);
void cnc_iomap_td_cell_set_overlapper(short cell, int index, ObjectClass * obj);
int cnc_iomap_td_cell_snapshot(short cell, long long * out, int len);
int cnc_iomap_td_map_snapshot(long long * out, int len);
FileClass * cnc_iomap_td_new_file(void);
int cnc_iomap_td_file_len(FileClass * file);
int cnc_iomap_td_file_bytes(FileClass * file, unsigned char * out, int len);
void cnc_iomap_td_file_load(FileClass * file, unsigned char const * data, int len);
int cnc_iomap_td_file_pos(FileClass * file);
int cnc_iomap_td_mouse_size(void);
int cnc_iomap_td_cell_size(void);
TriggerClass * cnc_iomap_td_new_trigger(void);
void cnc_iomap_td_trigger_set(TriggerClass * trig, long long value);
void cnc_iomap_td_set_cell_trigger(short cell, TriggerClass * trig);
}

static int Checks = 0;
static int Failures = 0;
static char const *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		printf("FAIL [%s] %s: cpp=%lld rust=%lld\n", CurrentStep, field, cpp_value, rust_value);
	}
}

static void CheckStub(void)
{
	long long a[33], b[33];
	stub_iomap_td_snapshot(a, 33);
	cnc_iomap_td_stub_snapshot(b, 33);
	for (int i = 0; i < 33; i++) {
		char name[32];
		snprintf(name, sizeof(name), "stub[%d]", i);
		Check(name, a[i], b[i]);
	}
}

static long long Identity(ObjectClass * o)
{
	if (!o) return -1;
	if ((uintptr_t)o < 65536) return (long long)(uintptr_t)o;
	return o->TargetValue;
}

static long long TriggerIdentity(TriggerClass * t)
{
	if (!t) return -1;
	if ((uintptr_t)t < 65536) return (long long)(uintptr_t)t;
	return t->TargetValue;
}

static void CppCellSnapshot(short cell, long long * out)
{
	CellClass & c = Map[cell];
	memset(out, 0, 16 * sizeof(long long));
	out[0] = c.Smudge;
	out[1] = c.TType;
	out[2] = c.Overlay;
	out[3] = c.IsMapped;
	out[4] = c.IsVisible;
	out[5] = c.IsTrigger;
	out[6] = c.IsMappedByPlayerMask;
	out[7] = c.IsVisibleByPlayerMask;
	out[8] = c.Flag.Composite;
	out[9] = Identity(c.OccupierPtr);
	out[10] = Identity(c.Overlapper[0]);
	out[11] = Identity(c.Overlapper[1]);
	out[12] = Identity(c.Overlapper[2]);
	out[13] = c.CTFFlag ? 1 : -1;
	out[14] = c.FlagDestroyCount;
	out[15] = TriggerIdentity(CellTriggers[cell]);
}

static void CheckCell(short cell)
{
	long long a[16], b[16];
	CppCellSnapshot(cell, a);
	cnc_iomap_td_cell_snapshot(cell, b, 16);
	for (int i = 0; i < 16; i++) {
		char name[40];
		snprintf(name, sizeof(name), "cell%d[%d]", (int)cell, i);
		Check(name, a[i], b[i]);
	}
}

static void CheckMap(void)
{
	long long a[8], b[8];
	memset(a, 0, sizeof(a));
	a[0] = Map.Theater;
	a[1] = Identity(Map.PendingObjectPtr);
	a[2] = Map.CursorSize ? 1 : -1;
	a[3] = Map.CursorShapeSave[0];
	a[4] = Map.CursorShapeSave[1];
	a[5] = Map.CursorShapeSave[2];
	a[6] = Map.CursorShapeSave[3];
	a[7] = Map.CursorShapeSave[255];
	cnc_iomap_td_map_snapshot(b, 8);
	for (int i = 0; i < 8; i++) {
		char name[32];
		snprintf(name, sizeof(name), "map[%d]", i);
		Check(name, a[i], b[i]);
	}
}

static void ResetAll(void)
{
	stub_iomap_td_reset();
	Map.Free_Cells();
	stub_iomap_td_reset();
	Map.PendingObjectPtr = 0;
	Map.CursorSize = 0;
	Map.Theater = THEATER_NONE;
	memset(Map.CursorShapeSave, 0, sizeof(Map.CursorShapeSave));
	memset(CellTriggers, 0, MAP_CELL_TOTAL * sizeof(TriggerClass *));
	LastTheater = THEATER_NONE;
	for (int i = 0; i < 64; i++) {
		ObjectClass * o = stub_iomap_td_object(i);
		o->IsActive = false; o->TargetValue = 0; o->Id = 0;
		TriggerClass * tr = stub_iomap_td_trigger(i);
		tr->TargetValue = 0;
	}
	cnc_iomap_td_reset_global();
}

static void SetupAlloc(void)
{
	Map.Alloc_Cells();
	Map.Init_Cells();
	stub_iomap_td_reset();
	cnc_iomap_td_alloc_cells();
	cnc_iomap_td_init_cells();
	cnc_iomap_td_stub_reset();
}

static ObjectClass * NewObjBoth(long long target, int active, int id, ObjectClass ** rout)
{
	ObjectClass * o = new ObjectClass();
	o->TargetValue = target;
	o->IsActive = active != 0;
	o->Id = id;
	ObjectClass * r = cnc_iomap_td_new_object();
	cnc_iomap_td_object_set(r, 1, target);
	cnc_iomap_td_object_set(r, 0, active);
	cnc_iomap_td_object_set(r, 2, id);
	*rout = r;
	return o;
}

int main(void)
{
	setbuf(stdout, NULL);
	CurrentStep = "sizes";
	Check("mouse_size", (long long)sizeof(MouseClass), cnc_iomap_td_mouse_size());
	Check("cell_size", (long long)sizeof(CellClass), cnc_iomap_td_cell_size());

	// --- Cell Should_Save / Save / Load -----------------------------------
	CurrentStep = "cell_save_load";
	ResetAll();
	SetupAlloc();
	{
		Check("identity_should_save", Map[(CELL)0].Should_Save() ? 1 : 0, cnc_iomap_td_cell_should_save(0));
		Map[(CELL)5].Smudge = (SmudgeType)1;
		cnc_iomap_td_cell_set(5, 0, 1);
		Check("dirty_should_save", Map[(CELL)5].Should_Save() ? 1 : 0, cnc_iomap_td_cell_should_save(5));
		FileClass file;
		FileClass * rfile = cnc_iomap_td_new_file();
		Check("cell_save_ret", Map[(CELL)5].Save(file) ? 1 : 0, cnc_iomap_td_cell_save(5, rfile));
		Check("cell_file_len", file.Length, cnc_iomap_td_file_len(rfile));
		FileClass load;
		memcpy(load.Buffer, file.Buffer, file.Length);
		load.Length = file.Length; load.Pos = 0;
		FileClass * rload = cnc_iomap_td_new_file();
		static unsigned char rbytes[65536];
		cnc_iomap_td_file_bytes(rfile, rbytes, (int)file.Length);
		cnc_iomap_td_file_load(rload, rbytes, (int)file.Length);
		Check("cell_load_ret", Map[(CELL)9].Load(load) ? 1 : 0, cnc_iomap_td_cell_load(9, rload));
		CheckCell(9);
		CheckCell(5);
	}

	// --- Cell Code/Decode_Pointers -----------------------------------------
	CurrentStep = "cell_code_decode";
	ResetAll();
	SetupAlloc();
	{
		ObjectClass * r_occ;
		ObjectClass * occ = NewObjBoth(1001, 1, 901, &r_occ);
		ObjectClass * r_ov0;
		ObjectClass * ov0 = NewObjBoth(1002, 1, 902, &r_ov0);
		ObjectClass * r_ov1;
		ObjectClass * ov1 = NewObjBoth(1003, 0, 903, &r_ov1);
		ObjectClass * r_ov2;
		ObjectClass * ov2 = NewObjBoth(1004, 1, 904, &r_ov2);
		TriggerClass * r_trig = cnc_iomap_td_new_trigger();
		cnc_iomap_td_trigger_set(r_trig, 7777);
		TriggerClass * trig = new TriggerClass();
		trig->TargetValue = 7777;
		CellClass & c = Map[(CELL)20];
		c.OccupierPtr = occ;
		c.Overlapper[0] = ov0;
		c.Overlapper[1] = ov1;
		c.Overlapper[2] = ov2;
		c.CTFFlag = (AnimClass *)(uintptr_t)0x1234;
		c.IsTrigger = 1;
		CellTriggers[20] = trig;
		cnc_iomap_td_cell_set(20, 9, (long long)(uintptr_t)r_occ);
		cnc_iomap_td_cell_set_overlapper(20, 0, r_ov0);
		cnc_iomap_td_cell_set_overlapper(20, 1, r_ov1);
		cnc_iomap_td_cell_set_overlapper(20, 2, r_ov2);
		cnc_iomap_td_cell_set(20, 10, 0x1234);
		cnc_iomap_td_cell_set(20, 5, 1);
		cnc_iomap_td_set_cell_trigger(20, r_trig);
		CheckCell(20);
		c.Code_Pointers();
		cnc_iomap_td_cell_code_pointers(20);
		CheckCell(20);
		CheckStub();
		// Seed the As_Object/As_Trigger table entries the decode returns.
		stub_iomap_td_object(1001)->TargetValue = 1001; stub_iomap_td_object(1001)->Id = 951;
		stub_iomap_td_object(1002)->TargetValue = 1002; stub_iomap_td_object(1002)->Id = 952;
		stub_iomap_td_object(1004)->TargetValue = 1004; stub_iomap_td_object(1004)->Id = 954;
		stub_iomap_td_trigger(7777)->TargetValue = 7777;
		ObjectClass * ro;
		ro = cnc_iomap_td_object(1001); cnc_iomap_td_object_set(ro, 1, 1001); cnc_iomap_td_object_set(ro, 2, 951);
		ro = cnc_iomap_td_object(1002); cnc_iomap_td_object_set(ro, 1, 1002); cnc_iomap_td_object_set(ro, 2, 952);
		ro = cnc_iomap_td_object(1004); cnc_iomap_td_object_set(ro, 1, 1004); cnc_iomap_td_object_set(ro, 2, 954);
		TriggerClass * rt = cnc_iomap_td_trigger(7777);
		cnc_iomap_td_trigger_set(rt, 7777);
		c.Decode_Pointers();
		cnc_iomap_td_cell_decode_pointers(20);
		CheckCell(20);
		CheckStub();
	}

	// --- Mouse Save/Load roundtrip --------------------------------------------
	CurrentStep = "mouse_save_load";
	ResetAll();
	SetupAlloc();
	FileClass * saved_file = 0;
	FileClass * saved_rfile = 0;
	{
		Map.Theater = THEATER_WINTER;
		cnc_iomap_td_set_theater(THEATER_WINTER);
		Map[(CELL)10].Smudge = (SmudgeType)1;
		Map[(CELL)100].Smudge = (SmudgeType)2;
		Map[(CELL)4000].IsMapped = 1;
		cnc_iomap_td_cell_set(10, 0, 1);
		cnc_iomap_td_cell_set(100, 0, 2);
		cnc_iomap_td_cell_set(4000, 3, 1);
		saved_file = new FileClass();
		saved_rfile = cnc_iomap_td_new_file();
		Check("mouse_save_ret", Map.Save(*saved_file) ? 1 : 0, cnc_iomap_td_mouse_save(saved_rfile));
		Check("mouse_file_len", saved_file->Length, cnc_iomap_td_file_len(saved_rfile));
		{
			static unsigned char buf_b[65536];
			cnc_iomap_td_file_bytes(saved_rfile, buf_b, (int)saved_file->Length);
			long long ca = 0, cb = 0, ta = 0, tb = 0;
			int mouse_bytes = (int)sizeof(MouseClass);
			int head = 1 + mouse_bytes + 4;
			size_t arr_off = offsetof(MouseClass, Array);
			size_t cur_off = offsetof(MouseClass, CursorSize);
			for (int i = 0; i < saved_file->Length; i++) {
				long long x = saved_file->Buffer[i], y = buf_b[i];
				// Mask the Array.Data and CursorSize pointer bytes.
				if (i >= 1 + (int)arr_off && i < 1 + (int)arr_off + 8) continue;
				if (i >= 1 + (int)cur_off && i < 1 + (int)cur_off + 8) continue;
				ca = ca * 31 + x; cb = cb * 31 + y;
				if (i >= head) { ta = ta * 31 + x; tb = tb * 31 + y; }
			}
			Check("mouse_file_checksum_masked", ca, cb);
			Check("mouse_file_tail_checksum", ta, tb);
			Check("theater_byte", saved_file->Buffer[0], buf_b[0]);
		}
		CheckMap();
	}
	CurrentStep = "mouse_load";
	{
		stub_iomap_td_reset();
		cnc_iomap_td_stub_reset();
		FileClass file;
		memcpy(file.Buffer, saved_file->Buffer, saved_file->Length);
		file.Length = saved_file->Length; file.Pos = 0;
		FileClass * rfile = cnc_iomap_td_new_file();
		static unsigned char rbuf[65536];
		cnc_iomap_td_file_bytes(saved_rfile, rbuf, (int)saved_file->Length);
		cnc_iomap_td_file_load(rfile, rbuf, (int)saved_file->Length);
		Check("mouse_load_ret", Map.Load(file) ? 1 : 0, cnc_iomap_td_mouse_load(rfile));
		Check("mouse_load_pos", file.Pos, cnc_iomap_td_file_pos(rfile));
		CheckStub();
		CheckMap();
		CELL samples[] = {0, 10, 100, 4000};
		for (unsigned i = 0; i < 4; i++) CheckCell(samples[i]);
	}
	CurrentStep = "mouse_load_truncated";
	{
		FileClass empty;
		empty.Length = 0; empty.Pos = 0;
		FileClass * rempty = cnc_iomap_td_new_file();
		cnc_iomap_td_file_load(rempty, (unsigned char const *)"", 0);
		Check("load_empty", Map.Load(empty) ? 1 : 0, cnc_iomap_td_mouse_load(rempty));
		CheckStub();
		static unsigned char one[1] = {THEATER_TEMPERATE};
		FileClass one_file;
		one_file.Buffer[0] = THEATER_TEMPERATE; one_file.Length = 1; one_file.Pos = 0;
		FileClass * rone = cnc_iomap_td_new_file();
		cnc_iomap_td_file_load(rone, one, 1);
		Check("load_theater_only", Map.Load(one_file) ? 1 : 0, cnc_iomap_td_mouse_load(rone));
		CheckStub();
	}

	// --- Display Code/Decode_Pointers ------------------------------------------
	CurrentStep = "display_code_decode";
	ResetAll();
	SetupAlloc();
	{
		ObjectClass * r_pend;
		ObjectClass * pend = NewObjBoth(2001, 1, 961, &r_pend);
		Map.PendingObjectPtr = pend;
		cnc_iomap_td_set_map_field(0, (long long)(uintptr_t)r_pend);
		static short cursor_vals[5] = {5, 6, 7, REFRESH_EOL, 9};
		Map.CursorSize = cursor_vals;
		cnc_iomap_td_set_cursor_size(cursor_vals, 5);
		ObjectClass * r_occ;
		ObjectClass * occ = NewObjBoth(2002, 1, 962, &r_occ);
		Map[(CELL)30].OccupierPtr = occ;
		cnc_iomap_td_cell_set(30, 9, (long long)(uintptr_t)r_occ);
		Map.Code_Pointers();
		cnc_iomap_td_display_code_pointers();
		CheckMap();
		CheckCell(30);
		CheckCell(0);
		CheckStub();
		stub_iomap_td_object(2001)->TargetValue = 2001; stub_iomap_td_object(2001)->Id = 971;
		stub_iomap_td_object(2002)->TargetValue = 2002; stub_iomap_td_object(2002)->Id = 972;
		ObjectClass * ro;
		ro = cnc_iomap_td_object(2001); cnc_iomap_td_object_set(ro, 1, 2001); cnc_iomap_td_object_set(ro, 2, 971);
		ro = cnc_iomap_td_object(2002); cnc_iomap_td_object_set(ro, 1, 2002); cnc_iomap_td_object_set(ro, 2, 972);
		Map.Decode_Pointers();
		cnc_iomap_td_display_decode_pointers();
		CheckMap();
		CheckCell(30);
		CheckStub();
		short ca[8], cb[8];
		for (int i = 0; i < 8; i++) ca[i] = Map.CursorSize ? Map.CursorSize[i] : -999;
		cnc_iomap_td_cursor_values(cb, 8);
		for (int i = 0; i < 8; i++) Check("cursor_after_decode", ca[i], cb[i]);
		Map.PendingObjectPtr = pend;
		cnc_iomap_td_set_map_field(0, (long long)(uintptr_t)r_pend);
		Map[(CELL)30].OccupierPtr = occ;
		cnc_iomap_td_cell_set(30, 9, (long long)(uintptr_t)r_occ);
		Map.CursorSize = Map.CursorShapeSave;
		cnc_iomap_td_cursor_size_to_save();
		Map.Code_Pointers();
		cnc_iomap_td_display_code_pointers();
		CheckMap();
		Map.PendingObjectPtr = pend;
		cnc_iomap_td_set_map_field(0, (long long)(uintptr_t)r_pend);
		Map[(CELL)30].OccupierPtr = occ;
		cnc_iomap_td_cell_set(30, 9, (long long)(uintptr_t)r_occ);
		Map.CursorSize = 0;
		cnc_iomap_td_clear_cursor_size();
		Map.Code_Pointers();
		cnc_iomap_td_display_code_pointers();
		CheckMap();
	}

	// --- Map Code/Decode_Pointers ------------------------------------------------
	CurrentStep = "map_code_decode";
	ResetAll();
	SetupAlloc();
	{
		ObjectClass * r_occ;
		ObjectClass * occ = NewObjBoth(3001, 1, 981, &r_occ);
		Map[(CELL)40].OccupierPtr = occ;
		cnc_iomap_td_cell_set(40, 9, (long long)(uintptr_t)r_occ);
		Map.Code_Pointers();
		cnc_iomap_td_map_code_pointers();
		CheckCell(40);
		CheckCell(41);
		stub_iomap_td_object(3001)->TargetValue = 3001; stub_iomap_td_object(3001)->Id = 991;
		ObjectClass * ro = cnc_iomap_td_object(3001);
		cnc_iomap_td_object_set(ro, 1, 3001); cnc_iomap_td_object_set(ro, 2, 991);
		Map.Decode_Pointers();
		cnc_iomap_td_map_decode_pointers();
		CheckCell(40);
		CheckStub();
	}

	printf("iomap_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
