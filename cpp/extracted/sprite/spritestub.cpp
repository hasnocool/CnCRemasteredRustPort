// The two `GraphicBufferClass` members `SPRITE.CPP` does not define: the
// constructor that binds the destination buffer and the `Get_Buffer()` the
// interpolation writes through. `Scale_Rotate` itself is the module and stays
// in `sprite.cpp`.
#include "spritestub.h"

GraphicBufferClass::GraphicBufferClass(int w, int h, unsigned char * data) :
	Width(w), Height(h), Data(data)
{
}

unsigned char * GraphicBufferClass::Get_Buffer(void)
{
	return Data;
}
