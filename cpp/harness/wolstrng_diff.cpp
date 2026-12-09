// Differential test: the Westwood Online string table from
// REDALERT/WOLSTRNG.CPP vs the cpp2rust translation.
//
// The unit is 188 own live lines and the live code is 187 `const char[]`
// definitions -- no function, no class, no external name, measured with
// `tools/measure_units.py` (class set empty). The shipped build defines
// `ENGLISH`, so the live table is the `#ifdef ENGLISH` arm; the German and
// French arms below the `#else` are compiled out and are not what this checks.
//
// The coverage is the table itself, because the table is the unit:
//
//   * every one of the 187 entries, the C++ array against the Rust table, name
//     for name and byte for byte, including the terminating NUL;
//   * every declared array length, which is what a `sizeof` at a call site
//     sees -- a shortcut that drops the NUL is a different array;
//   * the length `strlen` reports, which is the number of bytes a dialog draws
//     before the terminator;
//   * a walk of the C++ table by index against the Rust table by index, so a
//     translation that reordered entries would show up even if every name and
//     message were present;
//   * each of the format markers (`%s`, `%i`, `%u`, `%%`) that a first reading
//     might mistake for text, and each of the entries whose trailing space is
//     part of the message;
//   * the English table versus the German and French arms, to prove which arm is
//     shipped: `TXT_WOL_CONNECT` is "Connect", not "Verbinden" or
//     "Se connecter".
//
// Two of my own readings were wrong before the harness measured them:
//
//   * `TXT_WOL_DOWNLOADBYTES` is `"Received %i bytes out of %i. (%i%%%%)"` -- the
//     source spells **seven** `%` characters: three `%i` markers and the four
//     of `(%i%%%%)`. It prints `(%i%%)`, so the message has 37 bytes, not the 33
//     a first count gave.
//   * `TXT_WOL_USERLIST` is `"Users   %i"` -- **three** spaces after `Users`,
//     not one. It renders as a column header, and one space would still look
//     plausible.
//   * the order is the source's, not the header's: the source defines
//     `TXT_WOL_GAMECHANNELS` 24th and the header declares it 64th, and the
//     top-level title is defined 21st and declared 104th. A translation built
//     from the header's order would have every index in the wrong place.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "wolstrng.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_wolstrng_count(void);
const char *cnc_wolstrng_name(int index);
const char *cnc_wolstrng_text(int index);
const char *cnc_wolstrng_bytes(int index);
int cnc_wolstrng_len(int index);
int cnc_wolstrng_capacity(int index);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

void check_str(char const *c, char const *r, char const *what, int index) {
	checks++;
	if (c == nullptr || r == nullptr || std::strcmp(c, r) != 0) {
		std::printf("FAIL %s (case %d): C++ \"%s\" vs Rust \"%s\"\n", what, index,
		            c ? c : "(null)", r ? r : "(null)");
		failures++;
	}
}

// The shipped table, in the shipped order. The C++ side is the truth; the Rust
// side has to agree with it by index.
struct Shipped {
	char const *name;
	char const *text;
};

#define ENTRY(name) { #name, name }

// The shipped table, in the **source's definition order**. The C++ side is the
// truth; the Rust side has to agree with it by index. The order is typed here
// on purpose -- it is the oracle, not a copy of the generated one.
Shipped const kTable[] = {
	ENTRY(TXT_WOL_INTERNETBUTTON),
	ENTRY(TXT_WOL_ERRORMESSAGE),
	ENTRY(TXT_WOL_CONNECT),
	ENTRY(TXT_WOL_LOGINDIALOG),
	ENTRY(TXT_WOL_NAME),
	ENTRY(TXT_WOL_PASSWORD),
	ENTRY(TXT_WOL_SAVELOGIN),
	ENTRY(TXT_WOL_LOGINCANCEL),
	ENTRY(TXT_WOL_MISSINGNAME),
	ENTRY(TXT_WOL_MISSINGPASSWORD),
	ENTRY(TXT_WOL_CANTSAVENICK),
	ENTRY(TXT_WOL_NICKINUSE),
	ENTRY(TXT_WOL_BADPASS),
	ENTRY(TXT_WOL_TIMEOUT),
	ENTRY(TXT_WOL_CONNECTING),
	ENTRY(TXT_WOL_CANTCONNECT),
	ENTRY(TXT_WOL_ATTEMPTLOGIN),
	ENTRY(TXT_WOL_ATTEMPTLOGOUT),
	ENTRY(TXT_WOL_ERRORLOGOUT),
	ENTRY(TXT_WOL_WAIT),
	ENTRY(TXT_WOL_TOPLEVELTITLE),
	ENTRY(TXT_WOL_OFFICIALCHAT),
	ENTRY(TXT_WOL_USERCHAT),
	ENTRY(TXT_WOL_GAMECHANNELS),
	ENTRY(TXT_WOL_REDALERTLOBBIES),
	ENTRY(TXT_WOL_CHANNELLISTLOADING),
	ENTRY(TXT_WOL_YOURENOTINCHANNEL),
	ENTRY(TXT_WOL_ACTION),
	ENTRY(TXT_WOL_JOIN),
	ENTRY(TXT_WOL_CANTCREATEINCHANNEL),
	ENTRY(TXT_WOL_NEWSOMETHING),
	ENTRY(TXT_WOL_CREATECHANNELTITLE),
	ENTRY(TXT_WOL_CREATECHANNELPROMPT),
	ENTRY(TXT_WOL_PASSPROMPT),
	ENTRY(TXT_WOL_OPTIONALPASSPROMPT),
	ENTRY(TXT_WOL_CHANNEL_TOP),
	ENTRY(TXT_WOL_CHANNEL_BACK),
	ENTRY(TXT_WOL_YOUJOINED),
	ENTRY(TXT_WOL_YOUJOINEDGAME),
	ENTRY(TXT_WOL_YOUCREATEDGAME),
	ENTRY(TXT_WOL_YOUJOINEDLOBBY),
	ENTRY(TXT_WOL_YOULEFT),
	ENTRY(TXT_WOL_YOULEFTLOBBY),
	ENTRY(TXT_WOL_JOINPRIVATETITLE),
	ENTRY(TXT_WOL_JOINPRIVATEPROMPT),
	ENTRY(TXT_WOL_BADCHANKEY),
	ENTRY(TXT_WOL_PAGELOCATE),
	ENTRY(TXT_WOL_USERNAMEPROMPT),
	ENTRY(TXT_WOL_PAGE),
	ENTRY(TXT_WOL_LOCATE),
	ENTRY(TXT_WOL_LOCATING),
	ENTRY(TXT_WOL_FIND_NOTHERE),
	ENTRY(TXT_WOL_FIND_NOCHAN),
	ENTRY(TXT_WOL_FIND_OFF),
	ENTRY(TXT_WOL_FOUNDIN),
	ENTRY(TXT_WOL_PAGEMESSAGETITLE),
	ENTRY(TXT_WOL_PAGEMESSAGEPROMPT),
	ENTRY(TXT_WOL_PAGING),
	ENTRY(TXT_WOL_PAGE_NOTHERE),
	ENTRY(TXT_WOL_PAGE_OFF),
	ENTRY(TXT_WOL_ONPAGE),
	ENTRY(TXT_WOL_WASPAGED),
	ENTRY(TXT_WOL_ONLYOWNERCANKICK),
	ENTRY(TXT_WOL_USERKICKEDUSER),
	ENTRY(TXT_WOL_USERKICKEDYOU),
	ENTRY(TXT_WOL_NOONETOKICK),
	ENTRY(TXT_WOL_USERWASBANNED),
	ENTRY(TXT_WOL_CREATEPRIVGAMETITLE),
	ENTRY(TXT_WOL_YOUREBANNED),
	ENTRY(TXT_WOL_PLAYERLEFTGAME),
	ENTRY(TXT_WOL_PLAYERJOINEDGAME),
	ENTRY(TXT_WOL_YOUWEREKICKEDFROMGAME),
	ENTRY(TXT_WOL_PERSONALWINLOSSRECORD),
	ENTRY(TXT_WOL_PERSONALWINLOSSRECORDAM),
	ENTRY(TXT_WOL_USERRANK),
	ENTRY(TXT_WOL_USERHOUSE),
	ENTRY(TXT_WOL_USERRANKHOUSE),
	ENTRY(TXT_WOL_STARTBUTTON),
	ENTRY(TXT_WOL_ACCEPTBUTTON),
	ENTRY(TXT_WOL_HOSTLEFTGAME),
	ENTRY(TXT_WOL_WAITINGTOSTART),
	ENTRY(TXT_WOL_TTIP_DISCON),
	ENTRY(TXT_WOL_TTIP_LEAVE),
	ENTRY(TXT_WOL_TTIP_REFRESH),
	ENTRY(TXT_WOL_TTIP_SQUELCH),
	ENTRY(TXT_WOL_TTIP_BAN),
	ENTRY(TXT_WOL_TTIP_KICK),
	ENTRY(TXT_WOL_TTIP_FINDPAGE),
	ENTRY(TXT_WOL_TTIP_OPTIONS),
	ENTRY(TXT_WOL_TTIP_LADDER),
	ENTRY(TXT_WOL_TTIP_HELP),
	ENTRY(TXT_WOL_TTIP_START),
	ENTRY(TXT_WOL_TTIP_ACCEPT),
	ENTRY(TXT_WOL_TTIP_EXPANDLIST),
	ENTRY(TXT_WOL_TTIP_CANCELGAME),
	ENTRY(TXT_WOL_TTIP_JOIN),
	ENTRY(TXT_WOL_TTIP_BACK),
	ENTRY(TXT_WOL_TTIP_CREATE),
	ENTRY(TXT_WOL_TTIP_ACTION),
	ENTRY(TXT_WOL_OPTFIND),
	ENTRY(TXT_WOL_OPTPAGE),
	ENTRY(TXT_WOL_OPTLANGUAGE),
	ENTRY(TXT_WOL_OPTGAMESCOPE),
	ENTRY(TXT_WOL_CHANNELGONE),
	ENTRY(TXT_WOL_CG_TITLE),
	ENTRY(TXT_WOL_CG_PLAYERS),
	ENTRY(TXT_WOL_CG_TOURNAMENT),
	ENTRY(TXT_WOL_CG_PRIVACY),
	ENTRY(TXT_WOL_CG_RAGAME),
	ENTRY(TXT_WOL_CG_CSGAME),
	ENTRY(TXT_WOL_CG_AMGAME),
	ENTRY(TXT_WOL_NEEDCOUNTERSTRIKE),
	ENTRY(TXT_WOL_NEEDAFTERMATH),
	ENTRY(TXT_WOL_TTIP_CHANLIST_CHAT),
	ENTRY(TXT_WOL_TTIP_CHANLIST_LOBBY),
	ENTRY(TXT_WOL_TTIP_REDALERT),
	ENTRY(TXT_WOL_TTIP_COUNTERSTRIKE),
	ENTRY(TXT_WOL_TTIP_AFTERMATH),
	ENTRY(TXT_WOL_TTIP_CHANLIST_RAGAME),
	ENTRY(TXT_WOL_TTIP_CHANLIST_GAME),
	ENTRY(TXT_WOL_TTIP_PRIVATEGAME),
	ENTRY(TXT_WOL_TTIP_TOURNAMENTGAME),
	ENTRY(TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE),
	ENTRY(TXT_WOL_TOURNAMENTPLAYERLIMIT),
	ENTRY(TXT_WOL_PRIVATEPASSWORD),
	ENTRY(TXT_WOL_RULESMISMATCH),
	ENTRY(TXT_WOL_STARTTIMEOUT),
	ENTRY(TXT_WOL_STARTCANCELLED),
	ENTRY(TXT_WOL_CANCELGAME),
	ENTRY(TXT_WOL_PATCHQUESTION),
	ENTRY(TXT_WOL_DOWNLOADING),
	ENTRY(TXT_WOL_DOWNLOADERROR),
	ENTRY(TXT_WOL_DOWNLOADBYTES),
	ENTRY(TXT_WOL_DOWNLOADTIME),
	ENTRY(TXT_WOL_DOWNLOADRESUMED),
	ENTRY(TXT_WOL_DOWNLOADCONNECTING),
	ENTRY(TXT_WOL_DOWNLOADLOCATING),
	ENTRY(TXT_WOL_DOWNLOADDOWNLOADING),
	ENTRY(TXT_WOL_DOWNLOADEXITWARNING),
	ENTRY(TXT_WOL_HELPSHELL),
	ENTRY(TXT_WOL_LADDERSHELL),
	ENTRY(TXT_WOL_WEBREGISTRATIONSHELL),
	ENTRY(TXT_WOL_GAMEADVERTSHELL),
	ENTRY(TXT_WOL_USERLIST),
	ENTRY(TXT_WOL_NOUSERLIST),
	ENTRY(TXT_WOL_CANTCREATEHERE),
	ENTRY(TXT_WOL_WOLAPIGONE),
	ENTRY(TXT_WOL_WOLAPIREINIT),
	ENTRY(TXT_WOL_NOTPAGED),
	ENTRY(TXT_WOL_SCENARIONAMEWAIT),
	ENTRY(TXT_WOL_BACK),
	ENTRY(TXT_WOL_AMDISCNEEDED),
	ENTRY(TXT_WOL_CONFIRMLOGOUT),
	ENTRY(TXT_WOL_PROPOSE_DRAW),
	ENTRY(TXT_WOL_RETRACT_DRAW),
	ENTRY(TXT_WOL_ACCEPT_DRAW),
	ENTRY(TXT_WOL_PROPOSE_DRAW_CONFIRM),
	ENTRY(TXT_WOL_ACCEPT_DRAW_CONFIRM),
	ENTRY(TXT_WOL_DRAW_PROPOSED_LOCAL),
	ENTRY(TXT_WOL_DRAW_PROPOSED_OTHER),
	ENTRY(TXT_WOL_DRAW_RETRACTED_LOCAL),
	ENTRY(TXT_WOL_DRAW_RETRACTED_OTHER),
	ENTRY(TXT_WOL_DRAW),
	ENTRY(TXT_WOL_CANTLAUNCHBROWSER),
	ENTRY(TXT_WOL_CHANNELFULL),
	ENTRY(TXT_WOL_CHANNELTYPE_TOP),
	ENTRY(TXT_WOL_CHANNELTYPE_OFFICIALCHAT),
	ENTRY(TXT_WOL_CHANNELTYPE_USERCHAT),
	ENTRY(TXT_WOL_CHANNELTYPE_GAMES),
	ENTRY(TXT_WOL_CHANNELTYPE_LOADING),
	ENTRY(TXT_WOL_CHANNELTYPE_LOBBIES),
	ENTRY(TXT_WOL_FINDINGLOBBY),
	ENTRY(TXT_WOL_PRIVATETOMULTIPLE),
	ENTRY(TXT_WOL_PRIVATETO),
	ENTRY(TXT_WOL_CS_MISSIONS),
	ENTRY(TXT_WOL_AM_MISSIONS),
	ENTRY(TXT_WOL_CANTSQUELCHSELF),
	ENTRY(TXT_WOL_OPTTITLE),
	ENTRY(TXT_WOL_SLOWUNITBUILD),
	ENTRY(TXT_WOL_THEGAMEHOST),
	ENTRY(TXT_WOL_TTIP_RANKRA),
	ENTRY(TXT_WOL_TTIP_RANKAM),
	ENTRY(TXT_WOL_OPTRANKAM),
	ENTRY(TXT_WOL_CANCELMEANSFORFEIT),
	ENTRY(TXT_WOL_DLLERROR_GETIE3),
	ENTRY(TXT_WOL_DLLERROR_CALLUS),
	ENTRY(TXT_WOL_PRIVATE),
};

// Each entry's declared array length, in the same order: what a `sizeof` at a
// call site sees. `WOLSTRNG.H` declares the names as incomplete
// `extern const char name[]`, so the harness asserts the Rust capacity against
// the shipped length read off the definitions.
static int const kLength[] = {
	9,
	62,
	8,
	22,
	9,
	9,
	5,
	17,
	34,
	34,
	32,
	48,
	36,
	41,
	33,
	51,
	14,
	15,
	47,
	53,
	16,
	14,
	10,
	14,
	18,
	18,
	41,
	7,
	5,
	60,
	4,
	15,
	15,
	11,
	22,
	17,
	10,
	32,
	27,
	18,
	31,
	30,
	28,
	21,
	25,
	28,
	12,
	12,
	5,
	7,
	15,
	40,
	50,
	49,
	30,
	10,
	18,
	13,
	37,
	49,
	17,
	27,
	43,
	33,
	42,
	41,
	37,
	20,
	47,
	22,
	24,
	36,
	54,
	54,
	13,
	8,
	18,
	6,
	7,
	27,
	18,
	24,
	31,
	31,
	47,
	27,
	30,
	22,
	30,
	27,
	28,
	17,
	35,
	23,
	18,
	30,
	18,
	33,
	17,
	21,
	21,
	25,
	29,
	26,
	12,
	13,
	11,
	8,
	15,
	19,
	15,
	64,
	60,
	59,
	57,
	10,
	14,
	10,
	40,
	24,
	11,
	14,
	32,
	43,
	13,
	43,
	61,
	22,
	5,
	79,
	23,
	40,
	38,
	33,
	33,
	22,
	25,
	23,
	82,
	79,
	80,
	89,
	79,
	11,
	19,
	54,
	45,
	58,
	45,
	24,
	5,
	73,
	48,
	15,
	22,
	21,
	41,
	40,
	52,
	50,
	41,
	38,
	19,
	37,
	32,
	38,
	57,
	53,
	48,
	52,
	42,
	48,
	29,
	11,
	23,
	19,
	49,
	24,
	16,
	14,
	33,
	33,
	47,
	24,
	115,
	77,
	10,
};

// The header's declaration order, which differs from the source's. Walking it
// against the source order is the check that the table is in the shipped
// definitions' order and not the header's -- `TXT_WOL_TOPLEVELTITLE` is defined
// early and declared late, and `TXT_WOL_GAMECHANNELS` and its neighbours are
// defined far from where the header groups them.
static char const *const kHeaderOrder[] = {
	"TXT_WOL_INTERNETBUTTON",
	"TXT_WOL_ERRORMESSAGE",
	"TXT_WOL_CONNECT",
	"TXT_WOL_LOGINDIALOG",
	"TXT_WOL_NAME",
	"TXT_WOL_PASSWORD",
	"TXT_WOL_SAVELOGIN",
	"TXT_WOL_LOGINCANCEL",
	"TXT_WOL_MISSINGNAME",
	"TXT_WOL_MISSINGPASSWORD",
	"TXT_WOL_CANTSAVENICK",
	"TXT_WOL_NICKINUSE",
	"TXT_WOL_BADPASS",
	"TXT_WOL_TIMEOUT",
	"TXT_WOL_CONNECTING",
	"TXT_WOL_CANTCONNECT",
	"TXT_WOL_ATTEMPTLOGIN",
	"TXT_WOL_ATTEMPTLOGOUT",
	"TXT_WOL_ERRORLOGOUT",
	"TXT_WOL_WAIT",
	"TXT_WOL_OFFICIALCHAT",
	"TXT_WOL_USERCHAT",
	"TXT_WOL_YOURENOTINCHANNEL",
	"TXT_WOL_ACTION",
	"TXT_WOL_JOIN",
	"TXT_WOL_CANTCREATEINCHANNEL",
	"TXT_WOL_NEWSOMETHING",
	"TXT_WOL_CREATECHANNELTITLE",
	"TXT_WOL_CREATECHANNELPROMPT",
	"TXT_WOL_PASSPROMPT",
	"TXT_WOL_OPTIONALPASSPROMPT",
	"TXT_WOL_CHANNEL_TOP",
	"TXT_WOL_CHANNEL_BACK",
	"TXT_WOL_YOUJOINED",
	"TXT_WOL_YOUJOINEDGAME",
	"TXT_WOL_YOUCREATEDGAME",
	"TXT_WOL_YOUJOINEDLOBBY",
	"TXT_WOL_YOULEFT",
	"TXT_WOL_YOULEFTLOBBY",
	"TXT_WOL_JOINPRIVATETITLE",
	"TXT_WOL_JOINPRIVATEPROMPT",
	"TXT_WOL_BADCHANKEY",
	"TXT_WOL_PAGELOCATE",
	"TXT_WOL_USERNAMEPROMPT",
	"TXT_WOL_PAGE",
	"TXT_WOL_LOCATE",
	"TXT_WOL_LOCATING",
	"TXT_WOL_FIND_NOTHERE",
	"TXT_WOL_FIND_NOCHAN",
	"TXT_WOL_FIND_OFF",
	"TXT_WOL_FOUNDIN",
	"TXT_WOL_PAGEMESSAGETITLE",
	"TXT_WOL_PAGEMESSAGEPROMPT",
	"TXT_WOL_PAGING",
	"TXT_WOL_PAGE_NOTHERE",
	"TXT_WOL_PAGE_OFF",
	"TXT_WOL_ONPAGE",
	"TXT_WOL_WASPAGED",
	"TXT_WOL_ONLYOWNERCANKICK",
	"TXT_WOL_USERKICKEDUSER",
	"TXT_WOL_USERKICKEDYOU",
	"TXT_WOL_NOONETOKICK",
	"TXT_WOL_USERWASBANNED",
	"TXT_WOL_GAMECHANNELS",
	"TXT_WOL_CHANNELLISTLOADING",
	"TXT_WOL_CREATEPRIVGAMETITLE",
	"TXT_WOL_YOUREBANNED",
	"TXT_WOL_PLAYERLEFTGAME",
	"TXT_WOL_PLAYERJOINEDGAME",
	"TXT_WOL_YOUWEREKICKEDFROMGAME",
	"TXT_WOL_PERSONALWINLOSSRECORD",
	"TXT_WOL_PERSONALWINLOSSRECORDAM",
	"TXT_WOL_USERRANK",
	"TXT_WOL_USERHOUSE",
	"TXT_WOL_USERRANKHOUSE",
	"TXT_WOL_STARTBUTTON",
	"TXT_WOL_ACCEPTBUTTON",
	"TXT_WOL_HOSTLEFTGAME",
	"TXT_WOL_WAITINGTOSTART",
	"TXT_WOL_TTIP_DISCON",
	"TXT_WOL_TTIP_LEAVE",
	"TXT_WOL_TTIP_REFRESH",
	"TXT_WOL_TTIP_SQUELCH",
	"TXT_WOL_TTIP_BAN",
	"TXT_WOL_TTIP_KICK",
	"TXT_WOL_TTIP_FINDPAGE",
	"TXT_WOL_TTIP_OPTIONS",
	"TXT_WOL_TTIP_LADDER",
	"TXT_WOL_TTIP_HELP",
	"TXT_WOL_TTIP_START",
	"TXT_WOL_TTIP_ACCEPT",
	"TXT_WOL_TTIP_EXPANDLIST",
	"TXT_WOL_TTIP_CANCELGAME",
	"TXT_WOL_TTIP_JOIN",
	"TXT_WOL_TTIP_BACK",
	"TXT_WOL_TTIP_CREATE",
	"TXT_WOL_TTIP_ACTION",
	"TXT_WOL_OPTFIND",
	"TXT_WOL_OPTPAGE",
	"TXT_WOL_OPTLANGUAGE",
	"TXT_WOL_OPTGAMESCOPE",
	"TXT_WOL_OPTTITLE",
	"TXT_WOL_REDALERTLOBBIES",
	"TXT_WOL_TOPLEVELTITLE",
	"TXT_WOL_CHANNELGONE",
	"TXT_WOL_CG_TITLE",
	"TXT_WOL_CG_PLAYERS",
	"TXT_WOL_CG_TOURNAMENT",
	"TXT_WOL_CG_PRIVACY",
	"TXT_WOL_CG_RAGAME",
	"TXT_WOL_CG_CSGAME",
	"TXT_WOL_CG_AMGAME",
	"TXT_WOL_NEEDCOUNTERSTRIKE",
	"TXT_WOL_NEEDAFTERMATH",
	"TXT_WOL_TTIP_CHANLIST_CHAT",
	"TXT_WOL_TTIP_CHANLIST_LOBBY",
	"TXT_WOL_TTIP_REDALERT",
	"TXT_WOL_TTIP_COUNTERSTRIKE",
	"TXT_WOL_TTIP_AFTERMATH",
	"TXT_WOL_TTIP_CHANLIST_RAGAME",
	"TXT_WOL_TTIP_CHANLIST_GAME",
	"TXT_WOL_TTIP_PRIVATEGAME",
	"TXT_WOL_TTIP_TOURNAMENTGAME",
	"TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE",
	"TXT_WOL_TOURNAMENTPLAYERLIMIT",
	"TXT_WOL_PRIVATEPASSWORD",
	"TXT_WOL_RULESMISMATCH",
	"TXT_WOL_STARTTIMEOUT",
	"TXT_WOL_CANCELGAME",
	"TXT_WOL_PATCHQUESTION",
	"TXT_WOL_DOWNLOADING",
	"TXT_WOL_DOWNLOADERROR",
	"TXT_WOL_DOWNLOADBYTES",
	"TXT_WOL_DOWNLOADTIME",
	"TXT_WOL_DOWNLOADRESUMED",
	"TXT_WOL_DOWNLOADCONNECTING",
	"TXT_WOL_DOWNLOADLOCATING",
	"TXT_WOL_DOWNLOADDOWNLOADING",
	"TXT_WOL_DOWNLOADEXITWARNING",
	"TXT_WOL_HELPSHELL",
	"TXT_WOL_LADDERSHELL",
	"TXT_WOL_WEBREGISTRATIONSHELL",
	"TXT_WOL_GAMEADVERTSHELL",
	"TXT_WOL_USERLIST",
	"TXT_WOL_NOUSERLIST",
	"TXT_WOL_STARTCANCELLED",
	"TXT_WOL_CANTCREATEHERE",
	"TXT_WOL_WOLAPIGONE",
	"TXT_WOL_WOLAPIREINIT",
	"TXT_WOL_NOTPAGED",
	"TXT_WOL_SCENARIONAMEWAIT",
	"TXT_WOL_BACK",
	"TXT_WOL_AMDISCNEEDED",
	"TXT_WOL_CONFIRMLOGOUT",
	"TXT_WOL_PROPOSE_DRAW",
	"TXT_WOL_RETRACT_DRAW",
	"TXT_WOL_ACCEPT_DRAW",
	"TXT_WOL_PROPOSE_DRAW_CONFIRM",
	"TXT_WOL_ACCEPT_DRAW_CONFIRM",
	"TXT_WOL_DRAW_PROPOSED_LOCAL",
	"TXT_WOL_DRAW_PROPOSED_OTHER",
	"TXT_WOL_DRAW_RETRACTED_LOCAL",
	"TXT_WOL_DRAW_RETRACTED_OTHER",
	"TXT_WOL_DRAW",
	"TXT_WOL_CANTLAUNCHBROWSER",
	"TXT_WOL_CHANNELFULL",
	"TXT_WOL_CHANNELTYPE_TOP",
	"TXT_WOL_CHANNELTYPE_OFFICIALCHAT",
	"TXT_WOL_CHANNELTYPE_USERCHAT",
	"TXT_WOL_CHANNELTYPE_GAMES",
	"TXT_WOL_CHANNELTYPE_LOADING",
	"TXT_WOL_CHANNELTYPE_LOBBIES",
	"TXT_WOL_FINDINGLOBBY",
	"TXT_WOL_PRIVATETOMULTIPLE",
	"TXT_WOL_PRIVATETO",
	"TXT_WOL_CS_MISSIONS",
	"TXT_WOL_AM_MISSIONS",
	"TXT_WOL_CANTSQUELCHSELF",
	"TXT_WOL_SLOWUNITBUILD",
	"TXT_WOL_THEGAMEHOST",
	"TXT_WOL_TTIP_RANKRA",
	"TXT_WOL_TTIP_RANKAM",
	"TXT_WOL_OPTRANKAM",
	"TXT_WOL_CANCELMEANSFORFEIT",
	"TXT_WOL_DLLERROR_GETIE3",
	"TXT_WOL_DLLERROR_CALLUS",
	"TXT_WOL_PRIVATE",
};

int const kCount = int(sizeof(kTable) / sizeof(kTable[0]));

} // namespace

int main() {
	int index = 0;

	std::printf("==> the table has 187 entries\n");
	check_eq(187, sizeof(kTable) / sizeof(kTable[0]), "the C++ table", index++);
	// The declaration `extern const char name[]` is an incomplete type, so the
	// harness cannot `sizeof` it; the source defines each name as
	// `const char name[] = "...";`, and the declared length is the literal's.
	check_eq(9, (long)sizeof("Internet"), "a declared entry's length", index++);
	check_eq(kCount, cnc_wolstrng_count(), "the Rust table", index++);

	std::printf("==> every entry, name and text, agrees\n");
	for (int i = 0; i < kCount; i++) {
		check_str(kTable[i].name, cnc_wolstrng_name(i), "the identifier", i);
		check_str(kTable[i].text, cnc_wolstrng_text(i), "the message", i);
		check_eq((long)std::strlen(kTable[i].text), cnc_wolstrng_len(i),
		         "the message length", i);
		check(kTable[i].text[std::strlen(kTable[i].text)] == '\0',
		      "the shipped message is NUL-terminated", i);
	}

	std::printf("==> every declared array is its message plus the NUL\n");
	for (int i = 0; i < kCount; i++) {
		check_eq(kLength[i], cnc_wolstrng_capacity(i),
		         "the declared array length", i);
		check_eq((long)std::strlen(kTable[i].text) + 1, kLength[i],
		         "the C++ length is the message plus the NUL", i);
	}

	std::printf("==> the table is in the source's order, not the header's\n");
	{
		// The header's order differs, and the translator must not follow it.
		// Measured: the source defines `TXT_WOL_GAMECHANNELS` 24th and the
		// header declares it 64th, and it declares `TXT_WOL_TOPLEVELTITLE`
		// 104th while the source defines it 21st.
		int headerGames = -1;
		int headerTop = -1;
		for (int i = 0; i < kCount; i++) {
			if (std::strcmp(kHeaderOrder[i], "TXT_WOL_GAMECHANNELS") == 0) {
				headerGames = i;
			}
			if (std::strcmp(kHeaderOrder[i], "TXT_WOL_TOPLEVELTITLE") == 0) {
				headerTop = i;
			}
		}
		check_eq(63, headerGames, "the header declares Game Channels 64th",
		         index++);
		check_eq(103, headerTop, "and the top-level title 104th", index++);
		check(std::strcmp(kTable[23].name, "TXT_WOL_GAMECHANNELS") == 0,
		      "the source defines Game Channels 24th", index++);
		check(std::strcmp(kTable[20].name, "TXT_WOL_TOPLEVELTITLE") == 0,
		      "and the top-level title 21st", index++);
		check(std::strcmp(kHeaderOrder[0], kTable[0].name) == 0,
		      "the first entry is the same in both orders", index++);
		check(std::strcmp(kHeaderOrder[kCount - 1], kTable[kCount - 1].name) == 0,
		      "and so is the last", index++);
	}

	std::printf("==> the whole array, terminator included, is byte-identical\n");
	for (int i = 0; i < kCount; i++) {
		int const capacity = cnc_wolstrng_capacity(i);
		char const *r = cnc_wolstrng_bytes(i);
		check_eq(capacity, (long)std::strlen(kTable[i].text) + 1,
		         "the byte count", i);
		check(std::memcmp(kTable[i].text, r, (size_t)capacity) == 0,
		      "the bytes including the NUL", i);
	}

	std::printf("==> the two format edges, read off the source\n");
	{
		// The two below are the messages whose spelling a first reading gets
		// wrong; both indexes are source order, not the header's.
		check_str("Received %i bytes out of %i. (%i%%%%)",
		          cnc_wolstrng_text(132), "the download byte count", index++);
		// Measured: 37 bytes before the NUL -- the three `%i` markers and the
		// four `%` characters of `(%i%%%%)` are all part of the array.
		check_eq(37, cnc_wolstrng_len(132), "the message length", index++);
		check_str("Users   %i", cnc_wolstrng_text(143),
		          "the user-list header has three spaces", index++);
		check_eq(10, cnc_wolstrng_len(143), "Users + 3 spaces + %i + NUL",
		         index++);
		// The four `%` characters in the source print as two percent signs.
		int percent = 0;
		for (char const *p = kTable[132].text; *p; p++) {
			if (*p == '%') percent++;
		}
		// Measured: seven. Three `%i` markers and the four `%` characters of
		// `(%i%%%%)`; the printed text is `(%i%%)`.
		check_eq(7, percent, "seven percent characters: %i, %i, %i, %%%%",
		         index++);
	}

	std::printf("==> the shipped language is English\n");
	{
		// The German arm says "Verbinden" and the French "Se connecter". The
		// shipped build defines ENGLISH, so neither is in the table.
		check_str("Connect", cnc_wolstrng_text(2), "the connect button", index++);
		check(std::strcmp("Verbinden", cnc_wolstrng_text(2)) != 0,
		      "not the German spelling", index++);
		check(std::strcmp("Se connecter", cnc_wolstrng_text(2)) != 0,
		      "not the French spelling", index++);
	}

	std::printf("==> the out-of-range edges answer null\n");
	{
		check(cnc_wolstrng_name(187) == nullptr, "the name one past the end",
		      index++);
		check(cnc_wolstrng_text(187) == nullptr, "the text one past the end",
		      index++);
		check(cnc_wolstrng_len(187) == -1, "the length one past the end",
		      index++);
		check(cnc_wolstrng_name(-1) == nullptr, "a negative index", index++);
	}

	std::printf("==> the entries the first reading got wrong are pinned\n");
	{
		// `.. <back to top>` and `.. <back>` are different messages; a prefix
		// comparison would confuse them.
		check(std::strcmp(kTable[35].text, kTable[36].text) != 0,
		      "the two back entries differ", index++);
		check_str(".. <back to top>", cnc_wolstrng_text(35),
		          "the top entry", index++);
		check_str(".. <back>", cnc_wolstrng_text(36), "the back entry", index++);
		// The tooltips carry their leading and trailing spaces: they are drawn
		// inset, and the space is part of the message.
		check_eq(' ', kTable[85].text[0], "the ban tooltip starts with a space",
		         index++);
		check_eq(' ', kTable[85].text[std::strlen(kTable[85].text) - 1],
		         "and ends with one", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
