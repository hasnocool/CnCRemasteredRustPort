extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut TXT_WOL_INTERNETBUTTON_0: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Internet\0") });
pub static mut TXT_WOL_ERRORMESSAGE_1: std::cell::LazyCell<[libc::c_char; 62]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Unexpected error occurred communicating with Westwood Online.\0")
    });
pub static mut TXT_WOL_CONNECT_2: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Connect\0") });
pub static mut TXT_WOL_LOGINDIALOG_3: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Westwood Online Login\0") });
pub static mut TXT_WOL_NAME_4: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Nickname\0") });
pub static mut TXT_WOL_PASSWORD_5: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password\0") });
pub static mut TXT_WOL_SAVELOGIN_6: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Save\0") });
pub static mut TXT_WOL_LOGINCANCEL_7: std::cell::LazyCell<[libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Login cancelled.\0") });
pub static mut TXT_WOL_MISSINGNAME_8: std::cell::LazyCell<[libc::c_char; 34]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Please enter your login nickname.\0")
    });
pub static mut TXT_WOL_MISSINGPASSWORD_9: std::cell::LazyCell<[libc::c_char; 34]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Please enter your login password.\0")
    });
pub static mut TXT_WOL_CANTSAVENICK_10: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Error saving nickname/password.\0")
    });
pub static mut TXT_WOL_NICKINUSE_11: std::cell::LazyCell<[libc::c_char; 48]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"That nickname is in use. Please select another.\0")
    });
pub static mut TXT_WOL_BADPASS_12: std::cell::LazyCell<[libc::c_char; 36]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Invalid password for this nickname.\0")
    });
pub static mut TXT_WOL_TIMEOUT_13: std::cell::LazyCell<[libc::c_char; 41]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Connection to Westwood Online timed out.\0")
    });
pub static mut TXT_WOL_CONNECTING_14: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Connecting to Westwood Online...\0")
    });
pub static mut TXT_WOL_CANTCONNECT_15: std::cell::LazyCell<[libc::c_char; 51]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Could not establish connection to Westwood Online.\0")
    });
pub static mut TXT_WOL_ATTEMPTLOGIN_16: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Logging in...\0") });
pub static mut TXT_WOL_ATTEMPTLOGOUT_17: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Logging out...\0") });
pub static mut TXT_WOL_ERRORLOGOUT_18: std::cell::LazyCell<[libc::c_char; 47]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Terminating connection with Westwood Online...\0")
    });
pub static mut TXT_WOL_WAIT_19: std::cell::LazyCell<[libc::c_char; 53]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Please wait... communicating with Westwood Online...\0")
    });
pub static mut TXT_WOL_TOPLEVELTITLE_103: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Westwood Online\0") });
pub static mut TXT_WOL_OFFICIALCHAT_20: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Official Chat\0") });
pub static mut TXT_WOL_USERCHAT_21: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"User Chat\0") });
pub static mut TXT_WOL_GAMECHANNELS_63: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Game Channels\0") });
pub static mut TXT_WOL_REDALERTLOBBIES_102: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Red Alert Lobbies\0") });
pub static mut TXT_WOL_CHANNELLISTLOADING_64: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"...downloading...\0") });
pub static mut TXT_WOL_YOURENOTINCHANNEL_22: std::cell::LazyCell<[libc::c_char; 41]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You are not currently in a chat channel.\0")
    });
pub static mut TXT_WOL_ACTION_23: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Action\0") });
pub static mut TXT_WOL_JOIN_24: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Join\0") });
pub static mut TXT_WOL_CANTCREATEINCHANNEL_25: std::cell::LazyCell<[libc::c_char; 60]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You can\'t create a new channel until you exit this channel.\0")
    });
pub static mut TXT_WOL_NEWSOMETHING_26: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"New\0") });
pub static mut TXT_WOL_CREATECHANNELTITLE_27: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Create Channel\0") });
pub static mut TXT_WOL_CREATECHANNELPROMPT_28: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Channel Name: \0") });
pub static mut TXT_WOL_PASSPROMPT_29: std::cell::LazyCell<[libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password: \0") });
pub static mut TXT_WOL_OPTIONALPASSPROMPT_30: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password (optional): \0") });
pub static mut TXT_WOL_CHANNEL_TOP_31: std::cell::LazyCell<[libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b".. <back to top>\0") });
pub static mut TXT_WOL_CHANNEL_BACK_32: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b".. <back>\0") });
pub static mut TXT_WOL_YOUJOINED_33: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You have joined the %s channel.\0")
    });
pub static mut TXT_WOL_YOUJOINEDGAME_34: std::cell::LazyCell<[libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"You have joined %s\'s game.\0") });
pub static mut TXT_WOL_YOUCREATEDGAME_35: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"New game created.\0") });
pub static mut TXT_WOL_YOUJOINEDLOBBY_36: std::cell::LazyCell<[libc::c_char; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You have entered the %s lobby.\0")
    });
pub static mut TXT_WOL_YOULEFT_37: std::cell::LazyCell<[libc::c_char; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You have left the %s channel.\0")
    });
pub static mut TXT_WOL_YOULEFTLOBBY_38: std::cell::LazyCell<[libc::c_char; 28]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"You have left the %s lobby.\0") });
pub static mut TXT_WOL_JOINPRIVATETITLE_39: std::cell::LazyCell<[libc::c_char; 21]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Join Private Channel\0") });
pub static mut TXT_WOL_JOINPRIVATEPROMPT_40: std::cell::LazyCell<[libc::c_char; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Enter Channel Password: \0") });
pub static mut TXT_WOL_BADCHANKEY_41: std::cell::LazyCell<[libc::c_char; 28]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Incorrect channel password.\0") });
pub static mut TXT_WOL_PAGELOCATE_42: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Page/Locate\0") });
pub static mut TXT_WOL_USERNAMEPROMPT_43: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"User Name: \0") });
pub static mut TXT_WOL_PAGE_44: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Page\0") });
pub static mut TXT_WOL_LOCATE_45: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Locate\0") });
pub static mut TXT_WOL_LOCATING_46: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Locating %s...\0") });
pub static mut TXT_WOL_FIND_NOTHERE_47: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"The specified user name does not exist.\0")
    });
pub static mut TXT_WOL_FIND_NOCHAN_48: std::cell::LazyCell<[libc::c_char; 50]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"The specified user is currently not in a channel.\0")
    });
pub static mut TXT_WOL_FIND_OFF_49: std::cell::LazyCell<[libc::c_char; 49]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"The specified user has disabled find capability.\0")
    });
pub static mut TXT_WOL_FOUNDIN_50: std::cell::LazyCell<[libc::c_char; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"User found in the %s channel.\0")
    });
pub static mut TXT_WOL_PAGEMESSAGETITLE_51: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Page User\0") });
pub static mut TXT_WOL_PAGEMESSAGEPROMPT_52: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Message to Send: \0") });
pub static mut TXT_WOL_PAGING_53: std::cell::LazyCell<[libc::c_char; 13]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Paging %s...\0") });
pub static mut TXT_WOL_PAGE_NOTHERE_54: std::cell::LazyCell<[libc::c_char; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"The specified user is not logged in.\0")
    });
pub static mut TXT_WOL_PAGE_OFF_55: std::cell::LazyCell<[libc::c_char; 49]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"The specified user has disabled page capability.\0")
    });
pub static mut TXT_WOL_ONPAGE_56: std::cell::LazyCell<[libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Page from %s: %s\0") });
pub static mut TXT_WOL_WASPAGED_57: std::cell::LazyCell<[libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s was successfully paged.\0") });
pub static mut TXT_WOL_ONLYOWNERCANKICK_58: std::cell::LazyCell<[libc::c_char; 43]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Only the channel owner can kick users out.\0")
    });
pub static mut TXT_WOL_USERKICKEDUSER_59: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s kicked %s out of the channel.\0")
    });
pub static mut TXT_WOL_USERKICKEDYOU_60: std::cell::LazyCell<[libc::c_char; 42]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You were kicked out of the channel by %s.\0")
    });
pub static mut TXT_WOL_NOONETOKICK_61: std::cell::LazyCell<[libc::c_char; 41]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Select the user(s) you wish to kick out.\0")
    });
pub static mut TXT_WOL_USERWASBANNED_62: std::cell::LazyCell<[libc::c_char; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s has been banned from the channel.\0")
    });
pub static mut TXT_WOL_CREATEPRIVGAMETITLE_65: std::cell::LazyCell<[libc::c_char; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Create Private Game\0") });
pub static mut TXT_WOL_YOUREBANNED_66: std::cell::LazyCell<[libc::c_char; 47]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You\'ve been banned from entering this channel.\0")
    });
pub static mut TXT_WOL_PLAYERLEFTGAME_67: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s has left the game.\0") });
pub static mut TXT_WOL_PLAYERJOINEDGAME_68: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s has joined the game.\0") });
pub static mut TXT_WOL_YOUWEREKICKEDFROMGAME_69: std::cell::LazyCell<[libc::c_char; 36]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You\'ve been kicked out of the game.\0")
    });
pub static mut TXT_WOL_PERSONALWINLOSSRECORD_70: std::cell::LazyCell<[libc::c_char; 54]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s. Red Alert: Ranked %u. Won %u. Lost %u. Points %u.\0")
    });
pub static mut TXT_WOL_PERSONALWINLOSSRECORDAM_71: std::cell::LazyCell<[libc::c_char; 54]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s. Aftermath: Ranked %u. Won %u. Lost %u. Points %u.\0")
    });
pub static mut TXT_WOL_USERRANK_72: std::cell::LazyCell<[libc::c_char; 13]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s (Rank %u)\0") });
pub static mut TXT_WOL_USERHOUSE_73: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s <%s>\0") });
pub static mut TXT_WOL_USERRANKHOUSE_74: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s (Rank %u) <%s>\0") });
pub static mut TXT_WOL_STARTBUTTON_75: std::cell::LazyCell<[libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Start\0") });
pub static mut TXT_WOL_ACCEPTBUTTON_76: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Accept\0") });
pub static mut TXT_WOL_HOSTLEFTGAME_77: std::cell::LazyCell<[libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"%s has cancelled the game.\0") });
pub static mut TXT_WOL_WAITINGTOSTART_78: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Launching game...\0") });
pub static mut TXT_WOL_TTIP_DISCON_79: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Leave Westwood Online \0") });
pub static mut TXT_WOL_TTIP_LEAVE_80: std::cell::LazyCell<[libc::c_char; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Leave the channel you are in \0")
    });
pub static mut TXT_WOL_TTIP_REFRESH_81: std::cell::LazyCell<[libc::c_char; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Refresh current channel list \0")
    });
pub static mut TXT_WOL_TTIP_SQUELCH_82: std::cell::LazyCell<[libc::c_char; 47]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Enable/disable incoming message from user(s) \0")
    });
pub static mut TXT_WOL_TTIP_BAN_83: std::cell::LazyCell<[libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Ban user(s) from channel \0") });
pub static mut TXT_WOL_TTIP_KICK_84: std::cell::LazyCell<[libc::c_char; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Kick user(s) out of channel \0")
    });
pub static mut TXT_WOL_TTIP_FINDPAGE_85: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Find or page a user \0") });
pub static mut TXT_WOL_TTIP_OPTIONS_86: std::cell::LazyCell<[libc::c_char; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Set Westwood Online options \0")
    });
pub static mut TXT_WOL_TTIP_LADDER_87: std::cell::LazyCell<[libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Browse Red Alert ladders \0") });
pub static mut TXT_WOL_TTIP_HELP_88: std::cell::LazyCell<[libc::c_char; 28]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Show Westwood Online help \0") });
pub static mut TXT_WOL_TTIP_START_89: std::cell::LazyCell<[libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Start the game \0") });
pub static mut TXT_WOL_TTIP_ACCEPT_90: std::cell::LazyCell<[libc::c_char; 35]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Accept the current game settings \0")
    });
pub static mut TXT_WOL_TTIP_EXPANDLIST_91: std::cell::LazyCell<[libc::c_char; 23]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Expand/contract list \0") });
pub static mut TXT_WOL_TTIP_CANCELGAME_92: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Go back a level \0") });
pub static mut TXT_WOL_TTIP_JOIN_93: std::cell::LazyCell<[libc::c_char; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Join a chat or game channel \0")
    });
pub static mut TXT_WOL_TTIP_BACK_94: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Go back a level \0") });
pub static mut TXT_WOL_TTIP_CREATE_95: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Create a new chat/game channel \0")
    });
pub static mut TXT_WOL_TTIP_ACTION_96: std::cell::LazyCell<[libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" Action message \0") });
pub static mut TXT_WOL_OPTFIND_97: std::cell::LazyCell<[libc::c_char; 21]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Let others FIND you.\0") });
pub static mut TXT_WOL_OPTPAGE_98: std::cell::LazyCell<[libc::c_char; 21]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Let others PAGE you.\0") });
pub static mut TXT_WOL_OPTLANGUAGE_99: std::cell::LazyCell<[libc::c_char; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Filter out bad language.\0") });
pub static mut TXT_WOL_OPTGAMESCOPE_100: std::cell::LazyCell<[libc::c_char; 29]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Show local lobby games only.\0") });
pub static mut TXT_WOL_CHANNELGONE_104: std::cell::LazyCell<[libc::c_char; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Channel no longer exists.\0") });
pub static mut TXT_WOL_CG_TITLE_105: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Create Game\0") });
pub static mut TXT_WOL_CG_PLAYERS_106: std::cell::LazyCell<[libc::c_char; 13]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Players:  %i\0") });
pub static mut TXT_WOL_CG_TOURNAMENT_107: std::cell::LazyCell<[libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Tournament\0") });
pub static mut TXT_WOL_CG_PRIVACY_108: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Private\0") });
pub static mut TXT_WOL_CG_RAGAME_109: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Red Alert game\0") });
pub static mut TXT_WOL_CG_CSGAME_110: std::cell::LazyCell<[libc::c_char; 19]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Counterstrike game\0") });
pub static mut TXT_WOL_CG_AMGAME_111: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Aftermath game\0") });
pub static mut TXT_WOL_NEEDCOUNTERSTRIKE_112: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Sorry, you must have Counterstrike installed to play this game.\0")
    });
pub static mut TXT_WOL_NEEDAFTERMATH_113: std::cell::LazyCell<[libc::c_char; 60]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Sorry, you must have Aftermath installed to play this game.\0")
    });
pub static mut TXT_WOL_TTIP_CHANLIST_CHAT_114: std::cell::LazyCell<[libc::c_char; 59]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to join the \'%s\' channel (%i current users). \0")
    });
pub static mut TXT_WOL_TTIP_CHANLIST_LOBBY_115: std::cell::LazyCell<[libc::c_char; 57]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to join the \'%s\' lobby (%i current users). \0")
    });
pub static mut TXT_WOL_TTIP_REDALERT_116: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Red Alert\0") });
pub static mut TXT_WOL_TTIP_COUNTERSTRIKE_117: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Counterstrike\0") });
pub static mut TXT_WOL_TTIP_AFTERMATH_118: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Aftermath\0") });
pub static mut TXT_WOL_TTIP_CHANLIST_RAGAME_119: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" %s game (%i players of a maximum %i). \0")
    });
pub static mut TXT_WOL_TTIP_CHANLIST_GAME_120: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" %s game (%i players). \0") });
pub static mut TXT_WOL_TTIP_PRIVATEGAME_121: std::cell::LazyCell<[libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"(Private) \0") });
pub static mut TXT_WOL_TTIP_TOURNAMENTGAME_122: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"(Tournament) \0") });
pub static mut TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to view %s games. \0")
    });
pub static mut TXT_WOL_TOURNAMENTPLAYERLIMIT_124: std::cell::LazyCell<[libc::c_char; 43]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Tournament games must be two player games.\0")
    });
pub static mut TXT_WOL_PRIVATEPASSWORD_125: std::cell::LazyCell<[libc::c_char; 13]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password: %s\0") });
pub static mut TXT_WOL_RULESMISMATCH_126: std::cell::LazyCell<[libc::c_char; 43]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Your game is incompatible with the host\'s!\0")
    });
pub static mut TXT_WOL_STARTTIMEOUT_127: std::cell::LazyCell<[libc::c_char; 61]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Timed out waiting for guest responses! Game start cancelled.\0")
    });
pub static mut TXT_WOL_STARTCANCELLED_145: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Game start cancelled.\0") });
pub static mut TXT_WOL_CANCELGAME_128: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Back\0") });
pub static mut TXT_WOL_PATCHQUESTION_129: std::cell::LazyCell<[libc::c_char; 79]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"An update patch is required for Internet play. Do you want to download it now?\0",
        )
    });
pub static mut TXT_WOL_DOWNLOADING_130: std::cell::LazyCell<[libc::c_char; 23]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Download file %i of %i\0") });
pub static mut TXT_WOL_DOWNLOADERROR_131: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"An error occurred during file download.\0")
    });
pub static mut TXT_WOL_DOWNLOADBYTES_132: std::cell::LazyCell<[libc::c_char; 38]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Received %i bytes out of %i. (%i%%%%)\0")
    });
pub static mut TXT_WOL_DOWNLOADTIME_133: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Time Remaining: %i min. %i secs.\0")
    });
pub static mut TXT_WOL_DOWNLOADRESUMED_134: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s (Resumed after interruption.)\0")
    });
pub static mut TXT_WOL_DOWNLOADCONNECTING_135: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Status: Connecting...\0") });
pub static mut TXT_WOL_DOWNLOADLOCATING_136: std::cell::LazyCell<[libc::c_char; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Status: Locating file...\0") });
pub static mut TXT_WOL_DOWNLOADDOWNLOADING_137: std::cell::LazyCell<[libc::c_char; 23]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Status: Downloading...\0") });
pub static mut TXT_WOL_DOWNLOADEXITWARNING_138: std::cell::LazyCell<[libc::c_char; 82]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"Download complete! Red Alert will now restart in order to apply the update patch.\0",
        )
    });
pub static mut TXT_WOL_HELPSHELL_139: std::cell::LazyCell<[libc::c_char; 79]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for Westwood Online help?\0",
        )
    });
pub static mut TXT_WOL_LADDERSHELL_140: std::cell::LazyCell<[libc::c_char; 80]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for the Red Alert ladders?\0",
        )
    });
pub static mut TXT_WOL_WEBREGISTRATIONSHELL_141: std::cell::LazyCell<[libc::c_char; 89]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"No saved usernames found. Would you like to register a new username for Westwood Online?\0")
    });
pub static mut TXT_WOL_GAMEADVERTSHELL_142: std::cell::LazyCell<[libc::c_char; 79]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for information about %s?\0",
        )
    });
pub static mut TXT_WOL_USERLIST_143: std::cell::LazyCell<[libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Users   %i\0") });
pub static mut TXT_WOL_NOUSERLIST_144: std::cell::LazyCell<[libc::c_char; 19]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"(not in a channel)\0") });
pub static mut TXT_WOL_CANTCREATEHERE_146: std::cell::LazyCell<[libc::c_char; 54]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"To start a game, you have to be in a Red Alert lobby.\0")
    });
pub static mut TXT_WOL_WOLAPIGONE_147: std::cell::LazyCell<[libc::c_char; 45]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Connection to Westwood Online has been lost!\0")
    });
pub static mut TXT_WOL_WOLAPIREINIT_148: std::cell::LazyCell<[libc::c_char; 58]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Connection to Westwood Online was lost. Reinitializing...\0")
    });
pub static mut TXT_WOL_NOTPAGED_149: std::cell::LazyCell<[libc::c_char; 45]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Can\'t respond to page; no one has paged you.\0")
    });
pub static mut TXT_WOL_SCENARIONAMEWAIT_150: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"waiting for scenario...\0") });
pub static mut TXT_WOL_BACK_151: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Back\0") });
pub static mut TXT_WOL_AMDISCNEEDED_152: std::cell::LazyCell<[libc::c_char; 73]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"The Aftermath disk will be required for this game; please insert it now.\0",
        )
    });
pub static mut TXT_WOL_CONFIRMLOGOUT_153: std::cell::LazyCell<[libc::c_char; 48]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Are you sure you want to leave Westwood Online?\0")
    });
pub static mut TXT_WOL_PROPOSE_DRAW_154: std::cell::LazyCell<[libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Propose a Draw\0") });
pub static mut TXT_WOL_RETRACT_DRAW_155: std::cell::LazyCell<[libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Retract Draw Proposal\0") });
pub static mut TXT_WOL_ACCEPT_DRAW_156: std::cell::LazyCell<[libc::c_char; 21]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Accept Proposed Draw\0") });
pub static mut TXT_WOL_PROPOSE_DRAW_CONFIRM_157: std::cell::LazyCell<[libc::c_char; 41]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Are you sure you want to propose a draw?\0")
    });
pub static mut TXT_WOL_ACCEPT_DRAW_CONFIRM_158: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Are you sure you want to accept a draw?\0")
    });
pub static mut TXT_WOL_DRAW_PROPOSED_LOCAL_159: std::cell::LazyCell<[libc::c_char; 52]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You have proposed that the game be declared a draw.\0")
    });
pub static mut TXT_WOL_DRAW_PROPOSED_OTHER_160: std::cell::LazyCell<[libc::c_char; 50]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s has proposed that the game be declared a draw.\0")
    });
pub static mut TXT_WOL_DRAW_RETRACTED_LOCAL_161: std::cell::LazyCell<[libc::c_char; 41]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You have retracted your offer of a draw.\0")
    });
pub static mut TXT_WOL_DRAW_RETRACTED_OTHER_162: std::cell::LazyCell<[libc::c_char; 38]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"%s has retracted the offer of a draw.\0")
    });
pub static mut TXT_WOL_DRAW_163: std::cell::LazyCell<[libc::c_char; 19]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"The Game is a Draw\0") });
pub static mut TXT_WOL_CANTLAUNCHBROWSER_164: std::cell::LazyCell<[libc::c_char; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Can\'t launch web browser to open %s!\0")
    });
pub static mut TXT_WOL_CHANNELFULL_165: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"That chat/game channel is full.\0")
    });
pub static mut TXT_WOL_CHANNELTYPE_TOP_166: std::cell::LazyCell<[libc::c_char; 38]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to go to the top level. \0")
    });
pub static mut TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167: std::cell::LazyCell<[libc::c_char; 57]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to go to the official chat channels level. \0")
    });
pub static mut TXT_WOL_CHANNELTYPE_USERCHAT_168: std::cell::LazyCell<[libc::c_char; 53]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to go to the user chat channels level. \0")
    });
pub static mut TXT_WOL_CHANNELTYPE_GAMES_169: std::cell::LazyCell<[libc::c_char; 48]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to go to the game channels level. \0")
    });
pub static mut TXT_WOL_CHANNELTYPE_LOADING_170: std::cell::LazyCell<[libc::c_char; 52]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Loading list from Westwood Online, please wait... \0")
    });
pub static mut TXT_WOL_CHANNELTYPE_LOBBIES_171: std::cell::LazyCell<[libc::c_char; 42]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Doubleclick to go to the lobbies level. \0")
    });
pub static mut TXT_WOL_FINDINGLOBBY_172: std::cell::LazyCell<[libc::c_char; 48]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Connected - finding available lobby to enter...\0")
    });
pub static mut TXT_WOL_PRIVATETOMULTIPLE_173: std::cell::LazyCell<[libc::c_char; 29]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"<Private to multiple users>:\0") });
pub static mut TXT_WOL_PRIVATETO_174: std::cell::LazyCell<[libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Private to\0") });
pub static mut TXT_WOL_CS_MISSIONS_175: std::cell::LazyCell<[libc::c_char; 23]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Counterstrike Missions\0") });
pub static mut TXT_WOL_AM_MISSIONS_176: std::cell::LazyCell<[libc::c_char; 19]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Aftermath Missions\0") });
pub static mut TXT_WOL_CANTSQUELCHSELF_177: std::cell::LazyCell<[libc::c_char; 49]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"You cannot disable viewing of your own messages!\0")
    });
pub static mut TXT_WOL_OPTTITLE_101: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Westwood Online Options\0") });
pub static mut TXT_WOL_SLOWUNITBUILD_178: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Slow Unit Build\0") });
pub static mut TXT_WOL_THEGAMEHOST_179: std::cell::LazyCell<[libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"The game host\0") });
pub static mut TXT_WOL_TTIP_RANKRA_180: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Show Red Alert ladder rankings \0")
    });
pub static mut TXT_WOL_TTIP_RANKAM_181: std::cell::LazyCell<[libc::c_char; 33]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b" Show Aftermath ladder rankings \0")
    });
pub static mut TXT_WOL_OPTRANKAM_182: std::cell::LazyCell<[libc::c_char; 47]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Show Aftermath rankings (instead of Red Alert)\0")
    });
pub static mut TXT_WOL_CANCELMEANSFORFEIT_183: std::cell::LazyCell<[libc::c_char; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b" (AND FORFEIT THE GAME)\0") });
pub static mut TXT_WOL_DLLERROR_GETIE3_184: std::cell::LazyCell<[libc::c_char; 115]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"Your version of Windows is out of date. Please upgrade to Windows SP1, or install Internet Explorer 3.0 or higher.\0")
    });
pub static mut TXT_WOL_DLLERROR_CALLUS_185: std::cell::LazyCell<[libc::c_char; 77]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"An unexpected error has occurred. Please contact Westwood technical support.\0",
        )
    });
pub static mut TXT_WOL_PRIVATE_186: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"<private>\0") });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TXT_WOL_INTERNETBUTTON_0);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ERRORMESSAGE_1);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CONNECT_2);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_LOGINDIALOG_3);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NAME_4);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PASSWORD_5);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_SAVELOGIN_6);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_LOGINCANCEL_7);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_MISSINGNAME_8);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_MISSINGPASSWORD_9);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTSAVENICK_10);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NICKINUSE_11);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_BADPASS_12);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TIMEOUT_13);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CONNECTING_14);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTCONNECT_15);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ATTEMPTLOGIN_16);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ATTEMPTLOGOUT_17);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ERRORLOGOUT_18);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WAIT_19);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TOPLEVELTITLE_103);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OFFICIALCHAT_20);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERCHAT_21);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_GAMECHANNELS_63);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_REDALERTLOBBIES_102);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELLISTLOADING_64);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOURENOTINCHANNEL_22);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ACTION_23);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_JOIN_24);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTCREATEINCHANNEL_25);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NEWSOMETHING_26);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CREATECHANNELTITLE_27);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CREATECHANNELPROMPT_28);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PASSPROMPT_29);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTIONALPASSPROMPT_30);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNEL_TOP_31);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNEL_BACK_32);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUJOINED_33);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUJOINEDGAME_34);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUCREATEDGAME_35);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUJOINEDLOBBY_36);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOULEFT_37);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOULEFTLOBBY_38);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_JOINPRIVATETITLE_39);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_JOINPRIVATEPROMPT_40);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_BADCHANKEY_41);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGELOCATE_42);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERNAMEPROMPT_43);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGE_44);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_LOCATE_45);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_LOCATING_46);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_FIND_NOTHERE_47);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_FIND_NOCHAN_48);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_FIND_OFF_49);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_FOUNDIN_50);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGEMESSAGETITLE_51);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGEMESSAGEPROMPT_52);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGING_53);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGE_NOTHERE_54);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PAGE_OFF_55);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ONPAGE_56);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WASPAGED_57);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ONLYOWNERCANKICK_58);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERKICKEDUSER_59);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERKICKEDYOU_60);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NOONETOKICK_61);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERWASBANNED_62);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CREATEPRIVGAMETITLE_65);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUREBANNED_66);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PLAYERLEFTGAME_67);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PLAYERJOINEDGAME_68);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_YOUWEREKICKEDFROMGAME_69);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PERSONALWINLOSSRECORD_70);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PERSONALWINLOSSRECORDAM_71);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERRANK_72);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERHOUSE_73);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERRANKHOUSE_74);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_STARTBUTTON_75);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ACCEPTBUTTON_76);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_HOSTLEFTGAME_77);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WAITINGTOSTART_78);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_DISCON_79);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_LEAVE_80);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_REFRESH_81);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_SQUELCH_82);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_BAN_83);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_KICK_84);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_FINDPAGE_85);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_OPTIONS_86);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_LADDER_87);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_HELP_88);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_START_89);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_ACCEPT_90);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_EXPANDLIST_91);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CANCELGAME_92);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_JOIN_93);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_BACK_94);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CREATE_95);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_ACTION_96);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTFIND_97);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTPAGE_98);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTLANGUAGE_99);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTGAMESCOPE_100);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELGONE_104);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_TITLE_105);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_PLAYERS_106);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_TOURNAMENT_107);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_PRIVACY_108);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_RAGAME_109);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_CSGAME_110);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CG_AMGAME_111);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NEEDCOUNTERSTRIKE_112);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NEEDAFTERMATH_113);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CHANLIST_CHAT_114);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CHANLIST_LOBBY_115);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_REDALERT_116);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_COUNTERSTRIKE_117);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_AFTERMATH_118);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CHANLIST_RAGAME_119);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CHANLIST_GAME_120);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_PRIVATEGAME_121);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_TOURNAMENTGAME_122);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TOURNAMENTPLAYERLIMIT_124);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PRIVATEPASSWORD_125);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_RULESMISMATCH_126);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_STARTTIMEOUT_127);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_STARTCANCELLED_145);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANCELGAME_128);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PATCHQUESTION_129);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADING_130);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADERROR_131);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADBYTES_132);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADTIME_133);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADRESUMED_134);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADCONNECTING_135);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADLOCATING_136);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADDOWNLOADING_137);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DOWNLOADEXITWARNING_138);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_HELPSHELL_139);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_LADDERSHELL_140);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WEBREGISTRATIONSHELL_141);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_GAMEADVERTSHELL_142);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_USERLIST_143);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NOUSERLIST_144);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTCREATEHERE_146);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WOLAPIGONE_147);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_WOLAPIREINIT_148);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_NOTPAGED_149);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_SCENARIONAMEWAIT_150);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_BACK_151);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_AMDISCNEEDED_152);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CONFIRMLOGOUT_153);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PROPOSE_DRAW_154);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_RETRACT_DRAW_155);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ACCEPT_DRAW_156);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PROPOSE_DRAW_CONFIRM_157);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_ACCEPT_DRAW_CONFIRM_158);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DRAW_PROPOSED_LOCAL_159);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DRAW_PROPOSED_OTHER_160);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DRAW_RETRACTED_LOCAL_161);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DRAW_RETRACTED_OTHER_162);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DRAW_163);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTLAUNCHBROWSER_164);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELFULL_165);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_TOP_166);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_USERCHAT_168);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_GAMES_169);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_LOADING_170);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CHANNELTYPE_LOBBIES_171);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_FINDINGLOBBY_172);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PRIVATETOMULTIPLE_173);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PRIVATETO_174);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CS_MISSIONS_175);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_AM_MISSIONS_176);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANTSQUELCHSELF_177);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTTITLE_101);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_SLOWUNITBUILD_178);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_THEGAMEHOST_179);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_RANKRA_180);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_TTIP_RANKAM_181);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_OPTRANKAM_182);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_CANCELMEANSFORFEIT_183);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DLLERROR_GETIE3_184);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_DLLERROR_CALLUS_185);
    std::cell::LazyCell::force(&*&raw const TXT_WOL_PRIVATE_186);
}
