// `Map`'s own type -- included at the end of `sidebar.h`, after
// `SidebarClass` is complete (the shipped `Map` is the DisplayClass
// instance, `EXTERNS.H:188-190`, which derives from SidebarClass through
// PowerClass/RadarClass/DisplayClass). Narrowed to the fields and methods
// `sidebar.cpp` reaches on `Map`; the button-list, redraw, help-text and
// view-dimension surface is inherited from the PowerClass stub.
#ifndef SIDEBARMAPSTUB_H
#define SIDEBARMAPSTUB_H

class DisplayStubClass : public SidebarClass {
	public:
		DisplayStubClass(void) : RadY(0), RadHeight(0), TabHeight(0), FadingLight(0), IsTargettingMode(-1), PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE) {}

		void Override_Mouse_Shape(MouseType mouse, bool hide=false);
		int Get_Tab_Height(void) const { return(TabHeight); }
		int RadY;
		int RadHeight;
		int TabHeight;
		void Set_Cursor_Shape(int shape);
		void Set_Cost(int cost);

		ShapeButtonClass RadarButton;
		ShapeButtonClass PowerButton;
		void const * FadingLight;
		int IsTargettingMode;
		TechnoClass * PendingObjectPtr;
		int PendingObject;
		HousesType PendingHouse;
};

extern DisplayStubClass Map;

#endif
