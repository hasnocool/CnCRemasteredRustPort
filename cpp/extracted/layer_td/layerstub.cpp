// The out-of-unit members the shipped `LAYER.H` declares and this unit does not
// define.
//
// `LayerClass` is polymorphic: `Init` and `One_Time` are inline in the header,
// but `Load`, `Save`, `Code_Pointers` and `Decode_Pointers` are declared there
// and defined in `TIBERIANDAWN/IOOBJ.CPP:1715,1759,1805,1834`. `Load` is the
// class's key function, so constructing a `LayerClass` in the differential
// harness needs these definitions in the closure. They are the save-game file
// and pointer-coding members, not `LAYER.CPP`'s sorting arithmetic, and the
// harness never calls them:
//
//   * `Load`/`Save` are `FileClass` exchanges of the whole object-model state;
//     the file format is not migrated and the harness has no save file.
//   * `Code_Pointers`/`Decode_Pointers` rewrite the elements' addresses for a
//     save file; the stub vector's elements are harness-owned objects that are
//     never serialised.
//
// They are spelled as no-ops so the vtable links; the return values are the
// shipped "nothing was read" failure shape.
#include "layer.h"

bool LayerClass::Load(FileClass & file)
{
	(void)file;
	return(false);
}

bool LayerClass::Save(FileClass & file)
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
