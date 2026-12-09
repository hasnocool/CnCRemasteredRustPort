// Differential test: REDALERT/AUDIO.CPP vs the cpp2rust translation.
//
// The unit is the sound front end. Both halves are driven through the two
// `Sound_Effect` overloads, `Voc_From_Name`/`Voc_Name`/`Speech_Name`,
// `Speak`/`On_Ping`, `Speak_AI`, `Stop_Speaking` and `Is_Speaking`, and every
// return value and recorded argument is compared.
//
// The sound layer is recorded by `audiostreamstub.cpp`, which both halves
// compile: `On_Sound_Effect`/`On_Speech`/`On_Ping` record the intercepts. The
// unit's own Win32 stand-ins (`Play_Sample` etc.) are compiled from
// `audio.cpp`, so both sides return their constant. `audio.h` is not compiled:
// it declares `AudioClass`, which this module never uses.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/audio -Icpp/win32shim \
//     cpp/harness/audio_diff.cpp cpp/extracted/audio/audio.cpp \
//     cpp/extracted/audio/audiostreamstub.cpp \
//     rust/target/release/libcnc_audio.a \
//     -lpthread -ldl -lm -o /tmp/cnc_audio_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>

#include "audiostreamstub.h"

extern "C" {
void cnc_audio_record_reset();
CNC_Audio_Record const * cnc_audio_record_get();
void cnc_audio_configure(unsigned sample_type, int debug_quiet);
int cnc_audio_sound_effect(int voc, int volume, int variation, int pan,
	int house);
void cnc_audio_sound_effect_at(int voc, unsigned coord, int variation,
	int house);
int cnc_audio_voc_from_name(char const * name);
char const * cnc_audio_voc_name(int voc);
char const * cnc_audio_speech_name(int voice);
void cnc_audio_speak(int voice, void * house, unsigned coord);
void cnc_audio_speak_ai();
void cnc_audio_stop_speaking();
int cnc_audio_is_speaking();
int cnc_audio_speak_queue();
void cnc_audio_set_speak_queue(int voice);
}

namespace {

int checks = 0;
int failures = 0;

void check_int(int cpp, int rust, char const *what) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
}

void check(bool ok, char const *what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

void check_str(char const *cpp, char const *rust, char const *what) {
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		std::printf("FAIL %s: cpp=%s rust=%s\n", what, cpp, rust);
		failures++;
	}
}

void reset_both() {
	CNC_Audio_Record_Reset();
	cnc_audio_record_reset();
}

void configure_both(unsigned sample_type, bool quiet) {
	SampleType = (Sample_Type)sample_type;
	Debug_Quiet = quiet;
	cnc_audio_configure(sample_type, quiet ? 1 : 0);
}

void compare_records(char const *what) {
	CNC_Audio_Record const *cpp = CNC_Audio_Record_Get();
	CNC_Audio_Record const *rust = cnc_audio_record_get();
	check_int(cpp->OnSoundCalls, rust->OnSoundCalls, what);
	check_int(cpp->SoundIndex, rust->SoundIndex, what);
	check_int(cpp->Variation, rust->Variation, what);
	check_int((int)cpp->Coord, (int)rust->Coord, what);
	check_int(cpp->SoundHouse, rust->SoundHouse, what);
	check_int(cpp->OnSpeechCalls, rust->OnSpeechCalls, what);
	check_int(cpp->SpeechIndex, rust->SpeechIndex, what);
	check_int(cpp->SpeechHouse == rust->SpeechHouse, 1, what);
	check_int(cpp->OnPingCalls, rust->OnPingCalls, what);
	check_int(cpp->PingHouse == rust->PingHouse, 1, what);
	check_int((int)cpp->PingCoord, (int)rust->PingCoord, what);
	check_int(cpp->RetrieveCalls, rust->RetrieveCalls, what);
	check_str(cpp->RetrieveName, rust->RetrieveName, what);
}

} // namespace

int main() {
	// The world overload: every field of the intercept, including the house.
	reset_both();
	Sound_Effect(VOC_ACKNOWL, (COORDINATE)0x1234, 2, HOUSE_USSR);
	cnc_audio_sound_effect_at(VOC_ACKNOWL, 0x1234, 2, HOUSE_USSR);
	compare_records("world overload");

	// The general overload: zero coordinate, ignored volume/pan, -1.
	reset_both();
	int cpp_handle = Sound_Effect(VOC_ACKNOWL, 100, 3, 0x7FFF, HOUSE_GREECE);
	int rust_handle = cnc_audio_sound_effect(VOC_ACKNOWL, 100, 3, 0x7FFF,
		HOUSE_GREECE);
	check_int(cpp_handle, rust_handle, "general return");
	check_int(cpp_handle, -1, "general shipped return");
	compare_records("general overload");

	// Voc_From_Name: case-insensitive, unknown and null.
	check_int(Voc_From_Name("ACKNO"), cnc_audio_voc_from_name("ACKNO"),
		"voc exact");
	check_int(Voc_From_Name("ackno"), cnc_audio_voc_from_name("ackno"),
		"voc case");
	check_int(Voc_From_Name("BOMBIT1"), cnc_audio_voc_from_name("BOMBIT1"),
		"voc later entry");
	check_int(Voc_From_Name("nope"), cnc_audio_voc_from_name("nope"),
		"voc unknown");
	check_int(Voc_From_Name(NULL), cnc_audio_voc_from_name(NULL),
		"voc null");

	// The two name lookups, including the VOC_NONE/VOX_NONE sentinels.
	check_str(Voc_Name(VOC_ACKNOWL), cnc_audio_voc_name(VOC_ACKNOWL),
		"voc name");
	check_str(Voc_Name(VOC_NONE), cnc_audio_voc_name(VOC_NONE),
		"voc none");
	check_str(Speech_Name(VOX_ACCOMPLISHED),
		cnc_audio_speech_name(VOX_ACCOMPLISHED), "speech name");
	check_str(Speech_Name(VOX_LOAD1), cnc_audio_speech_name(VOX_LOAD1),
		"speech last");
	check_str(Speech_Name(VOX_NONE), cnc_audio_speech_name(VOX_NONE),
		"speech none");

	// Speak: VOX_NONE returns first, otherwise On_Speech, then On_Ping.
	HouseClass house;
	reset_both();
	Speak(VOX_NONE, &house, 0);
	cnc_audio_speak(VOX_NONE, &house, 0);
	compare_records("speak none");

	Speak(VOX_ACCOMPLISHED, &house, 0);
	cnc_audio_speak(VOX_ACCOMPLISHED, &house, 0);
	compare_records("speak speech");

	Speak(VOX_ACCOMPLISHED, &house, 0x99);
	cnc_audio_speak(VOX_ACCOMPLISHED, &house, 0x99);
	compare_records("speak ping");

	// Speak_AI drains a pending queue through On_Speech(queue, NULL).
	reset_both();
	SpeakQueue = VOX_ACCOMPLISHED;
	cnc_audio_set_speak_queue(VOX_ACCOMPLISHED);
	Speak_AI();
	cnc_audio_speak_ai();
	compare_records("speak ai");
	check_int(SpeakQueue, cnc_audio_speak_queue(), "speak ai queue");

	// Stop_Speaking clears the queue.
	SpeakQueue = VOX_ACCOMPLISHED;
	cnc_audio_set_speak_queue(VOX_ACCOMPLISHED);
	Stop_Speaking();
	cnc_audio_stop_speaking();
	check_int(SpeakQueue, cnc_audio_speak_queue(), "stop queue");

	// Is_Speaking drains first, then gates on Debug_Quiet/SampleType.
	configure_both(SAMPLE_SB, false);
	SpeakQueue = VOX_NONE;
	cnc_audio_set_speak_queue(VOX_NONE);
	reset_both();
	check_int(Is_Speaking(), cnc_audio_is_speaking(), "silent");
	compare_records("silent");

	SpeakQueue = VOX_ACCOMPLISHED;
	cnc_audio_set_speak_queue(VOX_ACCOMPLISHED);
	reset_both();
	check_int(Is_Speaking(), cnc_audio_is_speaking(), "queued");
	compare_records("queued drained");
	check_int(SpeakQueue, cnc_audio_speak_queue(), "queued cleared");

	configure_both(SAMPLE_NONE, false);
	SpeakQueue = VOX_ACCOMPLISHED;
	cnc_audio_set_speak_queue(VOX_ACCOMPLISHED);
	reset_both();
	check_int(Is_Speaking(), cnc_audio_is_speaking(), "no driver");
	compare_records("no driver");

	configure_both(SAMPLE_SB, true);
	SpeakQueue = VOX_ACCOMPLISHED;
	cnc_audio_set_speak_queue(VOX_ACCOMPLISHED);
	reset_both();
	check_int(Is_Speaking(), cnc_audio_is_speaking(), "quiet");
	compare_records("quiet");

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
