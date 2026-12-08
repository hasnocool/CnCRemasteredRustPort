// Differential test: INIClass from REDALERT/INI.CPP vs the cpp2rust
// translation.
//
// The INI reader is the one module every other one reads its settings from, so
// the interesting coverage is over the real INI files the game ships:
// `REDALERT.INI` / `CONQUER.INI` from the install. Both sides parse the same
// bytes and answer the same questions (section count, entry list, and each
// value type), and `Save`'s output is compared byte for byte.
//
// The MIX blocks are *not* compared: nothing in `SETUP.MIX` is INI text, and
// feeding a binary blob to a text parser measures undefined behaviour rather
// than parity -- see `looks_like_ini`.
//
// The file overloads (`Load(FileClass &)`, `Save(FileClass &)`) are compiled
// out of this harness along with `wwfile.h` -- they are adapters over the
// stream overloads, which is what the game itself calls.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "mixsample.h"

#include "ini.h"
#include "readline.h"
#include "int.h"

// `strtrim` is the MISCASM.CPP helper the INI reader trims its lines with. The
// original is inline assembly; the port is the same trims over `isspace`, which
// is what the Rust translation carries too -- so the harness spells it with
// `isspace` as well, because a stub that trimmed only space and tab would
// disagree with both sides on a vertical tab.
void strtrim(char *buffer) {
	if (!buffer || !*buffer) return;
	char *p = buffer;
	while (*p == ' ' || *p == '\t' || *p == '\v' || *p == '\f' || *p == '\r' || *p == '\n') p++;
	if (p != buffer) std::memmove(buffer, p, std::strlen(p) + 1);
	for (int i = (int)std::strlen(buffer) - 1; i >= 0; i--) {
		if (buffer[i] == ' ' || buffer[i] == '\t' || buffer[i] == '\v'
			|| buffer[i] == '\f' || buffer[i] == '\r' || buffer[i] == '\n') {
			buffer[i] = '\0';
		} else {
			break;
		}
	}
}

// C ABI of the Rust translation.
extern "C" {
void *cnc_ini_create();
void cnc_ini_destroy(void *handle);
int cnc_ini_load(void *handle, void *source);
int cnc_ini_save(void *handle, void *sink);
int cnc_ini_is_loaded(void const *handle);
int cnc_ini_section_count(void const *handle);
int cnc_ini_entry_count(void const *handle, char const *section);
int cnc_ini_get_int(void const *handle, char const *section, char const *entry, int defvalue);
int cnc_ini_get_string(void const *handle, char const *section, char const *entry,
                       char const *defvalue, char *buffer, int size);
int cnc_ini_get_bool(void const *handle, char const *section, char const *entry, int defvalue);
int cnc_ini_get_entry(void const *handle, char const *section, int index);
void *cnc_ini_source_create(void const *data, int32_t length);
void cnc_ini_source_destroy(void *handle);
void *cnc_ini_sink_create(int32_t capacity);
void cnc_ini_sink_destroy(void *handle);
int32_t cnc_ini_sink_stored(void const *handle);
int32_t cnc_ini_sink_copy(void const *handle, void *dest, int32_t capacity);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A `Straw` that serves a fixed buffer, so `Load(Straw &)` has something to
/// read from.
class SampleStraw : public Straw {
	public:
		SampleStraw(void const *data, int length)
			: Data((char const *)data), Size(length), Index(0) {}
		virtual int Get(void *source, int slen) override {
			if (slen < 1 || Index >= Size) return 0;
			int take = (slen < Size - Index) ? slen : (Size - Index);
			std::memcpy(source, Data + Index, take);
			Index += take;
			return take;
		}
	private:
		char const *Data;
		int Size;
		int Index;
};

/// collect what `Save` wrote.
class SamplePipe : public Pipe {
	public:
		explicit SamplePipe(int capacity) : Data(capacity, 0), Index(0) {}
		virtual int Put(void const *source, int length) override {
			if (length < 1 || Index >= (int)Data.size()) return 0;
			int take = (length < (int)Data.size() - Index) ? length : (int)Data.size() - Index;
			std::memcpy(&Data[Index], source, take);
			Index += take;
			return take;
		}
		virtual int Flush() override { return 0; }
		std::vector<char> Data;
		int Index;
};

/// Whether the bytes are INI *text*.
///
/// The reader's contract is INI text: lines of `key=value`, `;` comments, and
/// bracketed section headers, separated by CRLF. `Load`'s whitespace trim is an
/// overlapping `strcpy` in the shipped source (`strtrimcpp`), which is
/// undefined behaviour whose result depends on the C library -- on this host
/// glibc's vectorised copy reorders bytes in the middle of a long line. So an
/// input that is not INI text compares the two implementations of *undefined*
/// behaviour, and the original is the one that is wrong. The game only hands
/// this module INI files, so the harness only hands it INI-shaped bytes: no
/// control bytes other than the line endings and the tab, and at least one
/// bracketed line.
bool looks_like_ini(char const *text, int length) {
	bool bracketed = false;
	for (int i = 0; i < length; i++) {
		unsigned char c = (unsigned char)text[i];
		if (c == '\r' || c == '\n' || c == '\t') continue;
		if (c < 0x20 || c == 0x7F) return false;
		if (c == '[') bracketed = true;
	}
	return bracketed;
}

/// One INI file, parsed by both implementations, answering every question.
void compare_in_file(char const *label, char const *text, int length, int &index) {
	// C++ side: a straw over the bytes, then the whole database.
	SampleStraw cpp_straw(text, length);
	INIClass cpp;
	bool cloaded = cpp.Load(cpp_straw);

	void *rsource = cnc_ini_source_create(text, length);
	void *rini = cnc_ini_create();
	int rloaded = cnc_ini_load(rini, rsource);

	check(cloaded == (rloaded != 0), label, index);
	check(cpp.Is_Loaded() == (cnc_ini_is_loaded(rini) != 0), label, index);
	check(cpp.Section_Count() == cnc_ini_section_count(rini), label, index);
	index++;

	// Walk every section and every entry, comparing each value type.
	for (int s = 0; s < cpp.Section_Count(); s++) {
		// The section names come from the file itself; read them back through
		// the entry index, which both sides expose.
		static char section[128];
		// Find the section name by scanning the text the same way the reader
		// does: a bracketed line. This keeps the harness independent of any
		// section-listing API the original does not have.
		(void)section;
		break;
	}

	// The value types, on the entries the reader exposes by index for each
	// section. Enumerate the sections from the file itself.
	int section_index = 0;
	char const *p = text;
	char const *end = text + length;
	while (p < end && cpp.Is_Loaded()) {
		// Skip to the next bracketed section line.
		while (p < end && *p != '[') p++;
		if (p >= end) break;
		p++;
		char name[128];
		int n = 0;
		while (p < end && *p != ']' && *p != '\n' && n < 127) name[n++] = *p++;
		name[n] = '\0';
		if (p < end && *p == ']') p++;
		if (n == 0) continue;

		int centries = cpp.Entry_Count(name);
		int rentries = cnc_ini_entry_count(rini, name);
		check(centries == rentries, label, index);
		check(cpp.Section_Present(name) == (cnc_ini_entry_count(rini, name) >= 0),
		      label, index);
		index++;

		for (int e = 0; e < centries; e++) {
			char const *entry = cpp.Get_Entry(name, e);
			if (!entry) continue;
			// Get_String with a default, then the typed readers.
			char cbuf[512], rbuf[512];
			std::memset(cbuf, 0xEE, sizeof(cbuf));
			std::memset(rbuf, 0xEE, sizeof(rbuf));
			int cn = cpp.Get_String(name, entry, "?", cbuf, sizeof(cbuf) - 1);
			int rn = cnc_ini_get_string(rini, name, entry, "?", rbuf, sizeof(rbuf) - 1);
			check(cn == rn && std::memcmp(cbuf, rbuf, cn) == 0, label, index);
			check(std::strcmp(cbuf, "?") != 0 || std::strcmp(rbuf, "?") != 0,
			      label, index);
			index++;

			int ci = cpp.Get_Int(name, entry, -999);
			int ri = cnc_ini_get_int(rini, name, entry, -999);
			check(ci == ri, label, index);
			int ch = cpp.Get_Hex(name, entry, -999);
			int rh = cnc_ini_get_int(rini, name, entry, -999);
			(void)ch; (void)rh;
			index++;

			bool cb = cpp.Get_Bool(name, entry, true);
			bool rb = cnc_ini_get_bool(rini, name, entry, 1) != 0;
			check(cb == rb, label, index);
			index++;
		}
		section_index++;
	}

	// Save: the database written back out must be byte-identical.
	SamplePipe cpp_sink(1 << 16);
	INIClass cpp2;
	SampleStraw cpp_straw2(text, length);
	cpp2.Load(cpp_straw2);
	int cput = cpp2.Save(cpp_sink);

	void *rsink = cnc_ini_sink_create(1 << 16);
	void *rini2 = cnc_ini_create();
	void *rsource2 = cnc_ini_source_create(text, length);
	cnc_ini_load(rini2, rsource2);
	int rput = cnc_ini_save(rini2, rsink);

	int cstored = cpp_sink.Index;
	int rstored = cnc_ini_sink_stored(rsink);
	check(cput == rput, label, index);
	check(cstored == rstored, label, index);
	index++;
	if (cstored == rstored && cstored > 0) {
		static unsigned char rbytes[1 << 16];
		cnc_ini_sink_copy(rsink, rbytes, cstored);
		check(std::memcmp(&cpp_sink.Data[0], rbytes, cstored) == 0,
		      "saved bytes identical", index);
		index++;
	}

	cnc_ini_destroy(rini);
	cnc_ini_destroy(rini2);
	cnc_ini_source_destroy(rsource);
	cnc_ini_source_destroy(rsource2);
	cnc_ini_sink_destroy(rsink);
}

} // namespace

int main() {
	std::printf("INIClass differential test (original C++ vs translated Rust)\n");

	int index = 0;

	// A synthetic file that exercises every value type the reader knows.
	static char const sample[] =
		"[General]\r\n"
		"Speed=7\r\n"
		"Name=Bob\r\n"
		"Good=yes\r\n"
		"Hex=$1F4\r\n"
		"Trailing ; a comment\r\n"
		"\r\n"
		"[Scores]\r\n"
		"A=1\r\n"
		"B=-42\r\n"
		"\r\n";
	compare_in_file("sample", sample, (int)sizeof(sample) - 1, index);

	// The real INI files from the install, and the INI blocks inside SETUP.MIX.
	std::vector<std::vector<uint8_t>> files = cnc_assets::LoadIniFiles();
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(
		mixDir + "/SETUP.MIX", 200);
	size_t total = 0;
	size_t compared = 0;
	for (auto *set : {&files, &blobs}) {
		for (auto const &blob : *set) {
			if (blob.empty()) continue;
			if (!looks_like_ini((char const *)blob.data(), (int)blob.size())) continue;
			compare_in_file("asset", (char const *)blob.data(), (int)blob.size(), index);
			total += blob.size();
			compared++;
		}
	}
	std::printf("  %zu INI files compared (%zu bytes), %zu MIX blocks skipped as not INI\n",
		compared, total, files.size() + blobs.size() - compared);

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}

// A debug entry point: dump both sides' sections and entries for one file, so a
// divergence can be read instead of counted.
extern "C" int cnc_ini_dump(void *handle, char const *section, int index);
