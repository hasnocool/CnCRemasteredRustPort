#!/usr/bin/env python3
"""Validate queue extraction (REDALERT/QUEUE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "queue"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination)",
           "bool Queue_Mission(TargetClass whom, MissionType mission, TARGET target, TARGET destination, SpeedType speed, MPHType maxspeed)",
           "bool Queue_Options(void)", "bool Queue_Exit(void)", "void Queue_AI(void)",
           "static void Queue_AI_Normal(void)", "static void Queue_AI_Multiplayer(void)",
           "static RetcodeType Wait_For_Players", "static void Generate_Timing_Event",
           "static void Generate_Real_Timing_Event", "static void Generate_Process_Time_Event",
           "static int Process_Send_Period", "static int Send_Packets", "static void Send_FrameSync",
           "static RetcodeType Process_Receive_Packet", "static RetcodeType Process_Serial_Packet",
           "static int Can_Advance", "static int Process_Reconnect_Dialog", "static int Handle_Timeout",
           "static void Stop_Game", "static int Build_Send_Packet",
           "int Add_Uncompressed_Events", "int Add_Compressed_Events",
           "static int Breakup_Receive_Packet", "int Extract_Uncompressed_Events",
           "int Extract_Compressed_Events", "static int Execute_DoList",
           "static void Clean_DoList", "static void Queue_Record", "static void Queue_Playback",
           "static void Compute_Game_CRC", "void Add_CRC", "static void Print_CRCs",
           "static void Init_Queue_Mono", "static void Update_Queue_Mono",
           "static void Print_Framesync_Values", "void Dump_Packet_Too_Late_Stuff", "void Check_Mirror"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "queue.cpp").read_text()
    assert '#include\t"queue.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/QUEUE.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include\t"queue.h"')
    expect = expect.replace(b'"WolapiOb.h"', b'"wolapiob.h"').replace(b'"WolDebug.h"', b'"woldebug.h"')
    assert (root / "queue.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["queue.cpp", "queuestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_queue_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_queue: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
