// The C++ side's recorder TU for the `ipxconn_td` extraction.
//
// `TcpipManagerClass`'s two reached members are inline in `ipxconnstub.h` and
// call the stub ABI, whose bodies are the Rust crate's. The global `Winsock`
// object itself still needs a definition in the harness's link, which is what
// this file supplies. Nothing here is translated.
#include "ipxconnstub.h"

TcpipManagerClass Winsock;
