// The out-of-unit members the shipped `LAYER.H` declares and `LAYER.CPP` does
// not define.
//
// `LayerClass` is polymorphic: `Init` and `One_Time` are inline in the header
// (`LAYER.H:51-52`), but `Load`, `Save`, `Code_Pointers` and `Decode_Pointers`
// are declared there and defined in `REDALERT/IOOBJ.CPP:390,432,472,500`.
// `Code_Pointers` is the first non-inline virtual, so it is the class's key
// function: constructing a `LayerClass` in the differential harness needs
// these definitions. They are the save-game file and pointer-coding members,
// not `LAYER.CPP`'s sorting arithmetic, and the harness never calls them:
//
//   * `Load`/`Save` exchange the whole object-model state through `Straw` and
//     `Pipe`; the file format is not migrated and the harness has no save file.
//   * `Code_Pointers`/`Decode_Pointers` rewrite the elements' addresses for a
//     save file; the stub vector's elements are harness-owned objects that are
//     never serialised.
//
// They are spelled as no-ops so the vtable links; the return values are the
// shipped "nothing was read" failure shape.
#include "layer.h"

bool LayerClass::Load(Straw & file)
{
	(void)file;
	return(false);
}

bool LayerClass::Save(Pipe & file) const
{
	(void)file;
	return(false);
}

void LayerClass::Code_Pointers(void)
{
}

void LayerClass::Decode_Pointers(void)
{
}
