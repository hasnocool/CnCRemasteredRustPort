// The C++ side's recorder TU for the `ipxgconn_td` extraction.
//
// `TcpipManagerClass`'s two reached members are inline in `ipxgconnstub.h` and
// call the stub ABI, whose bodies are the Rust crate's. The global `Winsock`
// object itself still needs a definition in the harness's link, which is what
// this file supplies. Nothing here is translated.
#include "ipxgconnstub.h"

TcpipManagerClass Winsock;
