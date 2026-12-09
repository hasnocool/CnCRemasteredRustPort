extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE01: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE02: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE03: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE04: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE05: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE06: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE07: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE08: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE09: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 12;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 13;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 14;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 15;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 16;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 17;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 18;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 19;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 20;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 21;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 22;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 23;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 24;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 25;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 26;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 27;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 28;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 29;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 30;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 31;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 32;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 33;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 34;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 35;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 36;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 37;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 38;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 39;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 40;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 41;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 42;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 43;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 44;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 45;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 46;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 47;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 48;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 49;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 56;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 57;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 58;
pub const TemplateType_TEMPLATE_SHORECLIFF01: TemplateType = 59;
pub const TemplateType_TEMPLATE_SHORECLIFF02: TemplateType = 60;
pub const TemplateType_TEMPLATE_SHORECLIFF03: TemplateType = 61;
pub const TemplateType_TEMPLATE_SHORECLIFF04: TemplateType = 62;
pub const TemplateType_TEMPLATE_SHORECLIFF05: TemplateType = 63;
pub const TemplateType_TEMPLATE_SHORECLIFF06: TemplateType = 64;
pub const TemplateType_TEMPLATE_SHORECLIFF07: TemplateType = 65;
pub const TemplateType_TEMPLATE_SHORECLIFF08: TemplateType = 66;
pub const TemplateType_TEMPLATE_SHORECLIFF09: TemplateType = 67;
pub const TemplateType_TEMPLATE_SHORECLIFF10: TemplateType = 68;
pub const TemplateType_TEMPLATE_SHORECLIFF11: TemplateType = 69;
pub const TemplateType_TEMPLATE_SHORECLIFF12: TemplateType = 70;
pub const TemplateType_TEMPLATE_SHORECLIFF13: TemplateType = 71;
pub const TemplateType_TEMPLATE_SHORECLIFF14: TemplateType = 72;
pub const TemplateType_TEMPLATE_SHORECLIFF15: TemplateType = 73;
pub const TemplateType_TEMPLATE_SHORECLIFF16: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORECLIFF17: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORECLIFF18: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORECLIFF19: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORECLIFF20: TemplateType = 78;
pub const TemplateType_TEMPLATE_SHORECLIFF21: TemplateType = 79;
pub const TemplateType_TEMPLATE_SHORECLIFF22: TemplateType = 80;
pub const TemplateType_TEMPLATE_SHORECLIFF23: TemplateType = 81;
pub const TemplateType_TEMPLATE_SHORECLIFF24: TemplateType = 82;
pub const TemplateType_TEMPLATE_SHORECLIFF25: TemplateType = 83;
pub const TemplateType_TEMPLATE_SHORECLIFF26: TemplateType = 84;
pub const TemplateType_TEMPLATE_SHORECLIFF27: TemplateType = 85;
pub const TemplateType_TEMPLATE_SHORECLIFF28: TemplateType = 86;
pub const TemplateType_TEMPLATE_SHORECLIFF29: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORECLIFF30: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORECLIFF31: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORECLIFF32: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORECLIFF33: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORECLIFF34: TemplateType = 92;
pub const TemplateType_TEMPLATE_SHORECLIFF35: TemplateType = 93;
pub const TemplateType_TEMPLATE_SHORECLIFF36: TemplateType = 94;
pub const TemplateType_TEMPLATE_SHORECLIFF37: TemplateType = 95;
pub const TemplateType_TEMPLATE_SHORECLIFF38: TemplateType = 96;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 97;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 98;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 99;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 100;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 101;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 102;
pub const TemplateType_TEMPLATE_PATCH01: TemplateType = 103;
pub const TemplateType_TEMPLATE_PATCH02: TemplateType = 104;
pub const TemplateType_TEMPLATE_PATCH03: TemplateType = 105;
pub const TemplateType_TEMPLATE_PATCH04: TemplateType = 106;
pub const TemplateType_TEMPLATE_PATCH07: TemplateType = 107;
pub const TemplateType_TEMPLATE_PATCH08: TemplateType = 108;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 109;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 110;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 111;
pub const TemplateType_TEMPLATE_RIVER01: TemplateType = 112;
pub const TemplateType_TEMPLATE_RIVER02: TemplateType = 113;
pub const TemplateType_TEMPLATE_RIVER03: TemplateType = 114;
pub const TemplateType_TEMPLATE_RIVER04: TemplateType = 115;
pub const TemplateType_TEMPLATE_RIVER05: TemplateType = 116;
pub const TemplateType_TEMPLATE_RIVER06: TemplateType = 117;
pub const TemplateType_TEMPLATE_RIVER07: TemplateType = 118;
pub const TemplateType_TEMPLATE_RIVER08: TemplateType = 119;
pub const TemplateType_TEMPLATE_RIVER09: TemplateType = 120;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 121;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 122;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 123;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 124;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 125;
pub const TemplateType_TEMPLATE_FALLS1A: TemplateType = 126;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 127;
pub const TemplateType_TEMPLATE_FALLS2A: TemplateType = 128;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 129;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 130;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 132;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 133;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 134;
pub const TemplateType_TEMPLATE_SLOPE01: TemplateType = 135;
pub const TemplateType_TEMPLATE_SLOPE02: TemplateType = 136;
pub const TemplateType_TEMPLATE_SLOPE03: TemplateType = 137;
pub const TemplateType_TEMPLATE_SLOPE04: TemplateType = 138;
pub const TemplateType_TEMPLATE_SLOPE05: TemplateType = 139;
pub const TemplateType_TEMPLATE_SLOPE06: TemplateType = 140;
pub const TemplateType_TEMPLATE_SLOPE07: TemplateType = 141;
pub const TemplateType_TEMPLATE_SLOPE08: TemplateType = 142;
pub const TemplateType_TEMPLATE_SLOPE09: TemplateType = 143;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 144;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 145;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 146;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 147;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 148;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 149;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 150;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 151;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 152;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 153;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 154;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 155;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 156;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 157;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 158;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 159;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 160;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 161;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 162;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 163;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 164;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 165;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 166;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 167;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 168;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 169;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 170;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 171;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 172;
pub const TemplateType_TEMPLATE_ROAD01: TemplateType = 173;
pub const TemplateType_TEMPLATE_ROAD02: TemplateType = 174;
pub const TemplateType_TEMPLATE_ROAD03: TemplateType = 175;
pub const TemplateType_TEMPLATE_ROAD04: TemplateType = 176;
pub const TemplateType_TEMPLATE_ROAD05: TemplateType = 177;
pub const TemplateType_TEMPLATE_ROAD06: TemplateType = 178;
pub const TemplateType_TEMPLATE_ROAD07: TemplateType = 179;
pub const TemplateType_TEMPLATE_ROAD08: TemplateType = 180;
pub const TemplateType_TEMPLATE_ROAD09: TemplateType = 181;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 182;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 183;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 184;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 185;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 186;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 187;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 188;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 189;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 190;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 191;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 192;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 193;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 194;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 195;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 196;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 197;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 198;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 199;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 200;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 201;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 202;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 203;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 204;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 205;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 206;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 207;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 208;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 209;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 210;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 211;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 212;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 213;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 214;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 215;
pub const TemplateType_TEMPLATE_ROUGH01: TemplateType = 216;
pub const TemplateType_TEMPLATE_ROUGH02: TemplateType = 217;
pub const TemplateType_TEMPLATE_ROUGH03: TemplateType = 218;
pub const TemplateType_TEMPLATE_ROUGH04: TemplateType = 219;
pub const TemplateType_TEMPLATE_ROUGH05: TemplateType = 220;
pub const TemplateType_TEMPLATE_ROUGH06: TemplateType = 221;
pub const TemplateType_TEMPLATE_ROUGH07: TemplateType = 222;
pub const TemplateType_TEMPLATE_ROUGH08: TemplateType = 223;
pub const TemplateType_TEMPLATE_ROUGH09: TemplateType = 224;
pub const TemplateType_TEMPLATE_ROUGH10: TemplateType = 225;
pub const TemplateType_TEMPLATE_ROUGH11: TemplateType = 226;
pub const TemplateType_TEMPLATE_ROAD44: TemplateType = 227;
pub const TemplateType_TEMPLATE_ROAD45: TemplateType = 228;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 229;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 230;
pub const TemplateType_TEMPLATE_RIVERCLIFF01: TemplateType = 231;
pub const TemplateType_TEMPLATE_RIVERCLIFF02: TemplateType = 232;
pub const TemplateType_TEMPLATE_RIVERCLIFF03: TemplateType = 233;
pub const TemplateType_TEMPLATE_RIVERCLIFF04: TemplateType = 234;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 235;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 236;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 237;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 238;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 239;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 240;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 241;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 242;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 243;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 244;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 245;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 246;
pub const TemplateType_TEMPLATE_F01: TemplateType = 247;
pub const TemplateType_TEMPLATE_F02: TemplateType = 248;
pub const TemplateType_TEMPLATE_F03: TemplateType = 249;
pub const TemplateType_TEMPLATE_F04: TemplateType = 250;
pub const TemplateType_TEMPLATE_F05: TemplateType = 251;
pub const TemplateType_TEMPLATE_F06: TemplateType = 252;
pub const TemplateType_TEMPLATE_ARRO0001: TemplateType = 253;
pub const TemplateType_TEMPLATE_ARRO0002: TemplateType = 254;
pub const TemplateType_TEMPLATE_ARRO0003: TemplateType = 255;
pub const TemplateType_TEMPLATE_ARRO0004: TemplateType = 256;
pub const TemplateType_TEMPLATE_ARRO0005: TemplateType = 257;
pub const TemplateType_TEMPLATE_ARRO0006: TemplateType = 258;
pub const TemplateType_TEMPLATE_ARRO0007: TemplateType = 259;
pub const TemplateType_TEMPLATE_ARRO0008: TemplateType = 260;
pub const TemplateType_TEMPLATE_ARRO0009: TemplateType = 261;
pub const TemplateType_TEMPLATE_ARRO0010: TemplateType = 262;
pub const TemplateType_TEMPLATE_ARRO0011: TemplateType = 263;
pub const TemplateType_TEMPLATE_ARRO0012: TemplateType = 264;
pub const TemplateType_TEMPLATE_ARRO0013: TemplateType = 265;
pub const TemplateType_TEMPLATE_ARRO0014: TemplateType = 266;
pub const TemplateType_TEMPLATE_ARRO0015: TemplateType = 267;
pub const TemplateType_TEMPLATE_FLOR0001: TemplateType = 268;
pub const TemplateType_TEMPLATE_FLOR0002: TemplateType = 269;
pub const TemplateType_TEMPLATE_FLOR0003: TemplateType = 270;
pub const TemplateType_TEMPLATE_FLOR0004: TemplateType = 271;
pub const TemplateType_TEMPLATE_FLOR0005: TemplateType = 272;
pub const TemplateType_TEMPLATE_FLOR0006: TemplateType = 273;
pub const TemplateType_TEMPLATE_FLOR0007: TemplateType = 274;
pub const TemplateType_TEMPLATE_GFLR0001: TemplateType = 275;
pub const TemplateType_TEMPLATE_GFLR0002: TemplateType = 276;
pub const TemplateType_TEMPLATE_GFLR0003: TemplateType = 277;
pub const TemplateType_TEMPLATE_GFLR0004: TemplateType = 278;
pub const TemplateType_TEMPLATE_GFLR0005: TemplateType = 279;
pub const TemplateType_TEMPLATE_GSTR0001: TemplateType = 280;
pub const TemplateType_TEMPLATE_GSTR0002: TemplateType = 281;
pub const TemplateType_TEMPLATE_GSTR0003: TemplateType = 282;
pub const TemplateType_TEMPLATE_GSTR0004: TemplateType = 283;
pub const TemplateType_TEMPLATE_GSTR0005: TemplateType = 284;
pub const TemplateType_TEMPLATE_GSTR0006: TemplateType = 285;
pub const TemplateType_TEMPLATE_GSTR0007: TemplateType = 286;
pub const TemplateType_TEMPLATE_GSTR0008: TemplateType = 287;
pub const TemplateType_TEMPLATE_GSTR0009: TemplateType = 288;
pub const TemplateType_TEMPLATE_GSTR0010: TemplateType = 289;
pub const TemplateType_TEMPLATE_GSTR0011: TemplateType = 290;
pub const TemplateType_TEMPLATE_LWAL0001: TemplateType = 291;
pub const TemplateType_TEMPLATE_LWAL0002: TemplateType = 292;
pub const TemplateType_TEMPLATE_LWAL0003: TemplateType = 293;
pub const TemplateType_TEMPLATE_LWAL0004: TemplateType = 294;
pub const TemplateType_TEMPLATE_LWAL0005: TemplateType = 295;
pub const TemplateType_TEMPLATE_LWAL0006: TemplateType = 296;
pub const TemplateType_TEMPLATE_LWAL0007: TemplateType = 297;
pub const TemplateType_TEMPLATE_LWAL0008: TemplateType = 298;
pub const TemplateType_TEMPLATE_LWAL0009: TemplateType = 299;
pub const TemplateType_TEMPLATE_LWAL0010: TemplateType = 300;
pub const TemplateType_TEMPLATE_LWAL0011: TemplateType = 301;
pub const TemplateType_TEMPLATE_LWAL0012: TemplateType = 302;
pub const TemplateType_TEMPLATE_LWAL0013: TemplateType = 303;
pub const TemplateType_TEMPLATE_LWAL0014: TemplateType = 304;
pub const TemplateType_TEMPLATE_LWAL0015: TemplateType = 305;
pub const TemplateType_TEMPLATE_LWAL0016: TemplateType = 306;
pub const TemplateType_TEMPLATE_LWAL0017: TemplateType = 307;
pub const TemplateType_TEMPLATE_LWAL0018: TemplateType = 308;
pub const TemplateType_TEMPLATE_LWAL0019: TemplateType = 309;
pub const TemplateType_TEMPLATE_LWAL0020: TemplateType = 310;
pub const TemplateType_TEMPLATE_LWAL0021: TemplateType = 311;
pub const TemplateType_TEMPLATE_LWAL0022: TemplateType = 312;
pub const TemplateType_TEMPLATE_LWAL0023: TemplateType = 313;
pub const TemplateType_TEMPLATE_LWAL0024: TemplateType = 314;
pub const TemplateType_TEMPLATE_LWAL0025: TemplateType = 315;
pub const TemplateType_TEMPLATE_LWAL0026: TemplateType = 316;
pub const TemplateType_TEMPLATE_LWAL0027: TemplateType = 317;
pub const TemplateType_TEMPLATE_STRP0001: TemplateType = 318;
pub const TemplateType_TEMPLATE_STRP0002: TemplateType = 319;
pub const TemplateType_TEMPLATE_STRP0003: TemplateType = 320;
pub const TemplateType_TEMPLATE_STRP0004: TemplateType = 321;
pub const TemplateType_TEMPLATE_STRP0005: TemplateType = 322;
pub const TemplateType_TEMPLATE_STRP0006: TemplateType = 323;
pub const TemplateType_TEMPLATE_STRP0007: TemplateType = 324;
pub const TemplateType_TEMPLATE_STRP0008: TemplateType = 325;
pub const TemplateType_TEMPLATE_STRP0009: TemplateType = 326;
pub const TemplateType_TEMPLATE_STRP0010: TemplateType = 327;
pub const TemplateType_TEMPLATE_STRP0011: TemplateType = 328;
pub const TemplateType_TEMPLATE_WALL0001: TemplateType = 329;
pub const TemplateType_TEMPLATE_WALL0002: TemplateType = 330;
pub const TemplateType_TEMPLATE_WALL0003: TemplateType = 331;
pub const TemplateType_TEMPLATE_WALL0004: TemplateType = 332;
pub const TemplateType_TEMPLATE_WALL0005: TemplateType = 333;
pub const TemplateType_TEMPLATE_WALL0006: TemplateType = 334;
pub const TemplateType_TEMPLATE_WALL0007: TemplateType = 335;
pub const TemplateType_TEMPLATE_WALL0008: TemplateType = 336;
pub const TemplateType_TEMPLATE_WALL0009: TemplateType = 337;
pub const TemplateType_TEMPLATE_WALL0010: TemplateType = 338;
pub const TemplateType_TEMPLATE_WALL0011: TemplateType = 339;
pub const TemplateType_TEMPLATE_WALL0012: TemplateType = 340;
pub const TemplateType_TEMPLATE_WALL0013: TemplateType = 341;
pub const TemplateType_TEMPLATE_WALL0014: TemplateType = 342;
pub const TemplateType_TEMPLATE_WALL0015: TemplateType = 343;
pub const TemplateType_TEMPLATE_WALL0016: TemplateType = 344;
pub const TemplateType_TEMPLATE_WALL0017: TemplateType = 345;
pub const TemplateType_TEMPLATE_WALL0018: TemplateType = 346;
pub const TemplateType_TEMPLATE_WALL0019: TemplateType = 347;
pub const TemplateType_TEMPLATE_WALL0020: TemplateType = 348;
pub const TemplateType_TEMPLATE_WALL0021: TemplateType = 349;
pub const TemplateType_TEMPLATE_WALL0022: TemplateType = 350;
pub const TemplateType_TEMPLATE_WALL0023: TemplateType = 351;
pub const TemplateType_TEMPLATE_WALL0024: TemplateType = 352;
pub const TemplateType_TEMPLATE_WALL0025: TemplateType = 353;
pub const TemplateType_TEMPLATE_WALL0026: TemplateType = 354;
pub const TemplateType_TEMPLATE_WALL0027: TemplateType = 355;
pub const TemplateType_TEMPLATE_WALL0028: TemplateType = 356;
pub const TemplateType_TEMPLATE_WALL0029: TemplateType = 357;
pub const TemplateType_TEMPLATE_WALL0030: TemplateType = 358;
pub const TemplateType_TEMPLATE_WALL0031: TemplateType = 359;
pub const TemplateType_TEMPLATE_WALL0032: TemplateType = 360;
pub const TemplateType_TEMPLATE_WALL0033: TemplateType = 361;
pub const TemplateType_TEMPLATE_WALL0034: TemplateType = 362;
pub const TemplateType_TEMPLATE_WALL0035: TemplateType = 363;
pub const TemplateType_TEMPLATE_WALL0036: TemplateType = 364;
pub const TemplateType_TEMPLATE_WALL0037: TemplateType = 365;
pub const TemplateType_TEMPLATE_WALL0038: TemplateType = 366;
pub const TemplateType_TEMPLATE_WALL0039: TemplateType = 367;
pub const TemplateType_TEMPLATE_WALL0040: TemplateType = 368;
pub const TemplateType_TEMPLATE_WALL0041: TemplateType = 369;
pub const TemplateType_TEMPLATE_WALL0042: TemplateType = 370;
pub const TemplateType_TEMPLATE_WALL0043: TemplateType = 371;
pub const TemplateType_TEMPLATE_WALL0044: TemplateType = 372;
pub const TemplateType_TEMPLATE_WALL0045: TemplateType = 373;
pub const TemplateType_TEMPLATE_WALL0046: TemplateType = 374;
pub const TemplateType_TEMPLATE_WALL0047: TemplateType = 375;
pub const TemplateType_TEMPLATE_WALL0048: TemplateType = 376;
pub const TemplateType_TEMPLATE_WALL0049: TemplateType = 377;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 378;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;
pub const TemplateType_TEMPLATE_BRIDGE_1AX: TemplateType = 380;
pub const TemplateType_TEMPLATE_BRIDGE_2AX: TemplateType = 381;
pub const TemplateType_TEMPLATE_BRIDGE1X: TemplateType = 382;
pub const TemplateType_TEMPLATE_BRIDGE2X: TemplateType = 383;
pub const TemplateType_TEMPLATE_XTRA0001: TemplateType = 384;
pub const TemplateType_TEMPLATE_XTRA0002: TemplateType = 385;
pub const TemplateType_TEMPLATE_XTRA0003: TemplateType = 386;
pub const TemplateType_TEMPLATE_XTRA0004: TemplateType = 387;
pub const TemplateType_TEMPLATE_XTRA0005: TemplateType = 388;
pub const TemplateType_TEMPLATE_XTRA0006: TemplateType = 389;
pub const TemplateType_TEMPLATE_XTRA0007: TemplateType = 390;
pub const TemplateType_TEMPLATE_XTRA0008: TemplateType = 391;
pub const TemplateType_TEMPLATE_XTRA0009: TemplateType = 392;
pub const TemplateType_TEMPLATE_XTRA0010: TemplateType = 393;
pub const TemplateType_TEMPLATE_XTRA0011: TemplateType = 394;
pub const TemplateType_TEMPLATE_XTRA0012: TemplateType = 395;
pub const TemplateType_TEMPLATE_XTRA0013: TemplateType = 396;
pub const TemplateType_TEMPLATE_XTRA0014: TemplateType = 397;
pub const TemplateType_TEMPLATE_XTRA0015: TemplateType = 398;
pub const TemplateType_TEMPLATE_XTRA0016: TemplateType = 399;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 400;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
}
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        return (unsafe { MixFileClass::Retrieve(filename) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IconsetClass {}
impl IconsetClass {
    pub unsafe fn Map_Width(this: *const Self) -> i32 {
        return 4;
    }
    pub unsafe fn Map_Height(this: *const Self) -> i32 {
        return 3;
    }
}
pub unsafe fn Get_IconSet_MapWidth_1(mut _a0: *const ::libc::c_void) -> i32 {
    return 4;
}
pub unsafe fn Get_IconSet_MapHeight_2(mut _a0: *const ::libc::c_void) -> i32 {
    return 3;
}
pub unsafe fn Coord_Whole_3(mut coord: u32) -> u32 {
    return ((coord) & (4278255360_u32));
}
pub unsafe fn _makepath_4(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_5(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_5(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub type anon_6 = u32;
pub const anon_6_TEMPLATE_HEAP_CAPACITY: anon_6 = 512;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TemplateClass {
    pub Type: TemplateType,
    pub Cell: i16,
}
impl TemplateClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
        (*this).RTTI = rtti;
        (*this).ID = id;
        (*this).FullName = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_10(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct ObjectTypeClass {
    pub GraphicName: [libc::c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
    ) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TemplateTypeClass {
    pub Type: TemplateType,
    pub Theater: u8,
    pub Width: u8,
    pub Height: u8,
}
impl TemplateTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut iconset: TemplateType,
        mut theater: i32,
        mut ininame: *const libc::c_char,
        mut fullname: i32,
    ) {
        (&raw mut (*this).Type).write(iconset);
        (&raw mut (*this).Theater).write((theater as u8));
        (&raw mut (*this).Width).write(0_u8);
        (&raw mut (*this).Height).write(0_u8);
    }
    pub unsafe fn operator_new_3(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateHeap {
    Storage: [u8; 167936],
    FreeFlag: [bool; 512],
    ActivePointers: [*mut TemplateTypeClass; 512],
    ActiveCount: i32,
}
impl TemplateHeap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TemplateTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TemplateHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write([0_u8; 167936]);
        (&raw mut (*this).FreeFlag).write([false; 512]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 512]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_6_TEMPLATE_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = true;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for TemplateHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateHeap = <TemplateHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut Empty_12: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_CLEAR1,
                ((((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32)))
                    | ((1) << (TheaterType_THEATER_INTERIOR as i32))),
                c"CLEAR1".as_ptr(),
                29,
            );
            __v
        }
    });
pub static mut Clear_13: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_CLEAR1,
                ((((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32)))
                    | ((1) << (TheaterType_THEATER_INTERIOR as i32))),
                c"CLEAR1".as_ptr(),
                29,
            );
            __v
        }
    });
pub static mut Road01_14: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D01".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road02_15: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D02".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road03_16: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D03".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road04_17: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D04".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road05_18: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D05".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road06_19: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D06".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road07_20: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D07".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road08_21: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D08".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road09_22: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D09".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road10_23: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D10".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road11_24: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D11".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road12_25: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D12".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road13_26: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D13".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road14_27: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D14".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road15_28: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D15".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road16_29: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D16".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road17_30: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D17".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road18_31: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD18,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D18".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road19_32: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD19,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D19".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road20_33: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD20,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D20".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road21_34: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD21,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D21".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road22_35: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD22,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D22".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road23_36: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD23,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D23".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road24_37: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD24,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D24".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road25_38: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD25,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D25".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road26_39: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD26,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D26".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road27_40: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD27,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D27".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road28_41: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD28,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D28".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road29_42: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD29,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D29".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road30_43: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD30,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D30".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road31_44: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD31,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D31".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road32_45: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD32,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D32".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road33_46: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD33,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D33".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road34_47: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD34,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D34".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road35_48: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD35,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D35".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road36_49: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD36,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D36".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road37_50: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD37,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D37".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road38_51: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD38,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D38".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road39_52: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD39,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D39".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road40_53: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD40,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D40".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road41_54: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD41,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D41".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road42_55: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD42,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D42".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road43_56: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD43,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D43".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road44_57: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD44,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D44".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Road45_58: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD45,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"D45".as_ptr(),
                31,
            );
            __v
        }
    });
pub static mut Water_59: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WATER,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"W1".as_ptr(),
                30,
            );
            __v
        }
    });
pub static mut Water2_60: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WATER2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"W2".as_ptr(),
                30,
            );
            __v
        }
    });
pub static mut Shore01_61: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH01".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore02_62: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH02".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore03_63: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH03".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore04_64: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH04".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore05_65: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH05".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore06_66: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH06".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore07_67: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH07".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore08_68: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH08".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore09_69: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH09".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore10_70: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH10".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore11_71: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH11".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore12_72: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH12".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore13_73: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH13".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore14_74: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH14".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore15_75: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH15".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore16_76: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH16".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore17_77: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH17".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore18_78: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE18,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH18".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore19_79: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE19,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH19".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore20_80: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE20,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH20".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore21_81: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE21,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH21".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore22_82: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE22,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH22".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore23_83: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE23,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH23".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore24_84: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE24,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH24".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore25_85: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE25,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH25".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore26_86: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE26,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH26".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore27_87: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE27,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH27".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore28_88: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE28,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH28".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore29_89: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE29,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH29".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore30_90: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE30,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH30".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore31_91: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE31,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH31".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore32_92: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE32,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH32".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore33_93: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE33,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH33".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore34_94: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE34,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH34".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore35_95: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE35,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH35".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore36_96: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE36,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH36".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore37_97: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE37,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH37".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore38_98: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE38,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH38".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore39_99: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE39,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH39".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore40_100: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE40,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH40".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore41_101: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE41,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH41".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore42_102: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE42,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH42".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore43_103: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE43,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH43".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore44_104: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE44,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH44".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore45_105: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE45,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH45".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore46_106: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE46,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH46".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore47_107: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE47,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH47".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore48_108: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE48,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH48".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore49_109: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE49,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH49".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore50_110: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE50,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH50".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore51_111: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE51,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH51".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore52_112: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE52,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH52".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore53_113: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE53,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH53".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore54_114: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE54,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH54".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore55_115: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE55,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH55".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Shore56_116: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE56,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"SH56".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Boulder1_117: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B1".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Boulder2_118: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B2".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Boulder3_119: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B3".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Boulder4_120: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER4,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B4".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Boulder5_121: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER5,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B5".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Boulder6_122: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER6,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"B6".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope01_123: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S01".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope02_124: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S02".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope03_125: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S03".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope04_126: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S04".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope05_127: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S05".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope06_128: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S06".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope07_129: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S07".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope08_130: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S08".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope09_131: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S09".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope10_132: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S10".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope11_133: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S11".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope12_134: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S12".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope13_135: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S13".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope14_136: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S14".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope15_137: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S15".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope16_138: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S16".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope17_139: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S17".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope18_140: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE18,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S18".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope19_141: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE19,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S19".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope20_142: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE20,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S20".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope21_143: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE21,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S21".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope22_144: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE22,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S22".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope23_145: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE23,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S23".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope24_146: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE24,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S24".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope25_147: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE25,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S25".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope26_148: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE26,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S26".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope27_149: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE27,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S27".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope28_150: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE28,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S28".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope29_151: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE29,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S29".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope30_152: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE30,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S30".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope31_153: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE31,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S31".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope32_154: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE32,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S32".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope33_155: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE33,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S33".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope34_156: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE34,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S34".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope35_157: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE35,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S35".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope36_158: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE36,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S36".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope37_159: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE37,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S37".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Slope38_160: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE38,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"S38".as_ptr(),
                32,
            );
            __v
        }
    });
pub static mut Patch01_161: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P01".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch02_162: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P02".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch03_163: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P03".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch04_164: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P04".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch07_165: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P07".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch08_166: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P08".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch13_167: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P13".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch14_168: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P14".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut Patch15_169: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"P15".as_ptr(),
                33,
            );
            __v
        }
    });
pub static mut River01_170: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV01".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River02_171: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV02".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River03_172: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV03".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River04_173: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV04".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River05_174: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV05".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River06_175: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV06".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River07_176: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV07".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River08_177: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV08".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River09_178: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV09".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River10_179: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV10".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River11_180: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV11".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River12_181: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV12".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River13_182: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV13".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River14_183: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV14".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut River15_184: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RV15".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Ford1_185: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FORD1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FORD1".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Ford2_186: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FORD2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FORD2".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Falls1_187: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FALLS1".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Falls1a_188: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS1A,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FALLS1A".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Falls2_189: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FALLS2".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Falls2a_190: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS2A,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"FALLS2A".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut Bridge1x_191: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1X,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE1X".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1_192: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE1".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1h_193: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1H,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE1H".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1d_194: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1D,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE1D".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2x_195: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2X,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE2X".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2_196: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE2".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2h_197: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2H,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE2H".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2d_198: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2D,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BRIDGE2D".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1ax_199: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_1AX,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR1X".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1a_200: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_1A,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR1A".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1b_201: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_1B,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR1B".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge1c_202: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_1C,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR1C".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2ax_203: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_2AX,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR2X".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2a_204: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_2A,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR2A".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2b_205: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_2B,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR2B".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge2c_206: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_2C,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR2C".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3a_207: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3A,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3A".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3b_208: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3B,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3B".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3c_209: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3C,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3C".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3d_210: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3D,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3D".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3e_211: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3E,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3E".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut Bridge3f_212: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE_3F,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"BR3F".as_ptr(),
                456,
            );
            __v
        }
    });
pub static mut ShoreCliff01_213: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC01".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff02_214: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC02".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff03_215: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC03".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff04_216: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC04".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff05_217: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC05".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff06_218: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC06".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff07_219: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC07".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff08_220: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC08".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff09_221: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC09".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff10_222: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC10".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff11_223: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC11".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff12_224: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC12".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff13_225: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC13".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff14_226: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC14".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff15_227: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC15".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff16_228: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC16".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff17_229: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC17".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff18_230: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF18,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC18".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff19_231: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF19,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC19".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff20_232: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF20,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC20".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff21_233: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF21,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC21".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff22_234: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF22,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC22".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff23_235: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF23,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC23".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff24_236: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF24,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC24".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff25_237: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF25,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC25".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff26_238: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF26,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC26".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff27_239: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF27,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC27".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff28_240: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF28,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC28".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff29_241: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF29,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC29".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff30_242: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF30,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC30".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff31_243: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF31,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC31".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff32_244: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF32,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC32".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff33_245: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF33,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC33".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff34_246: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF34,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC34".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff35_247: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF35,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC35".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff36_248: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF36,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC36".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff37_249: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF37,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC37".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut ShoreCliff38_250: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORECLIFF38,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"WC38".as_ptr(),
                377,
            );
            __v
        }
    });
pub static mut Rough01_251: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF01".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough02_252: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF02".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough03_253: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF03".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough04_254: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF04".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough05_255: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF05".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough06_256: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF06".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough07_257: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH07,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF07".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough08_258: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH08,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF08".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough09_259: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH09,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF09".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough10_260: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF10".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut Rough11_261: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROUGH11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RF11".as_ptr(),
                20,
            );
            __v
        }
    });
pub static mut RiverCliff01_262: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVERCLIFF01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RC01".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut RiverCliff02_263: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVERCLIFF02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RC02".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut RiverCliff03_264: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVERCLIFF03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RC03".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut RiverCliff04_265: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVERCLIFF04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"RC04".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F01_266: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F01,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F01".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F02_267: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F02,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F02".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F03_268: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F03,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F03".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F04_269: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F04,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F04".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F05_270: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F05,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F05".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut F06_271: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_F06,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                c"F06".as_ptr(),
                34,
            );
            __v
        }
    });
pub static mut ARRO0001_272: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0002_273: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0003_274: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0004_275: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0005_276: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0006_277: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0007_278: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0008_279: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0009_280: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0010_281: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0011_282: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0012_283: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0012".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0013_284: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0013".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0014_285: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0014".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut ARRO0015_286: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0015".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0001_287: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0002_288: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0003_289: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0004_290: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0005_291: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0006_292: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut FLOR0007_293: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GFLR0001_294: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GFLR0002_295: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GFLR0003_296: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GFLR0004_297: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GFLR0005_298: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0001_299: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0002_300: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0003_301: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0004_302: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0005_303: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0006_304: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0007_305: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0008_306: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0009_307: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0010_308: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut GSTR0011_309: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0001_310: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0002_311: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0003_312: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0004_313: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0005_314: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0006_315: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0007_316: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0008_317: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0009_318: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0010_319: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0011_320: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0012_321: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0012".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0013_322: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0013".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0014_323: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0014".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0015_324: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0015".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0016_325: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0016".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0017_326: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0017,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0017".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0018_327: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0018,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0018".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0019_328: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0019,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0019".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0020_329: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0020,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0020".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0021_330: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0021,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0021".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0022_331: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0022,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0022".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0023_332: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0023,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0023".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0024_333: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0024,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0024".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0025_334: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0025,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0025".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0026_335: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0026,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0026".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut LWAL0027_336: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0027,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0027".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0001_337: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0002_338: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0003_339: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0004_340: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0005_341: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0006_342: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0007_343: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0008_344: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0009_345: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0010_346: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut STRP0011_347: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0001_348: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0002_349: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0003_350: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0004_351: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0005_352: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0006_353: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0007_354: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0008_355: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0009_356: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0010_357: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0011_358: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0012_359: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0012".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0013_360: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0013".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0014_361: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0014".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0015_362: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0015".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0016_363: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0016".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0017_364: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0017,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0017".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0018_365: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0018,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0018".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0019_366: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0019,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0019".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0020_367: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0020,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0020".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0021_368: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0021,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0021".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0022_369: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0022,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0022".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0023_370: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0023,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0023".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0024_371: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0024,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0024".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0025_372: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0025,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0025".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0026_373: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0026,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0026".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0027_374: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0027,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0027".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0028_375: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0028,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0028".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0029_376: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0029,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0029".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0030_377: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0030,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0030".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0031_378: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0031,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0031".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0032_379: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0032,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0032".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0033_380: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0033,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0033".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0034_381: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0034,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0034".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0035_382: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0035,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0035".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0036_383: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0036,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0036".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0037_384: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0037,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0037".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0038_385: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0038,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0038".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0039_386: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0039,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0039".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0040_387: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0040,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0040".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0041_388: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0041,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0041".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0042_389: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0042,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0042".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0043_390: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0043,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0043".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0044_391: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0044,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0044".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0045_392: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0045,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0045".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0046_393: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0046,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0046".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0047_394: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0047,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0047".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0048_395: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0048,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0048".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut WALL0049_396: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0049,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0049".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0001_397: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0001".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0002_398: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0002".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0003_399: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0003".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0004_400: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0004".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0005_401: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0005".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0006_402: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0006".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0007_403: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0007".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0008_404: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0008".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0009_405: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0009".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0010_406: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0010".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0011_407: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0011".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0012_408: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0012".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0013_409: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0013".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0014_410: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0014".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0015_411: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0015".as_ptr(),
                464,
            );
            __v
        }
    });
pub static mut Xtra0016_412: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0016".as_ptr(),
                464,
            );
            __v
        }
    });
impl TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn operator_new_2(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TemplateHeap::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_11)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl TemplateTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (unsafe {
            TemplateHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_11)),
                (ptr as *mut TemplateTypeClass),
            )
        });
    }
}
pub unsafe fn _Watcom_Ugh_Hack_413() {
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road37_50)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road38_51)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road39_52)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road40_53)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road41_54)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road42_55)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road43_56)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough01_251)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough02_252)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough03_253)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough04_254)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough05_255)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough06_256)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough07_257)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough08_258)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough09_259)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough10_260)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rough11_261)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road44_57)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Road45_58)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut River14_183)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut River15_184)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RiverCliff01_262)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RiverCliff02_263)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RiverCliff03_264)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RiverCliff04_265)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1a_200)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1b_201)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1c_202)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2a_204)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2b_205)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2c_206)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3a_207)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3b_208)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3c_209)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3d_210)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3e_211)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3f_212)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F01_266)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F02_267)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F03_268)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F04_269)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F05_270)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut F06_271)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0001_272)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0002_273)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0003_274)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0004_275)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0005_276)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0006_277)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0007_278)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0008_279)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0009_280)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0010_281)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0011_282)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0012_283)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0013_284)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0014_285)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ARRO0015_286)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0001_287)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0002_288)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0003_289)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0004_290)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0005_291)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0006_292)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FLOR0007_293)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GFLR0001_294)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GFLR0002_295)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GFLR0003_296)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GFLR0004_297)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GFLR0005_298)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0001_299)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0002_300)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0003_301)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0004_302)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0005_303)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0006_304)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0007_305)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0008_306)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0009_307)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0010_308)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GSTR0011_309)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0001_310)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0002_311)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0003_312)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0004_313)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0005_314)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0006_315)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0007_316)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0008_317)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0009_318)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0010_319)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0011_320)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0012_321)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0013_322)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0014_323)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0015_324)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0016_325)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0017_326)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0018_327)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0019_328)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0020_329)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0021_330)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0022_331)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0023_332)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0024_333)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0025_334)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0026_335)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LWAL0027_336)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0001_337)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0002_338)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0003_339)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0004_340)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0005_341)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0006_342)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0007_343)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0008_344)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0009_345)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0010_346)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut STRP0011_347)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0001_348)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0002_349)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0003_350)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0004_351)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0005_352)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0006_353)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0007_354)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0008_355)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0009_356)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0010_357)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0011_358)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0012_359)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0013_360)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0014_361)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0015_362)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0016_363)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0017_364)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0018_365)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0019_366)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0020_367)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0021_368)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0022_369)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0023_370)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0024_371)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0025_372)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0026_373)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0027_374)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0028_375)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0029_376)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0030_377)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0031_378)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0032_379)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0033_380)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0034_381)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0035_382)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0036_383)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0037_384)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0038_385)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0039_386)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0040_387)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0041_388)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0042_389)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0043_390)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0044_391)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0045_392)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0046_393)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0047_394)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0048_395)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WALL0049_396)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1h_193)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2h_197)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1ax_199)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2ax_203)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1x_191)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2x_195)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0001_397)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0002_398)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0003_399)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0004_400)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0005_401)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0006_402)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0007_403)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0008_404)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0009_405)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0010_406)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0011_407)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0012_408)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0013_409)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0014_410)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0015_411)),
    )) as *mut TemplateTypeClass);
    &(Box::leak(Box::new(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Xtra0016_412)),
    )) as *mut TemplateTypeClass);
}
impl TemplateTypeClass {
    pub unsafe fn Init_Heap() {
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clear_13)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Water_59)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Water2_60)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore01_61)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore02_62)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore03_63)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore04_64)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore05_65)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore06_66)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore07_67)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore08_68)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore09_69)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore10_70)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore11_71)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore12_72)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore13_73)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore14_74)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore15_75)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore16_76)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore17_77)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore18_78)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore19_79)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore20_80)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore21_81)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore22_82)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore23_83)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore24_84)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore25_85)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore26_86)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore27_87)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore28_88)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore29_89)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore30_90)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore31_91)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore32_92)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore33_93)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore34_94)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore35_95)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore36_96)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore37_97)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore38_98)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore39_99)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore40_100)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore41_101)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore42_102)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore43_103)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore44_104)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore45_105)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore46_106)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore47_107)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore48_108)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore49_109)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore50_110)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore51_111)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore52_112)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore53_113)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore54_114)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore55_115)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore56_116)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff01_213)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff02_214)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff03_215)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff04_216)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff05_217)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff06_218)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff07_219)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff08_220)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff09_221)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff10_222)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff11_223)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff12_224)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff13_225)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff14_226)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff15_227)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff16_228)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff17_229)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff18_230)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff19_231)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff20_232)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff21_233)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff22_234)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff23_235)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff24_236)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff25_237)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff26_238)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff27_239)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff28_240)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff29_241)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff30_242)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff31_243)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff32_244)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff33_245)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff34_246)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff35_247)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff36_248)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff37_249)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShoreCliff38_250)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder1_117)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder2_118)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder3_119)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder4_120)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder5_121)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder6_122)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch01_161)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch02_162)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch03_163)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch04_164)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch07_165)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch08_166)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch13_167)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch14_168)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch15_169)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River01_170)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River02_171)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River03_172)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River04_173)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River05_174)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River06_175)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River07_176)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River08_177)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River09_178)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River10_179)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River11_180)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River12_181)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut River13_182)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls1_187)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls1a_188)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls2_189)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls2a_190)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ford1_185)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ford2_186)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1_192)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1d_194)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2_196)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2d_198)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope01_123)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope02_124)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope03_125)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope04_126)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope05_127)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope06_128)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope07_129)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope08_130)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope09_131)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope10_132)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope11_133)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope12_134)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope13_135)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope14_136)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope15_137)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope16_138)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope17_139)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope18_140)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope19_141)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope20_142)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope21_143)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope22_144)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope23_145)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope24_146)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope25_147)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope26_148)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope27_149)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope28_150)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope29_151)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope30_152)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope31_153)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope32_154)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope33_155)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope34_156)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope35_157)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope36_158)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope37_159)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope38_160)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road01_14)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road02_15)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road03_16)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road04_17)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road05_18)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road06_19)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road07_20)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road08_21)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road09_22)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road10_23)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road11_24)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road12_25)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road13_26)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road14_27)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road15_28)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road16_29)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road17_30)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road18_31)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road19_32)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road20_33)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road21_34)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road22_35)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road23_36)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road24_37)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road25_38)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road26_39)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road27_40)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road28_41)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road29_42)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road30_43)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road31_44)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road32_45)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road33_46)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road34_47)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road35_48)),
        )) as *mut TemplateTypeClass);
        &(Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Road36_49)),
        )) as *mut TemplateTypeClass);
        (unsafe { _Watcom_Ugh_Hack_413() });
    }
}
impl TemplateTypeClass {
    pub unsafe fn Land_Type(this: *const Self, mut icon: i32) -> LandType {
        let mut icontrol: *const IconsetClass =
            ((unsafe { ObjectTypeClass::Get_Image_Data(this) }) as *const IconsetClass);
        if !((icontrol).is_null()) {
            let mut map: *const u8 = (unsafe { IconsetClass::Control_Map(&raw const (*icontrol)) });
            if !((map).is_null()) {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _land_414))[(*map.offset(
                    ((icon)
                        % ((unsafe { IconsetClass::Map_Width(&raw const (*icontrol)) })
                            * (unsafe { IconsetClass::Map_Height(&raw const (*icontrol)) })))
                        as isize,
                ))
                    as usize]);
            }
        }
        return (LandType_LAND_CLEAR);
    }
}
static mut _land_414: std::cell::LazyCell<[LandType; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_BEACH,
        LandType_LAND_CLEAR,
        LandType_LAND_ROCK,
        LandType_LAND_ROAD,
        LandType_LAND_WATER,
        LandType_LAND_RIVER,
        LandType_LAND_CLEAR,
        LandType_LAND_CLEAR,
        LandType_LAND_ROUGH,
        LandType_LAND_CLEAR,
    ]
});
impl TemplateTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> TemplateType {
        if !((name).is_null()) {
            {
                let mut index: TemplateType = TemplateType_TEMPLATE_FIRST;
                'loop_: while ((index as i32) < (TemplateType_TEMPLATE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_415(
                                ((*(unsafe { TemplateTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (index);
                        }
                    }
                    index = (((index as i32) + (1)) as TemplateType);
                }
            }
        }
        return (TemplateType_TEMPLATE_NONE);
    }
}
impl TemplateTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut ptr: *mut i16 = std::ptr::null_mut();
        let mut iconset: *const IconsetClass =
            ((unsafe { ObjectTypeClass::Get_Image_Data(this) }) as *const IconsetClass);
        let mut map: *const u8 = (unsafe { IconsetClass::Map_Data(&raw const (*iconset)) });
        ptr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_416))[(0) as usize]
            as *mut i16);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (((*this).Width as i32) * ((*this).Height as i32))) {
                'for_body: {
                    if (((*map.postfix_inc()) as i32) != (255)) {
                        (*ptr.postfix_inc()) = ((((index) % ((*this).Width as i32))
                            + (((index) / ((*this).Width as i32)) * (128)))
                            as i16);
                    }
                }
                index.postfix_inc();
            }
        }
        (*ptr) = 32767_i16;
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_416))[(0) as usize]
            as *mut i16) as *mut i16 as *const i16);
    }
}
static mut _occupy_416: std::cell::LazyCell<[i16; 109]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 109] });
impl TemplateTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut ptr: *const ::libc::c_void = std::ptr::null();
        {
            let mut index: TemplateType = TemplateType_TEMPLATE_FIRST;
            'loop_: while ((index as i32) < (TemplateType_TEMPLATE_COUNT as i32)) {
                'for_body: {
                    let tplate: *const TemplateTypeClass =
                        (unsafe { TemplateTypeClass::As_Reference(index) });
                    (*(&raw const (*tplate).ImageData).cast_mut()) = std::ptr::null();
                    if ((((*tplate).Theater as i32) & ((1) << (theater as i32))) != 0) {
                        (unsafe {
                            _makepath_4(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*tplate).IniName.as_ptr(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_0))
                                    [(theater) as usize]
                                    .Suffix
                                    .as_ptr(),
                            )
                        });
                        ptr = (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                        (*(&raw const (*tplate).ImageData).cast_mut()) = ptr;
                        (*(&raw const (*tplate).Width).cast_mut()) =
                            ((unsafe { Get_IconSet_MapWidth_1(ptr) }) as u8);
                        (*(&raw const (*tplate).Height).cast_mut()) =
                            ((unsafe { Get_IconSet_MapHeight_2(ptr) }) as u8);
                    }
                }
                index = (((index as i32) + (1)) as TemplateType);
            }
        }
    }
}
impl TemplateTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TemplateClass = Box::leak(Box::new(<TemplateClass>::zero_init()));
            TemplateClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl TemplateTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut TemplateClass = Box::leak(Box::new(<TemplateClass>::zero_init()));
            TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p
        });
    }
}
impl TemplateTypeClass {
    pub unsafe fn One_Time() {}
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut type_: TemplateType) -> *mut TemplateTypeClass {
        return &mut (*(unsafe {
            TemplateHeap::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_11)),
                (type_ as i32),
            )
        }));
    }
}
impl TemplateTypeClass {
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_3(coord) });
    }
}
impl TemplateClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(pos);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateCalls_7)) < (64)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateType_8))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateCalls_7)) as usize] =
                (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateCell_9))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateCalls_7)) as usize] =
                (pos as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataCreateCalls_7)).postfix_inc();
    }
}
pub static mut Theaters_0: std::cell::LazyCell<[TheaterDataType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    });
pub static mut CDATA_MAP_417: std::cell::LazyCell<[u8; 104]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 104] });
pub static mut CDATA_CONTROL_418: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16] });
impl IconsetClass {
    pub unsafe fn Control_Map(this: *const Self) -> *const u8 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CDATA_CONTROL_418)).as_ptr();
    }
}
impl IconsetClass {
    pub unsafe fn Map_Data(this: *const Self) -> *const u8 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CDATA_MAP_417)).as_ptr();
    }
}
pub static mut TemplateTypes_11: std::cell::LazyCell<TemplateHeap> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateHeap = <TemplateHeap>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl TemplateHeap {
    pub unsafe fn Alloc(this: *mut Self) -> *mut TemplateTypeClass {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_6_TEMPLATE_HEAP_CAPACITY as i32)) {
                'for_body: {
                    if (*this).FreeFlag[(index) as usize] {
                        (*this).FreeFlag[(index) as usize] = false;
                        let mut pointer: *mut TemplateTypeClass =
                            (((*this).Storage.as_mut_ptr().offset(
                                ((index as usize).wrapping_mul(
                                    (::std::mem::size_of::<TemplateTypeClass>() as usize),
                                )) as isize,
                            )) as *mut TemplateTypeClass);
                        (*this).ActivePointers[(index) as usize] = pointer;
                        (*this).ActiveCount.postfix_inc();
                        return (pointer);
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl TemplateHeap {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut TemplateTypeClass) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_6_TEMPLATE_HEAP_CAPACITY as i32)) {
                'for_body: {
                    if (((*this).ActivePointers[(index) as usize]) == (pointer)) {
                        (*this).FreeFlag[(index) as usize] = true;
                        (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                        (*this).ActiveCount.postfix_dec();
                        return (1);
                    }
                }
                index.postfix_inc();
            }
        }
        return (0);
    }
}
pub static mut CdataCreateCalls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CdataCreateType_8: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub static mut CdataCreateCell_9: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
impl TemplateClass {}
pub unsafe fn stricmp_415(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as libc::c_char) as i32))
            && ((ca as i32) <= (('Z' as libc::c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as libc::c_char) as i32))
            && ((cb as i32) <= (('Z' as libc::c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        if ((ca as i32) == (0)) {
            return 0;
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Empty_12);
    std::cell::LazyCell::force(&*&raw const Clear_13);
    std::cell::LazyCell::force(&*&raw const Road01_14);
    std::cell::LazyCell::force(&*&raw const Road02_15);
    std::cell::LazyCell::force(&*&raw const Road03_16);
    std::cell::LazyCell::force(&*&raw const Road04_17);
    std::cell::LazyCell::force(&*&raw const Road05_18);
    std::cell::LazyCell::force(&*&raw const Road06_19);
    std::cell::LazyCell::force(&*&raw const Road07_20);
    std::cell::LazyCell::force(&*&raw const Road08_21);
    std::cell::LazyCell::force(&*&raw const Road09_22);
    std::cell::LazyCell::force(&*&raw const Road10_23);
    std::cell::LazyCell::force(&*&raw const Road11_24);
    std::cell::LazyCell::force(&*&raw const Road12_25);
    std::cell::LazyCell::force(&*&raw const Road13_26);
    std::cell::LazyCell::force(&*&raw const Road14_27);
    std::cell::LazyCell::force(&*&raw const Road15_28);
    std::cell::LazyCell::force(&*&raw const Road16_29);
    std::cell::LazyCell::force(&*&raw const Road17_30);
    std::cell::LazyCell::force(&*&raw const Road18_31);
    std::cell::LazyCell::force(&*&raw const Road19_32);
    std::cell::LazyCell::force(&*&raw const Road20_33);
    std::cell::LazyCell::force(&*&raw const Road21_34);
    std::cell::LazyCell::force(&*&raw const Road22_35);
    std::cell::LazyCell::force(&*&raw const Road23_36);
    std::cell::LazyCell::force(&*&raw const Road24_37);
    std::cell::LazyCell::force(&*&raw const Road25_38);
    std::cell::LazyCell::force(&*&raw const Road26_39);
    std::cell::LazyCell::force(&*&raw const Road27_40);
    std::cell::LazyCell::force(&*&raw const Road28_41);
    std::cell::LazyCell::force(&*&raw const Road29_42);
    std::cell::LazyCell::force(&*&raw const Road30_43);
    std::cell::LazyCell::force(&*&raw const Road31_44);
    std::cell::LazyCell::force(&*&raw const Road32_45);
    std::cell::LazyCell::force(&*&raw const Road33_46);
    std::cell::LazyCell::force(&*&raw const Road34_47);
    std::cell::LazyCell::force(&*&raw const Road35_48);
    std::cell::LazyCell::force(&*&raw const Road36_49);
    std::cell::LazyCell::force(&*&raw const Road37_50);
    std::cell::LazyCell::force(&*&raw const Road38_51);
    std::cell::LazyCell::force(&*&raw const Road39_52);
    std::cell::LazyCell::force(&*&raw const Road40_53);
    std::cell::LazyCell::force(&*&raw const Road41_54);
    std::cell::LazyCell::force(&*&raw const Road42_55);
    std::cell::LazyCell::force(&*&raw const Road43_56);
    std::cell::LazyCell::force(&*&raw const Road44_57);
    std::cell::LazyCell::force(&*&raw const Road45_58);
    std::cell::LazyCell::force(&*&raw const Water_59);
    std::cell::LazyCell::force(&*&raw const Water2_60);
    std::cell::LazyCell::force(&*&raw const Shore01_61);
    std::cell::LazyCell::force(&*&raw const Shore02_62);
    std::cell::LazyCell::force(&*&raw const Shore03_63);
    std::cell::LazyCell::force(&*&raw const Shore04_64);
    std::cell::LazyCell::force(&*&raw const Shore05_65);
    std::cell::LazyCell::force(&*&raw const Shore06_66);
    std::cell::LazyCell::force(&*&raw const Shore07_67);
    std::cell::LazyCell::force(&*&raw const Shore08_68);
    std::cell::LazyCell::force(&*&raw const Shore09_69);
    std::cell::LazyCell::force(&*&raw const Shore10_70);
    std::cell::LazyCell::force(&*&raw const Shore11_71);
    std::cell::LazyCell::force(&*&raw const Shore12_72);
    std::cell::LazyCell::force(&*&raw const Shore13_73);
    std::cell::LazyCell::force(&*&raw const Shore14_74);
    std::cell::LazyCell::force(&*&raw const Shore15_75);
    std::cell::LazyCell::force(&*&raw const Shore16_76);
    std::cell::LazyCell::force(&*&raw const Shore17_77);
    std::cell::LazyCell::force(&*&raw const Shore18_78);
    std::cell::LazyCell::force(&*&raw const Shore19_79);
    std::cell::LazyCell::force(&*&raw const Shore20_80);
    std::cell::LazyCell::force(&*&raw const Shore21_81);
    std::cell::LazyCell::force(&*&raw const Shore22_82);
    std::cell::LazyCell::force(&*&raw const Shore23_83);
    std::cell::LazyCell::force(&*&raw const Shore24_84);
    std::cell::LazyCell::force(&*&raw const Shore25_85);
    std::cell::LazyCell::force(&*&raw const Shore26_86);
    std::cell::LazyCell::force(&*&raw const Shore27_87);
    std::cell::LazyCell::force(&*&raw const Shore28_88);
    std::cell::LazyCell::force(&*&raw const Shore29_89);
    std::cell::LazyCell::force(&*&raw const Shore30_90);
    std::cell::LazyCell::force(&*&raw const Shore31_91);
    std::cell::LazyCell::force(&*&raw const Shore32_92);
    std::cell::LazyCell::force(&*&raw const Shore33_93);
    std::cell::LazyCell::force(&*&raw const Shore34_94);
    std::cell::LazyCell::force(&*&raw const Shore35_95);
    std::cell::LazyCell::force(&*&raw const Shore36_96);
    std::cell::LazyCell::force(&*&raw const Shore37_97);
    std::cell::LazyCell::force(&*&raw const Shore38_98);
    std::cell::LazyCell::force(&*&raw const Shore39_99);
    std::cell::LazyCell::force(&*&raw const Shore40_100);
    std::cell::LazyCell::force(&*&raw const Shore41_101);
    std::cell::LazyCell::force(&*&raw const Shore42_102);
    std::cell::LazyCell::force(&*&raw const Shore43_103);
    std::cell::LazyCell::force(&*&raw const Shore44_104);
    std::cell::LazyCell::force(&*&raw const Shore45_105);
    std::cell::LazyCell::force(&*&raw const Shore46_106);
    std::cell::LazyCell::force(&*&raw const Shore47_107);
    std::cell::LazyCell::force(&*&raw const Shore48_108);
    std::cell::LazyCell::force(&*&raw const Shore49_109);
    std::cell::LazyCell::force(&*&raw const Shore50_110);
    std::cell::LazyCell::force(&*&raw const Shore51_111);
    std::cell::LazyCell::force(&*&raw const Shore52_112);
    std::cell::LazyCell::force(&*&raw const Shore53_113);
    std::cell::LazyCell::force(&*&raw const Shore54_114);
    std::cell::LazyCell::force(&*&raw const Shore55_115);
    std::cell::LazyCell::force(&*&raw const Shore56_116);
    std::cell::LazyCell::force(&*&raw const Boulder1_117);
    std::cell::LazyCell::force(&*&raw const Boulder2_118);
    std::cell::LazyCell::force(&*&raw const Boulder3_119);
    std::cell::LazyCell::force(&*&raw const Boulder4_120);
    std::cell::LazyCell::force(&*&raw const Boulder5_121);
    std::cell::LazyCell::force(&*&raw const Boulder6_122);
    std::cell::LazyCell::force(&*&raw const Slope01_123);
    std::cell::LazyCell::force(&*&raw const Slope02_124);
    std::cell::LazyCell::force(&*&raw const Slope03_125);
    std::cell::LazyCell::force(&*&raw const Slope04_126);
    std::cell::LazyCell::force(&*&raw const Slope05_127);
    std::cell::LazyCell::force(&*&raw const Slope06_128);
    std::cell::LazyCell::force(&*&raw const Slope07_129);
    std::cell::LazyCell::force(&*&raw const Slope08_130);
    std::cell::LazyCell::force(&*&raw const Slope09_131);
    std::cell::LazyCell::force(&*&raw const Slope10_132);
    std::cell::LazyCell::force(&*&raw const Slope11_133);
    std::cell::LazyCell::force(&*&raw const Slope12_134);
    std::cell::LazyCell::force(&*&raw const Slope13_135);
    std::cell::LazyCell::force(&*&raw const Slope14_136);
    std::cell::LazyCell::force(&*&raw const Slope15_137);
    std::cell::LazyCell::force(&*&raw const Slope16_138);
    std::cell::LazyCell::force(&*&raw const Slope17_139);
    std::cell::LazyCell::force(&*&raw const Slope18_140);
    std::cell::LazyCell::force(&*&raw const Slope19_141);
    std::cell::LazyCell::force(&*&raw const Slope20_142);
    std::cell::LazyCell::force(&*&raw const Slope21_143);
    std::cell::LazyCell::force(&*&raw const Slope22_144);
    std::cell::LazyCell::force(&*&raw const Slope23_145);
    std::cell::LazyCell::force(&*&raw const Slope24_146);
    std::cell::LazyCell::force(&*&raw const Slope25_147);
    std::cell::LazyCell::force(&*&raw const Slope26_148);
    std::cell::LazyCell::force(&*&raw const Slope27_149);
    std::cell::LazyCell::force(&*&raw const Slope28_150);
    std::cell::LazyCell::force(&*&raw const Slope29_151);
    std::cell::LazyCell::force(&*&raw const Slope30_152);
    std::cell::LazyCell::force(&*&raw const Slope31_153);
    std::cell::LazyCell::force(&*&raw const Slope32_154);
    std::cell::LazyCell::force(&*&raw const Slope33_155);
    std::cell::LazyCell::force(&*&raw const Slope34_156);
    std::cell::LazyCell::force(&*&raw const Slope35_157);
    std::cell::LazyCell::force(&*&raw const Slope36_158);
    std::cell::LazyCell::force(&*&raw const Slope37_159);
    std::cell::LazyCell::force(&*&raw const Slope38_160);
    std::cell::LazyCell::force(&*&raw const Patch01_161);
    std::cell::LazyCell::force(&*&raw const Patch02_162);
    std::cell::LazyCell::force(&*&raw const Patch03_163);
    std::cell::LazyCell::force(&*&raw const Patch04_164);
    std::cell::LazyCell::force(&*&raw const Patch07_165);
    std::cell::LazyCell::force(&*&raw const Patch08_166);
    std::cell::LazyCell::force(&*&raw const Patch13_167);
    std::cell::LazyCell::force(&*&raw const Patch14_168);
    std::cell::LazyCell::force(&*&raw const Patch15_169);
    std::cell::LazyCell::force(&*&raw const River01_170);
    std::cell::LazyCell::force(&*&raw const River02_171);
    std::cell::LazyCell::force(&*&raw const River03_172);
    std::cell::LazyCell::force(&*&raw const River04_173);
    std::cell::LazyCell::force(&*&raw const River05_174);
    std::cell::LazyCell::force(&*&raw const River06_175);
    std::cell::LazyCell::force(&*&raw const River07_176);
    std::cell::LazyCell::force(&*&raw const River08_177);
    std::cell::LazyCell::force(&*&raw const River09_178);
    std::cell::LazyCell::force(&*&raw const River10_179);
    std::cell::LazyCell::force(&*&raw const River11_180);
    std::cell::LazyCell::force(&*&raw const River12_181);
    std::cell::LazyCell::force(&*&raw const River13_182);
    std::cell::LazyCell::force(&*&raw const River14_183);
    std::cell::LazyCell::force(&*&raw const River15_184);
    std::cell::LazyCell::force(&*&raw const Ford1_185);
    std::cell::LazyCell::force(&*&raw const Ford2_186);
    std::cell::LazyCell::force(&*&raw const Falls1_187);
    std::cell::LazyCell::force(&*&raw const Falls1a_188);
    std::cell::LazyCell::force(&*&raw const Falls2_189);
    std::cell::LazyCell::force(&*&raw const Falls2a_190);
    std::cell::LazyCell::force(&*&raw const Bridge1x_191);
    std::cell::LazyCell::force(&*&raw const Bridge1_192);
    std::cell::LazyCell::force(&*&raw const Bridge1h_193);
    std::cell::LazyCell::force(&*&raw const Bridge1d_194);
    std::cell::LazyCell::force(&*&raw const Bridge2x_195);
    std::cell::LazyCell::force(&*&raw const Bridge2_196);
    std::cell::LazyCell::force(&*&raw const Bridge2h_197);
    std::cell::LazyCell::force(&*&raw const Bridge2d_198);
    std::cell::LazyCell::force(&*&raw const Bridge1ax_199);
    std::cell::LazyCell::force(&*&raw const Bridge1a_200);
    std::cell::LazyCell::force(&*&raw const Bridge1b_201);
    std::cell::LazyCell::force(&*&raw const Bridge1c_202);
    std::cell::LazyCell::force(&*&raw const Bridge2ax_203);
    std::cell::LazyCell::force(&*&raw const Bridge2a_204);
    std::cell::LazyCell::force(&*&raw const Bridge2b_205);
    std::cell::LazyCell::force(&*&raw const Bridge2c_206);
    std::cell::LazyCell::force(&*&raw const Bridge3a_207);
    std::cell::LazyCell::force(&*&raw const Bridge3b_208);
    std::cell::LazyCell::force(&*&raw const Bridge3c_209);
    std::cell::LazyCell::force(&*&raw const Bridge3d_210);
    std::cell::LazyCell::force(&*&raw const Bridge3e_211);
    std::cell::LazyCell::force(&*&raw const Bridge3f_212);
    std::cell::LazyCell::force(&*&raw const ShoreCliff01_213);
    std::cell::LazyCell::force(&*&raw const ShoreCliff02_214);
    std::cell::LazyCell::force(&*&raw const ShoreCliff03_215);
    std::cell::LazyCell::force(&*&raw const ShoreCliff04_216);
    std::cell::LazyCell::force(&*&raw const ShoreCliff05_217);
    std::cell::LazyCell::force(&*&raw const ShoreCliff06_218);
    std::cell::LazyCell::force(&*&raw const ShoreCliff07_219);
    std::cell::LazyCell::force(&*&raw const ShoreCliff08_220);
    std::cell::LazyCell::force(&*&raw const ShoreCliff09_221);
    std::cell::LazyCell::force(&*&raw const ShoreCliff10_222);
    std::cell::LazyCell::force(&*&raw const ShoreCliff11_223);
    std::cell::LazyCell::force(&*&raw const ShoreCliff12_224);
    std::cell::LazyCell::force(&*&raw const ShoreCliff13_225);
    std::cell::LazyCell::force(&*&raw const ShoreCliff14_226);
    std::cell::LazyCell::force(&*&raw const ShoreCliff15_227);
    std::cell::LazyCell::force(&*&raw const ShoreCliff16_228);
    std::cell::LazyCell::force(&*&raw const ShoreCliff17_229);
    std::cell::LazyCell::force(&*&raw const ShoreCliff18_230);
    std::cell::LazyCell::force(&*&raw const ShoreCliff19_231);
    std::cell::LazyCell::force(&*&raw const ShoreCliff20_232);
    std::cell::LazyCell::force(&*&raw const ShoreCliff21_233);
    std::cell::LazyCell::force(&*&raw const ShoreCliff22_234);
    std::cell::LazyCell::force(&*&raw const ShoreCliff23_235);
    std::cell::LazyCell::force(&*&raw const ShoreCliff24_236);
    std::cell::LazyCell::force(&*&raw const ShoreCliff25_237);
    std::cell::LazyCell::force(&*&raw const ShoreCliff26_238);
    std::cell::LazyCell::force(&*&raw const ShoreCliff27_239);
    std::cell::LazyCell::force(&*&raw const ShoreCliff28_240);
    std::cell::LazyCell::force(&*&raw const ShoreCliff29_241);
    std::cell::LazyCell::force(&*&raw const ShoreCliff30_242);
    std::cell::LazyCell::force(&*&raw const ShoreCliff31_243);
    std::cell::LazyCell::force(&*&raw const ShoreCliff32_244);
    std::cell::LazyCell::force(&*&raw const ShoreCliff33_245);
    std::cell::LazyCell::force(&*&raw const ShoreCliff34_246);
    std::cell::LazyCell::force(&*&raw const ShoreCliff35_247);
    std::cell::LazyCell::force(&*&raw const ShoreCliff36_248);
    std::cell::LazyCell::force(&*&raw const ShoreCliff37_249);
    std::cell::LazyCell::force(&*&raw const ShoreCliff38_250);
    std::cell::LazyCell::force(&*&raw const Rough01_251);
    std::cell::LazyCell::force(&*&raw const Rough02_252);
    std::cell::LazyCell::force(&*&raw const Rough03_253);
    std::cell::LazyCell::force(&*&raw const Rough04_254);
    std::cell::LazyCell::force(&*&raw const Rough05_255);
    std::cell::LazyCell::force(&*&raw const Rough06_256);
    std::cell::LazyCell::force(&*&raw const Rough07_257);
    std::cell::LazyCell::force(&*&raw const Rough08_258);
    std::cell::LazyCell::force(&*&raw const Rough09_259);
    std::cell::LazyCell::force(&*&raw const Rough10_260);
    std::cell::LazyCell::force(&*&raw const Rough11_261);
    std::cell::LazyCell::force(&*&raw const RiverCliff01_262);
    std::cell::LazyCell::force(&*&raw const RiverCliff02_263);
    std::cell::LazyCell::force(&*&raw const RiverCliff03_264);
    std::cell::LazyCell::force(&*&raw const RiverCliff04_265);
    std::cell::LazyCell::force(&*&raw const F01_266);
    std::cell::LazyCell::force(&*&raw const F02_267);
    std::cell::LazyCell::force(&*&raw const F03_268);
    std::cell::LazyCell::force(&*&raw const F04_269);
    std::cell::LazyCell::force(&*&raw const F05_270);
    std::cell::LazyCell::force(&*&raw const F06_271);
    std::cell::LazyCell::force(&*&raw const ARRO0001_272);
    std::cell::LazyCell::force(&*&raw const ARRO0002_273);
    std::cell::LazyCell::force(&*&raw const ARRO0003_274);
    std::cell::LazyCell::force(&*&raw const ARRO0004_275);
    std::cell::LazyCell::force(&*&raw const ARRO0005_276);
    std::cell::LazyCell::force(&*&raw const ARRO0006_277);
    std::cell::LazyCell::force(&*&raw const ARRO0007_278);
    std::cell::LazyCell::force(&*&raw const ARRO0008_279);
    std::cell::LazyCell::force(&*&raw const ARRO0009_280);
    std::cell::LazyCell::force(&*&raw const ARRO0010_281);
    std::cell::LazyCell::force(&*&raw const ARRO0011_282);
    std::cell::LazyCell::force(&*&raw const ARRO0012_283);
    std::cell::LazyCell::force(&*&raw const ARRO0013_284);
    std::cell::LazyCell::force(&*&raw const ARRO0014_285);
    std::cell::LazyCell::force(&*&raw const ARRO0015_286);
    std::cell::LazyCell::force(&*&raw const FLOR0001_287);
    std::cell::LazyCell::force(&*&raw const FLOR0002_288);
    std::cell::LazyCell::force(&*&raw const FLOR0003_289);
    std::cell::LazyCell::force(&*&raw const FLOR0004_290);
    std::cell::LazyCell::force(&*&raw const FLOR0005_291);
    std::cell::LazyCell::force(&*&raw const FLOR0006_292);
    std::cell::LazyCell::force(&*&raw const FLOR0007_293);
    std::cell::LazyCell::force(&*&raw const GFLR0001_294);
    std::cell::LazyCell::force(&*&raw const GFLR0002_295);
    std::cell::LazyCell::force(&*&raw const GFLR0003_296);
    std::cell::LazyCell::force(&*&raw const GFLR0004_297);
    std::cell::LazyCell::force(&*&raw const GFLR0005_298);
    std::cell::LazyCell::force(&*&raw const GSTR0001_299);
    std::cell::LazyCell::force(&*&raw const GSTR0002_300);
    std::cell::LazyCell::force(&*&raw const GSTR0003_301);
    std::cell::LazyCell::force(&*&raw const GSTR0004_302);
    std::cell::LazyCell::force(&*&raw const GSTR0005_303);
    std::cell::LazyCell::force(&*&raw const GSTR0006_304);
    std::cell::LazyCell::force(&*&raw const GSTR0007_305);
    std::cell::LazyCell::force(&*&raw const GSTR0008_306);
    std::cell::LazyCell::force(&*&raw const GSTR0009_307);
    std::cell::LazyCell::force(&*&raw const GSTR0010_308);
    std::cell::LazyCell::force(&*&raw const GSTR0011_309);
    std::cell::LazyCell::force(&*&raw const LWAL0001_310);
    std::cell::LazyCell::force(&*&raw const LWAL0002_311);
    std::cell::LazyCell::force(&*&raw const LWAL0003_312);
    std::cell::LazyCell::force(&*&raw const LWAL0004_313);
    std::cell::LazyCell::force(&*&raw const LWAL0005_314);
    std::cell::LazyCell::force(&*&raw const LWAL0006_315);
    std::cell::LazyCell::force(&*&raw const LWAL0007_316);
    std::cell::LazyCell::force(&*&raw const LWAL0008_317);
    std::cell::LazyCell::force(&*&raw const LWAL0009_318);
    std::cell::LazyCell::force(&*&raw const LWAL0010_319);
    std::cell::LazyCell::force(&*&raw const LWAL0011_320);
    std::cell::LazyCell::force(&*&raw const LWAL0012_321);
    std::cell::LazyCell::force(&*&raw const LWAL0013_322);
    std::cell::LazyCell::force(&*&raw const LWAL0014_323);
    std::cell::LazyCell::force(&*&raw const LWAL0015_324);
    std::cell::LazyCell::force(&*&raw const LWAL0016_325);
    std::cell::LazyCell::force(&*&raw const LWAL0017_326);
    std::cell::LazyCell::force(&*&raw const LWAL0018_327);
    std::cell::LazyCell::force(&*&raw const LWAL0019_328);
    std::cell::LazyCell::force(&*&raw const LWAL0020_329);
    std::cell::LazyCell::force(&*&raw const LWAL0021_330);
    std::cell::LazyCell::force(&*&raw const LWAL0022_331);
    std::cell::LazyCell::force(&*&raw const LWAL0023_332);
    std::cell::LazyCell::force(&*&raw const LWAL0024_333);
    std::cell::LazyCell::force(&*&raw const LWAL0025_334);
    std::cell::LazyCell::force(&*&raw const LWAL0026_335);
    std::cell::LazyCell::force(&*&raw const LWAL0027_336);
    std::cell::LazyCell::force(&*&raw const STRP0001_337);
    std::cell::LazyCell::force(&*&raw const STRP0002_338);
    std::cell::LazyCell::force(&*&raw const STRP0003_339);
    std::cell::LazyCell::force(&*&raw const STRP0004_340);
    std::cell::LazyCell::force(&*&raw const STRP0005_341);
    std::cell::LazyCell::force(&*&raw const STRP0006_342);
    std::cell::LazyCell::force(&*&raw const STRP0007_343);
    std::cell::LazyCell::force(&*&raw const STRP0008_344);
    std::cell::LazyCell::force(&*&raw const STRP0009_345);
    std::cell::LazyCell::force(&*&raw const STRP0010_346);
    std::cell::LazyCell::force(&*&raw const STRP0011_347);
    std::cell::LazyCell::force(&*&raw const WALL0001_348);
    std::cell::LazyCell::force(&*&raw const WALL0002_349);
    std::cell::LazyCell::force(&*&raw const WALL0003_350);
    std::cell::LazyCell::force(&*&raw const WALL0004_351);
    std::cell::LazyCell::force(&*&raw const WALL0005_352);
    std::cell::LazyCell::force(&*&raw const WALL0006_353);
    std::cell::LazyCell::force(&*&raw const WALL0007_354);
    std::cell::LazyCell::force(&*&raw const WALL0008_355);
    std::cell::LazyCell::force(&*&raw const WALL0009_356);
    std::cell::LazyCell::force(&*&raw const WALL0010_357);
    std::cell::LazyCell::force(&*&raw const WALL0011_358);
    std::cell::LazyCell::force(&*&raw const WALL0012_359);
    std::cell::LazyCell::force(&*&raw const WALL0013_360);
    std::cell::LazyCell::force(&*&raw const WALL0014_361);
    std::cell::LazyCell::force(&*&raw const WALL0015_362);
    std::cell::LazyCell::force(&*&raw const WALL0016_363);
    std::cell::LazyCell::force(&*&raw const WALL0017_364);
    std::cell::LazyCell::force(&*&raw const WALL0018_365);
    std::cell::LazyCell::force(&*&raw const WALL0019_366);
    std::cell::LazyCell::force(&*&raw const WALL0020_367);
    std::cell::LazyCell::force(&*&raw const WALL0021_368);
    std::cell::LazyCell::force(&*&raw const WALL0022_369);
    std::cell::LazyCell::force(&*&raw const WALL0023_370);
    std::cell::LazyCell::force(&*&raw const WALL0024_371);
    std::cell::LazyCell::force(&*&raw const WALL0025_372);
    std::cell::LazyCell::force(&*&raw const WALL0026_373);
    std::cell::LazyCell::force(&*&raw const WALL0027_374);
    std::cell::LazyCell::force(&*&raw const WALL0028_375);
    std::cell::LazyCell::force(&*&raw const WALL0029_376);
    std::cell::LazyCell::force(&*&raw const WALL0030_377);
    std::cell::LazyCell::force(&*&raw const WALL0031_378);
    std::cell::LazyCell::force(&*&raw const WALL0032_379);
    std::cell::LazyCell::force(&*&raw const WALL0033_380);
    std::cell::LazyCell::force(&*&raw const WALL0034_381);
    std::cell::LazyCell::force(&*&raw const WALL0035_382);
    std::cell::LazyCell::force(&*&raw const WALL0036_383);
    std::cell::LazyCell::force(&*&raw const WALL0037_384);
    std::cell::LazyCell::force(&*&raw const WALL0038_385);
    std::cell::LazyCell::force(&*&raw const WALL0039_386);
    std::cell::LazyCell::force(&*&raw const WALL0040_387);
    std::cell::LazyCell::force(&*&raw const WALL0041_388);
    std::cell::LazyCell::force(&*&raw const WALL0042_389);
    std::cell::LazyCell::force(&*&raw const WALL0043_390);
    std::cell::LazyCell::force(&*&raw const WALL0044_391);
    std::cell::LazyCell::force(&*&raw const WALL0045_392);
    std::cell::LazyCell::force(&*&raw const WALL0046_393);
    std::cell::LazyCell::force(&*&raw const WALL0047_394);
    std::cell::LazyCell::force(&*&raw const WALL0048_395);
    std::cell::LazyCell::force(&*&raw const WALL0049_396);
    std::cell::LazyCell::force(&*&raw const Xtra0001_397);
    std::cell::LazyCell::force(&*&raw const Xtra0002_398);
    std::cell::LazyCell::force(&*&raw const Xtra0003_399);
    std::cell::LazyCell::force(&*&raw const Xtra0004_400);
    std::cell::LazyCell::force(&*&raw const Xtra0005_401);
    std::cell::LazyCell::force(&*&raw const Xtra0006_402);
    std::cell::LazyCell::force(&*&raw const Xtra0007_403);
    std::cell::LazyCell::force(&*&raw const Xtra0008_404);
    std::cell::LazyCell::force(&*&raw const Xtra0009_405);
    std::cell::LazyCell::force(&*&raw const Xtra0010_406);
    std::cell::LazyCell::force(&*&raw const Xtra0011_407);
    std::cell::LazyCell::force(&*&raw const Xtra0012_408);
    std::cell::LazyCell::force(&*&raw const Xtra0013_409);
    std::cell::LazyCell::force(&*&raw const Xtra0014_410);
    std::cell::LazyCell::force(&*&raw const Xtra0015_411);
    std::cell::LazyCell::force(&*&raw const Xtra0016_412);
    std::cell::LazyCell::force(&*&raw const Theaters_0);
    std::cell::LazyCell::force(&*&raw const CDATA_MAP_417);
    std::cell::LazyCell::force(&*&raw const CDATA_CONTROL_418);
    std::cell::LazyCell::force(&*&raw const TemplateTypes_11);
    std::cell::LazyCell::force(&*&raw const CdataCreateCalls_7);
    std::cell::LazyCell::force(&*&raw const CdataCreateType_8);
    std::cell::LazyCell::force(&*&raw const CdataCreateCell_9);
}
