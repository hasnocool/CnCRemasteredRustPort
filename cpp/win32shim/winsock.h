// Win32 shim: <winsock.h>
//
// Not provided. FIELD.CPP's closure includes it for the game-spy/netcode
// modules, which call the sockets API directly and therefore cannot be
// migrated by translation alone. Providing a parseable stub would produce Rust
// that fails to link, which is worse than a clear failure here.
