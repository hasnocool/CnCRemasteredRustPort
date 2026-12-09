// The module header: the `REDALERT/POWER.H` class body the umbrella
// `function.h` carried, routed at the stub so the shipped source compiles
// without the object model.
//
// The class is `POWER.H`'s, verbatim except for the two closures the stub
// supplies: the `CDTimerClass<FrameTimerClass> FlashTimer` is carried as its
// 32-bit `unsigned long` value (the shipped Win32 timer stores an unsigned
// long; the unit only assigns, compares and takes `% 3`), and the
// `NoInitClass` constructor is not in this unit's translation.
#ifndef POWER_H
#define POWER_H

#include "powerstub.h"

class PowerClass : public RadarClass
{
	public:
		PowerClass(void);

		/*
		** Initialization
		*/
		virtual void One_Time(void);							// One-time inits

		virtual void Init_Clear(void);						// Clears all to known state
		virtual void Draw_It(bool complete=false);
		virtual void AI(KeyNumType &input, int x, int y);
		virtual void Refresh_Cells(CELL cell, short const *list);
		void Flash_Power(void);

		unsigned IsToRedraw:1;

	protected:
		/*
		**	This gadget is used to capture mouse input on the power bar.
		*/
		class PowerButtonClass : public GadgetClass {
			public:
				PowerButtonClass(void) : GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS,true) {};

			protected:
				virtual int Action(unsigned flags, KeyNumType & key);
			friend class PowerClass;
		};

		/*
		**	This is the "button" that tracks all input to the tactical map.
		** It must be available to derived classes, for Save/Load purposes.
		*/
		static PowerButtonClass PowerButton;

		enum PowerEnums {
			POWER_X=10*ICON_PIXEL_W,
			POWER_Y= (88+9),
			POWER_HEIGHT=80,
			POWER_WIDTH=8,
			POWER_LINE_SPACE=5,
			POWER_LINE_WIDTH=3,
			POWER_STEP_LEVEL=100,
			POWER_STEP_FACTOR=5
		};

	private:
		int Power_Height(int value);

		unsigned IsActive:1;

		/*
		**	If the power bar should be rendered with some flash effect then
		**	this specifies the duration that the flash will occur.
		*/
		uint32_t FlashTimer;

		int RecordedDrain;
		int RecordedPower;
		int DesiredDrainHeight;
		int DesiredPowerHeight;
		int DrainHeight;
		int PowerHeight;
		int DrainBounce;
		int PowerBounce;
		short PowerDir;
		short DrainDir;

		/*
		**	Points to the shape to use for the "desired" power level indicator.
		*/
		static void const * PowerShape;
		static void const * PowerBarShape;
};

#endif
