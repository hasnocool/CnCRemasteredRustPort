// The Windows surface the `bmp8` pre-pass stands in for.
//
// `REDALERT/BMP8.CPP` is an 8-bit BMP loader: it reads the file header, the
// info header, the colour table and the pixel bytes, builds a `LOGPALETTE` from
// the colour table, and hands the lot to `CreateDIBitmap`. The reading and the
// palette transform are the module; everything after `GetDC` is the Windows GDI.
//
// This stub spells that GDI surface over stdio and a recorder, the same way
// `mixfilestub.h` spells the archive reader's file object over POSIX. The
// recorder is what makes the module's own output observable, and therefore
// differentially comparable:
//
//   * `ReadFile` records every read's byte count and its bytes -- which is the
//     whole parse, in order: the 14-byte file header, the 40-byte info header,
//     the colour table, then the pixels;
//   * `CreatePalette` records the 256 `PALETTEENTRY` triples the module built
//     from the colour table -- which is where the shipped module assigns
//     `RGBQUAD`'s first byte (whose field is `rgbBlue`) to `peRed`;
//   * `CreateDIBitmap` records the `BITMAPINFOHEADER` it was handed.
//
// Both halves of the differential harness compile the same extraction, so what
// is compared is `BMP8::Init`'s own logic: the reads, the palette, and the DIB
// header it built. The GDI calls that would have painted a window are recorded
// rather than executed, and that is the only trimming here.
#ifndef BMP8STUB_H
#define BMP8STUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* ------------------------------------------------------------------ */
/* The Win32 spellings the module's header and body use.                */
/* ------------------------------------------------------------------ */

typedef uint8_t  BYTE;
typedef uint16_t WORD;
typedef uint32_t DWORD;
typedef int32_t  LONG;
typedef int      BOOL;
typedef int32_t  cnc_long;
typedef void *   HANDLE;
typedef void *   HDC;
typedef void *   HPALETTE;
typedef void *   HWND;
typedef void *   HBITMAP;
typedef HANDLE   HGLOBAL;
typedef DWORD    UINT;
typedef void *   LPVOID;
typedef void *   LPOVERLAPPED;
typedef void *   LPSECURITY_ATTRIBUTES;


#define TRUE  1
#define FALSE 0
#define NULL_HANDLE ((HANDLE)0)

#define GENERIC_READ            0x80000000L
#define FILE_SHARE_READ         0x00000001L
#define OPEN_EXISTING           3
#define FILE_ATTRIBUTE_READONLY 0x00000001L

#define DIB_RGB_COLORS  0
#define CBM_INIT        0x0004L
#define GDI_ERROR       ((UINT)-1)

/* `GHND` is `GMEM_MOVEABLE | GMEM_ZEROINIT`, so the memory the stub hands back
** is zeroed. */
#define GHND 0x0042

// The Win32 headers pack these three to one byte. Unpacked, `BITMAPFILEHEADER`
// is 16 wide rather than 14, `bfOffBits` lands at the wrong offset, and every
// field the module reads out of the info header is somewhere else.
#if defined(_MSC_VER) || defined(__clang__) || defined(__GNUC__)
#pragma pack(push, 1)
#endif

typedef struct { BYTE rgbBlue, rgbGreen, rgbRed, rgbReserved; } RGBQUAD;

typedef struct {
	DWORD biSize;
	LONG  biWidth;
	LONG  biHeight;
	WORD  biPlanes;
	WORD  biBitCount;
	DWORD biCompression;
	DWORD biSizeImage;
	LONG  biXPelsPerMeter;
	LONG  biYPelsPerMeter;
	DWORD biClrUsed;
	DWORD biClrImportant;
} BITMAPINFOHEADER, *LPBITMAPINFOHEADER;

typedef struct {
	WORD  bfType;
	DWORD bfSize;
	WORD  bfReserved1;
	WORD  bfReserved2;
	DWORD bfOffBits;
} BITMAPFILEHEADER, *LPBITMAPFILEHEADER;

typedef struct {
	BITMAPINFOHEADER bmiHeader;
	RGBQUAD          bmiColors[1];
} BITMAPINFO, *LPBITMAPINFO_STRUCT;

/* The two GDI types `BMP8::Init` declares as locals and never uses. */
typedef struct { int dummy; } RECT;
typedef struct { HDC hdc; int fErase; RECT rcPaint; BOOL fRestore; BOOL fIncUpdate;
                 BYTE rgbReserved[32]; } PAINTSTRUCT;

typedef struct { BYTE peRed, peGreen, peBlue, peFlags; } PALETTEENTRY;
typedef struct {
	WORD           palVersion;
	WORD           palNumEntries;
	PALETTEENTRY   palPalEntry[1];
} LOGPALETTE, *LPLOGPALETTE_STRUCT;
typedef LOGPALETTE * LPLOGPALETTE;
typedef BITMAPINFO  * LPBITMAPINFO;

#if defined(_MSC_VER) || defined(__clang__) || defined(__GNUC__)
#pragma pack(pop)
#endif

/* ------------------------------------------------------------------ */
/* The recorder.                                                       */
/* ------------------------------------------------------------------ */

#define BMP8_MAX_READS  8
#define BMP8_MAX_BYTES  65536

struct Bmp8Read {
	DWORD count;      ///< What `ReadFile` reported as read.
	DWORD requested;  ///< What the module asked for.
	BYTE  bytes[BMP8_MAX_BYTES];
};

struct Bmp8Recorder {
	Bmp8Read reads[BMP8_MAX_READS];
	int      read_count;
	// The palette `CreatePalette` was handed.
	WORD     pal_version;
	WORD     pal_entries;
	PALETTEENTRY pal[256];
	// The `BITMAPINFOHEADER` `CreateDIBitmap` was handed.
	BITMAPINFOHEADER dib_header;
	int      dib_valid;
};

extern Bmp8Recorder bmp8_recorder;
extern int bmp8_recorder_inited;
/// Clear the recorder and re-arm it, so the next load's record is its own.
void bmp8_reset_recorder(void);

/* ------------------------------------------------------------------ */
/* The file layer, over stdio.                                          */
/* ------------------------------------------------------------------ */

typedef FILE * BMP8_FILE;

static inline BMP8_FILE bmp8_fopen(const char * path)
{
	// The recorder is armed by the first file call the module makes, so both
	// halves begin recording at the same point in the same sequence without the
	// harness having to reach into the stub.
	bmp8_recorder_inited = 1;
	return fopen(path, "rb");
}

/// `CreateFileA` for the read only: the module tests the result against null
/// and reads from it, which is the whole of what it does with the handle.
static inline HANDLE CreateFile(
	const char * name,
	DWORD /*access*/,
	DWORD /*share*/,
	LPSECURITY_ATTRIBUTES /*sa*/,
	DWORD /*creation*/,
	DWORD /*flags*/,
	HANDLE /*template*/)
{
	return bmp8_fopen(name);
}

/// `ReadFile`: record the request, the bytes and the count reported read. The
/// count is what `fread` returns, which is the shipped `ReadFile`'s answer.
static inline BOOL ReadFile(HANDLE hFile, LPVOID buffer, DWORD bytes,
                            DWORD * read, LPOVERLAPPED)
{
	if (hFile == NULL_HANDLE || buffer == NULL || bytes == 0) return FALSE;
	size_t got = fread(buffer, 1, (size_t)bytes, (FILE *)hFile);
	if (read) *read = (DWORD)got;
	if (bmp8_recorder_inited && bmp8_recorder.read_count < BMP8_MAX_READS) {
		Bmp8Read & r = bmp8_recorder.reads[bmp8_recorder.read_count++];
		r.requested = bytes;
		r.count = (DWORD)got;
		size_t take = got < BMP8_MAX_BYTES ? got : BMP8_MAX_BYTES;
		memcpy(r.bytes, buffer, take);
	}
	return TRUE;
}

static inline BOOL CloseHandle(HANDLE hFile)
{
	if (hFile == NULL_HANDLE) return FALSE;
	fclose((FILE *)hFile);
	return TRUE;
}

static inline BOOL DeleteObject(HANDLE) { return TRUE; }

/* ------------------------------------------------------------------ */
/* The global memory layer, over malloc.                                */
/* ------------------------------------------------------------------ */

static inline HGLOBAL GlobalAlloc(UINT, size_t bytes) { return malloc(bytes); }
static inline LPVOID GlobalLock(HGLOBAL h) { return h; }
static inline BOOL   GlobalUnlock(HGLOBAL) { return TRUE; }

/* ------------------------------------------------------------------ */
/* The GDI layer, recorded rather than executed.                        */
/* ------------------------------------------------------------------ */

static inline HDC    GetDC(HWND) { return (HDC)1; }
static inline int    ReleaseDC(HWND, HDC) { return 1; }
static inline HPALETTE SelectPalette(HDC, HPALETTE, BOOL) { return (HPALETTE)1; }
static inline UINT   RealizePalette(HDC) { return 1; }

/// `CreatePalette`: record the 256 entries it was handed.
static inline HPALETTE CreatePalette(LPLOGPALETTE log)
{
	LPLOGPALETTE_STRUCT l = (LPLOGPALETTE_STRUCT)log;
	bmp8_recorder.pal_version = l ? l->palVersion : 0;
	bmp8_recorder.pal_entries = l ? l->palNumEntries : 0;
	if (l) {
		for (int i = 0; i < 256; i++) bmp8_recorder.pal[i] = l->palPalEntry[i];
	}
	return (HPALETTE)1;
}

/// `CreateDIBitmap`: record the info header it was handed.
static inline HBITMAP CreateDIBitmap(HDC, BITMAPINFOHEADER const * header, DWORD,
                                     void const *, LPBITMAPINFO, UINT)
{
	if (header) {
		bmp8_recorder.dib_header = *header;
		bmp8_recorder.dib_valid = 1;
	}
	return (HBITMAP)1;
}

#endif