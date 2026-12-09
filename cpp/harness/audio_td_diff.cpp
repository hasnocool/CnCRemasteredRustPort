// Differential test: TIBERIANDAWN/AUDIO.CPP vs the cpp2rust translation.
//
// The unit is the sound front end. Both halves are driven through the volume
// gates, the four extension choices (`.AUD`, `.JUV`, `.V00`-`.V03`), the world
// intercept, `Speak`/`On_Ping`, and the `SpeakQueue`/`Is_Speaking` state, and
// every return value and recorded argument is compared.
//
// The sound layer is recorded by `audiostreamstub.cpp`, which both halves
// compile: `MixFileClass::Retrieve` records the computed name and returns a
// sentinel, and `On_Sound_Effect`/`On_Speech`/`On_Ping` record the intercepts.
// The unit's own Win32 stand-ins (`Play_Sample` etc.) are compiled from
// `audio.cpp`, so both sides return their constant. `audio.h` is not compiled:
// it declares `AudioClass`, which this module never uses.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/audio_td -Icpp/win32shim \
//     cpp/harness/audio_td_diff.cpp cpp/extracted/audio_td/audio.cpp \
//     cpp/extracted/audio_td/audiostreamstub.cpp \
//     rust/target/release/libcnc_audio_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_audio_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>

#include "audiostreamstub.h"

extern "C" {
void cnc_audio_td_record_reset();
CNC_Audio_Record const * cnc_audio_td_record_get();
void cnc_audio_td_configure(unsigned volume, int sound_on, int juvenile,
	unsigned sample_type);
int cnc_audio_td_sound_effect(int voc, int volume, int variation, int pan);
void cnc_audio_td_sound_effect_at(int voc, unsigned coord, int variation);
void cnc_audio_td_speak(int voice, void * house, unsigned coord);
void cnc_audio_td_speak_ai();
void cnc_audio_td_stop_speaking();
int cnc_audio_td_is_speaking();
int cnc_audio_td_speak_queue();
void cnc_audio_td_set_speak_queue(int voice);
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

void check_name(char const *name) {
	CNC_Audio_Record const *cpp = CNC_Audio_Record_Get();
	CNC_Audio_Record const *rust = cnc_audio_td_record_get();
	check_int(cpp->RetrieveCalls, rust->RetrieveCalls, "retrieve calls");
	checks++;
	if (std::strcmp(cpp->RetrieveName, rust->RetrieveName) != 0) {
		std::printf("FAIL %s name: cpp=%s rust=%s\n", name, cpp->RetrieveName,
		            rust->RetrieveName);
		failures++;
	}
}

void set_speak_queue_local(VoxType voice) {
	SpeakQueue = voice;
}

} // namespace

int main() {
	// The volume gates. Each configuration is set on both sides.
	Special.IsJuvenile = 0;
	Options.Volume = 0;
	SoundOn = 1;
	SampleType = SAMPLE_SB;
	cnc_audio_td_configure(0, 1, 0, SAMPLE_SB);
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_RAMBO_PRESENT, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_RAMBO_PRESENT, 100, 0, 0),
	          "zero volume");
	check_name("zero volume");

	Options.Volume = 100;
	cnc_audio_td_configure(100, 1, 0, SAMPLE_SB);
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_NONE, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_NONE, 100, 0, 0), "VOC_NONE");
	check_name("VOC_NONE");

	SoundOn = 0;
	cnc_audio_td_configure(100, 0, 0, SAMPLE_SB);
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_RAMBO_PRESENT, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_RAMBO_PRESENT, 100, 0, 0), "sound off");
	check_name("sound off");

	SoundOn = 1;
	SampleType = SAMPLE_NONE;
	cnc_audio_td_configure(100, 1, 0, SAMPLE_NONE);
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_RAMBO_PRESENT, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_RAMBO_PRESENT, 100, 0, 0),
	          "no driver");
	check_name("no driver");

	SampleType = SAMPLE_SB;
	cnc_audio_td_configure(100, 1, 0, SAMPLE_SB);

	// The four extension choices.
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_RAMBO_PRESENT, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_RAMBO_PRESENT, 100, 0, 0), "IN_NOVAR");
	check_name("IN_NOVAR");

	Special.IsJuvenile = 1;
	cnc_audio_td_configure(100, 1, 1, SAMPLE_SB);
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	check_int(Sound_Effect(VOC_BAZOOKA, VOL_FULL, 0, 0),
	          cnc_audio_td_sound_effect(VOC_BAZOOKA, 100, 0, 0), "IN_JUV");
	check_name("IN_JUV");

	Special.IsJuvenile = 0;
	cnc_audio_td_configure(100, 1, 0, SAMPLE_SB);
	for (int variation = -3; variation <= 3; variation++) {
		CNC_Audio_Record_Reset();
		cnc_audio_td_record_reset();
		check_int(Sound_Effect(VOC_ACKNOWL, VOL_FULL, variation, 0),
		          cnc_audio_td_sound_effect(VOC_ACKNOWL, 100, variation, 0),
		          "IN_VAR return");
		check_name("IN_VAR extension");
	}

	// The world overload's intercept and `Speak`.
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	Sound_Effect(VOC_UP, (COORDINATE)0x1234, 2);
	cnc_audio_td_sound_effect_at(VOC_UP, 0x1234, 2);
	{
		CNC_Audio_Record const *cpp = CNC_Audio_Record_Get();
		CNC_Audio_Record const *rust = cnc_audio_td_record_get();
		check_int(cpp->OnSoundCalls, rust->OnSoundCalls, "On_Sound_Effect calls");
		check_int(cpp->SoundIndex, rust->SoundIndex, "On_Sound_Effect index");
		check_int(cpp->Variation, rust->Variation, "On_Sound_Effect variation");
		check_int((int)cpp->Coord, (int)rust->Coord, "On_Sound_Effect coord");
	}

	HouseClass house;
	CNC_Audio_Record_Reset();
	cnc_audio_td_record_reset();
	Speak(VOX_NONE, &house, 0);
	cnc_audio_td_speak(VOX_NONE, &house, 0);
	{
		CNC_Audio_Record const *cpp = CNC_Audio_Record_Get();
		CNC_Audio_Record const *rust = cnc_audio_td_record_get();
		check_int(cpp->OnSpeechCalls, rust->OnSpeechCalls, "VOX_NONE speech");
	}

	Speak(VOX_ACCOMPLISHED, &house, 0);
	cnc_audio_td_speak(VOX_ACCOMPLISHED, &house, 0);
	Speak(VOX_ACCOMPLISHED, &house, 0x99);
	cnc_audio_td_speak(VOX_ACCOMPLISHED, &house, 0x99);
	{
		CNC_Audio_Record const *cpp = CNC_Audio_Record_Get();
		CNC_Audio_Record const *rust = cnc_audio_td_record_get();
		check_int(cpp->OnSpeechCalls, rust->OnSpeechCalls, "speech calls");
		check_int(cpp->SpeechIndex, rust->SpeechIndex, "speech index");
		check_int(cpp->SpeechHouse == &house, rust->SpeechHouse == &house,
		          "speech house");
		check_int(cpp->OnPingCalls, rust->OnPingCalls, "ping calls");
		check_int((int)cpp->PingCoord, (int)rust->PingCoord, "ping coord");
	}

	// The queue state.
	set_speak_queue_local(VOX_NONE);
	cnc_audio_td_set_speak_queue(VOX_NONE);
	check_int(Is_Speaking(), cnc_audio_td_is_speaking(), "silent");

	set_speak_queue_local(VOX_ACCOMPLISHED);
	cnc_audio_td_set_speak_queue(VOX_ACCOMPLISHED);
	check_int(Is_Speaking(), cnc_audio_td_is_speaking(), "queued");

	Stop_Speaking();
	cnc_audio_td_stop_speaking();
	check_int(SpeakQueue, cnc_audio_td_speak_queue(), "queue cleared");
	check_int(Is_Speaking(), cnc_audio_td_is_speaking(), "after stop");

	Speak_AI();
	cnc_audio_td_speak_ai();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
