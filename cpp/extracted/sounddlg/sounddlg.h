// Shadow header: routes at sounddlg.h guard, includes sounddlgstub.h right after guard
// and no longer includes the shipped gadget.h. The stub carries the eight
// gadget classes with the shipped constructors and state arithmetic (`GadgetClass`/
// `ControlClass`/`ToggleClass`/`TextButtonClass`/`ShapeButtonClass`/
// `GaugeClass`/`SliderClass`/`ListClass`), the shipped `OptionsClass` setters,
// the fixed-point helpers, a scripted key source and recorders for the window
// layer; `sounddlgstub.cpp` is the second TU (recorders, not translated).
#ifndef SOUNDDLG_H
#include "sounddlgstub.h"
#define SOUNDDLG_H

class SoundControlsClass
{
	enum SoundControlsClassEnums {
#ifdef FRENCH
		OPTION_WIDTH=308,
#else
		OPTION_WIDTH=292,
#endif
		OPTION_HEIGHT=146,
		
		OPTION_X=((320 - OPTION_WIDTH) / 2),
		OPTION_Y=(200 - OPTION_HEIGHT) / 2,
		
		LISTBOX_X=17,
		LISTBOX_Y=54,
		LISTBOX_W=OPTION_WIDTH-(LISTBOX_X*2),
		LISTBOX_H=72,

		BUTTON_WIDTH=70,
		BUTTON_X=OPTION_WIDTH-(BUTTON_WIDTH+17),	 				// Options button x pos
		BUTTON_Y=128, 					// Options button y pos

		STOP_X=17,						// Stop button X.
		STOP_Y=128,						//	Stop button Y.

		PLAY_X=35,
		PLAY_Y=128,

		ONOFF_WIDTH=25,
#ifdef GERMAN
		SHUFFLE_X=79,//BGA:91,
#else
#ifdef FRENCH
		SHUFFLE_X=99,
#else
		SHUFFLE_X=97,
#endif
#endif
		SHUFFLE_Y=128,

#ifdef FRENCH
		REPEAT_X=169,
#else
		REPEAT_X=164,
#endif
		REPEAT_Y=128,

		MSLIDER_X=147,
		MSLIDER_Y=28,
		MSLIDER_W=108,
		MSLIDER_HEIGHT=5,

		FXSLIDER_X=147,
		FXSLIDER_Y=40,
		FXSLIDER_W=108,
		FXSLIDER_HEIGHT=5,

		BUTTON_STOP = 605,
		BUTTON_PLAY,
		BUTTON_SHUFFLE,
		BUTTON_REPEAT,
		BUTTON_OPTIONS,
		SLIDER_MUSIC,
		SLIDER_SOUND,
		BUTTON_LISTBOX,
	};

	public:
		SoundControlsClass(void) {}
		void Process(void);
		int  Init(void);

	private:

		int	Option_Width;
		int	Option_Height;
		
		int	Option_X;
		int	Option_Y;
		
		int	Listbox_X;
		int	Listbox_Y;
		int	Listbox_W;
		int	Listbox_H;

		int	Button_Width;
		int	Button_X;
		int	Button_Y;

		int	Stop_X;
		int	Stop_Y;

		int	Play_X;
		int	Play_Y;

		int	OnOff_Width;

		int	Shuffle_X;
		int	Shuffle_Y;

		int	Repeat_X;
		int	Repeat_Y;

		int	MSlider_X;
		int	MSlider_Y;
		int	MSlider_W;
		int	MSlider_Height;

		int	FXSlider_X;
		int	FXSlider_Y;
		int	FXSlider_W;
		int	FXSlider_Height;

};
#endif
