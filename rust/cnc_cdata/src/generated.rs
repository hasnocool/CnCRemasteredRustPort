use std::ffi::{c_char, c_void};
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
pub type LandType = c_char;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
pub type HousesType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        return (unsafe { MixFileClass::Retrieve(filename) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IconsetClass {}
impl IconsetClass {
pub unsafe fn Map_Width(this: *const Self) -> i32 {
        return 4;
    }
pub unsafe fn Map_Height(this: *const Self) -> i32 {
        return 3;
    }
pub unsafe fn Control_Map(this: *const Self) -> *const u8 {
        return (*CDATA_CONTROL_418_get_mut()).as_ptr();
    }
pub unsafe fn Map_Data(this: *const Self) -> *const u8 {
        return (*CDATA_MAP_417_get_mut()).as_ptr();
    }
}
pub unsafe fn Get_IconSet_MapWidth_1(mut _a0: *const c_void) -> i32 {
    return 4;
}
pub unsafe fn Get_IconSet_MapHeight_2(mut _a0: *const c_void) -> i32 {
    return 3;
}
pub unsafe fn Coord_Whole_3(mut coord: u32) -> u32 {
    return ((coord) & (4278255360_u32));
}
pub unsafe fn _makepath_4(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {}
pub type anon_6 = u32;
pub const anon_6_TEMPLATE_HEAP_CAPACITY: anon_6 = 512;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {
    pub Type: TemplateType,
    pub Cell: i16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
        (*this).RTTI = rtti;
        (*this).ID = id;
        (*this).FullName = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // `TYPE.H:50-100`, the flattened `AbstractTypeClass` prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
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
        mut name: *const c_char,
    ) {
        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    // `TYPE.H:50-317`, the flattened base prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
    pub Type: TemplateType,
    pub Theater: u8,
    pub Width: u8,
    pub Height: u8,
}
impl Default for TemplateTypeClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
}
impl TemplateTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut iconset: TemplateType,
        mut theater: i32,
        mut ininame: *const c_char,
        mut fullname: i32,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_TEMPLATETYPE,
            (iconset as i32),
            false,
            true,
            false,
            false,
            true,
            true,
            false,
            fullname,
            ininame,
        );

        (&raw mut (*this).Type).write(iconset);
        (&raw mut (*this).Theater).write((theater as u8));
        (&raw mut (*this).Width).write(0_u8);
        (&raw mut (*this).Height).write(0_u8);
    }
pub unsafe fn operator_new_3(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn operator_new_2(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TemplateHeap::Alloc(
                &raw mut (*TemplateTypes_11_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (unsafe {
            TemplateHeap::Free(
                &raw mut (*TemplateTypes_11_get_mut()),
                (ptr as *mut TemplateTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Clear_13_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Water_59_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Water2_60_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore01_61_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore02_62_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore03_63_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore04_64_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore05_65_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore06_66_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore07_67_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore08_68_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore09_69_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore10_70_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore11_71_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore12_72_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore13_73_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore14_74_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore15_75_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore16_76_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore17_77_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore18_78_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore19_79_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore20_80_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore21_81_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore22_82_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore23_83_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore24_84_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore25_85_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore26_86_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore27_87_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore28_88_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore29_89_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore30_90_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore31_91_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore32_92_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore33_93_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore34_94_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore35_95_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore36_96_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore37_97_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore38_98_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore39_99_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore40_100_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore41_101_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore42_102_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore43_103_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore44_104_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore45_105_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore46_106_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore47_107_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore48_108_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore49_109_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore50_110_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore51_111_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore52_112_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore53_113_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore54_114_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore55_115_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Shore56_116_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff01_213_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff02_214_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff03_215_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff04_216_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff05_217_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff06_218_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff07_219_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff08_220_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff09_221_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff10_222_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff11_223_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff12_224_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff13_225_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff14_226_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff15_227_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff16_228_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff17_229_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff18_230_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff19_231_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff20_232_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff21_233_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff22_234_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff23_235_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff24_236_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff25_237_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff26_238_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff27_239_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff28_240_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff29_241_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff30_242_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff31_243_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff32_244_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff33_245_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff34_246_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff35_247_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff36_248_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff37_249_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ShoreCliff38_250_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder1_117_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder2_118_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder3_119_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder4_120_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder5_121_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Boulder6_122_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch01_161_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch02_162_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch03_163_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch04_164_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch07_165_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch08_166_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch13_167_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch14_168_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Patch15_169_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River01_170_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River02_171_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River03_172_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River04_173_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River05_174_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River06_175_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River07_176_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River08_177_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River09_178_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River10_179_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River11_180_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River12_181_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River13_182_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Falls1_187_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Falls1a_188_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Falls2_189_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Falls2a_190_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Ford1_185_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Ford2_186_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1_192_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1d_194_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2_196_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2d_198_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope01_123_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope02_124_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope03_125_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope04_126_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope05_127_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope06_128_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope07_129_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope08_130_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope09_131_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope10_132_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope11_133_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope12_134_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope13_135_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope14_136_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope15_137_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope16_138_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope17_139_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope18_140_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope19_141_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope20_142_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope21_143_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope22_144_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope23_145_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope24_146_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope25_147_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope26_148_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope27_149_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope28_150_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope29_151_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope30_152_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope31_153_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope32_154_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope33_155_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope34_156_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope35_157_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope36_158_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope37_159_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Slope38_160_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road01_14_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road02_15_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road03_16_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road04_17_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road05_18_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road06_19_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road07_20_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road08_21_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road09_22_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road10_23_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road11_24_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road12_25_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road13_26_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road14_27_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road15_28_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road16_29_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road17_30_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road18_31_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road19_32_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road20_33_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road21_34_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road22_35_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road23_36_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road24_37_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road25_38_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road26_39_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road27_40_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road28_41_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road29_42_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road30_43_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road31_44_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road32_45_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road33_46_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road34_47_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road35_48_get_mut();
                let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road36_49_get_mut();
        (unsafe { _Watcom_Ugh_Hack_413() });
    }
pub unsafe fn Land_Type(this: *const Self, mut icon: i32) -> LandType {
        let mut icontrol: *const IconsetClass =
            ((unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) }) as *const IconsetClass);
        if !((icontrol).is_null()) {
            let mut map: *const u8 = (unsafe { IconsetClass::Control_Map(&raw const (*icontrol)) });
            if !((map).is_null()) {
                return ((*_land_414_get_mut())[(*map.offset(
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
pub unsafe fn From_Name(mut name: *const c_char) -> TemplateType {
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
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut ptr: *mut i16 = std::ptr::null_mut();
        let mut iconset: *const IconsetClass =
            ((unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) }) as *const IconsetClass);
        let mut map: *const u8 = (unsafe { IconsetClass::Map_Data(&raw const (*iconset)) });
        ptr = (&mut (*_occupy_416_get_mut())[(0) as usize]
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
        return ((&mut (*_occupy_416_get_mut())[(0) as usize]
            as *mut i16) as *mut i16 as *const i16);
    }
pub unsafe fn Init(mut theater: TheaterType) {
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        let mut ptr: *const c_void = std::ptr::null();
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
                                (*Theaters_0_get_mut())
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
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
            TemplateClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
            TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p as *mut ObjectClass
        });
    }
pub unsafe fn One_Time() {}
pub unsafe fn As_Reference(mut type_: TemplateType) -> *mut TemplateTypeClass {
        return &mut (*(unsafe {
            TemplateHeap::Ptr(
                &raw const (*TemplateTypes_11_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_3(coord) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TemplateHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Empty_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Empty_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Empty_12_SyncCell<T> {}
unsafe impl<T> Send for Empty_12_SyncCell<T> {}

unsafe fn __static_init_Empty_12() -> Empty_12_SyncCell<TemplateTypeClass> {
    Empty_12_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Empty_12: std::sync::OnceLock<Empty_12_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Empty_12_get() -> &'static TemplateTypeClass {
    &Empty_12.get_or_init(|| unsafe { __static_init_Empty_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Empty_12_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Empty_12.get_or_init(|| unsafe { __static_init_Empty_12() });
    &mut (*(cell as *const Empty_12_SyncCell<TemplateTypeClass> as *mut Empty_12_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clear_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Clear_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clear_13_SyncCell<T> {}
unsafe impl<T> Send for Clear_13_SyncCell<T> {}

unsafe fn __static_init_Clear_13() -> Clear_13_SyncCell<TemplateTypeClass> {
    Clear_13_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Clear_13: std::sync::OnceLock<Clear_13_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clear_13_get() -> &'static TemplateTypeClass {
    &Clear_13.get_or_init(|| unsafe { __static_init_Clear_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clear_13_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Clear_13.get_or_init(|| unsafe { __static_init_Clear_13() });
    &mut (*(cell as *const Clear_13_SyncCell<TemplateTypeClass> as *mut Clear_13_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road01_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Road01_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road01_14_SyncCell<T> {}
unsafe impl<T> Send for Road01_14_SyncCell<T> {}

unsafe fn __static_init_Road01_14() -> Road01_14_SyncCell<TemplateTypeClass> {
    Road01_14_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road01_14: std::sync::OnceLock<Road01_14_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road01_14_get() -> &'static TemplateTypeClass {
    &Road01_14.get_or_init(|| unsafe { __static_init_Road01_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road01_14_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road01_14.get_or_init(|| unsafe { __static_init_Road01_14() });
    &mut (*(cell as *const Road01_14_SyncCell<TemplateTypeClass> as *mut Road01_14_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road02_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Road02_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road02_15_SyncCell<T> {}
unsafe impl<T> Send for Road02_15_SyncCell<T> {}

unsafe fn __static_init_Road02_15() -> Road02_15_SyncCell<TemplateTypeClass> {
    Road02_15_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road02_15: std::sync::OnceLock<Road02_15_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road02_15_get() -> &'static TemplateTypeClass {
    &Road02_15.get_or_init(|| unsafe { __static_init_Road02_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road02_15_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road02_15.get_or_init(|| unsafe { __static_init_Road02_15() });
    &mut (*(cell as *const Road02_15_SyncCell<TemplateTypeClass> as *mut Road02_15_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road03_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Road03_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road03_16_SyncCell<T> {}
unsafe impl<T> Send for Road03_16_SyncCell<T> {}

unsafe fn __static_init_Road03_16() -> Road03_16_SyncCell<TemplateTypeClass> {
    Road03_16_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road03_16: std::sync::OnceLock<Road03_16_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road03_16_get() -> &'static TemplateTypeClass {
    &Road03_16.get_or_init(|| unsafe { __static_init_Road03_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road03_16_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road03_16.get_or_init(|| unsafe { __static_init_Road03_16() });
    &mut (*(cell as *const Road03_16_SyncCell<TemplateTypeClass> as *mut Road03_16_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road04_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Road04_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road04_17_SyncCell<T> {}
unsafe impl<T> Send for Road04_17_SyncCell<T> {}

unsafe fn __static_init_Road04_17() -> Road04_17_SyncCell<TemplateTypeClass> {
    Road04_17_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road04_17: std::sync::OnceLock<Road04_17_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road04_17_get() -> &'static TemplateTypeClass {
    &Road04_17.get_or_init(|| unsafe { __static_init_Road04_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road04_17_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road04_17.get_or_init(|| unsafe { __static_init_Road04_17() });
    &mut (*(cell as *const Road04_17_SyncCell<TemplateTypeClass> as *mut Road04_17_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road05_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Road05_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road05_18_SyncCell<T> {}
unsafe impl<T> Send for Road05_18_SyncCell<T> {}

unsafe fn __static_init_Road05_18() -> Road05_18_SyncCell<TemplateTypeClass> {
    Road05_18_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road05_18: std::sync::OnceLock<Road05_18_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road05_18_get() -> &'static TemplateTypeClass {
    &Road05_18.get_or_init(|| unsafe { __static_init_Road05_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road05_18_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road05_18.get_or_init(|| unsafe { __static_init_Road05_18() });
    &mut (*(cell as *const Road05_18_SyncCell<TemplateTypeClass> as *mut Road05_18_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road06_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Road06_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road06_19_SyncCell<T> {}
unsafe impl<T> Send for Road06_19_SyncCell<T> {}

unsafe fn __static_init_Road06_19() -> Road06_19_SyncCell<TemplateTypeClass> {
    Road06_19_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road06_19: std::sync::OnceLock<Road06_19_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road06_19_get() -> &'static TemplateTypeClass {
    &Road06_19.get_or_init(|| unsafe { __static_init_Road06_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road06_19_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road06_19.get_or_init(|| unsafe { __static_init_Road06_19() });
    &mut (*(cell as *const Road06_19_SyncCell<TemplateTypeClass> as *mut Road06_19_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road07_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Road07_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road07_20_SyncCell<T> {}
unsafe impl<T> Send for Road07_20_SyncCell<T> {}

unsafe fn __static_init_Road07_20() -> Road07_20_SyncCell<TemplateTypeClass> {
    Road07_20_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road07_20: std::sync::OnceLock<Road07_20_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road07_20_get() -> &'static TemplateTypeClass {
    &Road07_20.get_or_init(|| unsafe { __static_init_Road07_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road07_20_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road07_20.get_or_init(|| unsafe { __static_init_Road07_20() });
    &mut (*(cell as *const Road07_20_SyncCell<TemplateTypeClass> as *mut Road07_20_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road08_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Road08_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road08_21_SyncCell<T> {}
unsafe impl<T> Send for Road08_21_SyncCell<T> {}

unsafe fn __static_init_Road08_21() -> Road08_21_SyncCell<TemplateTypeClass> {
    Road08_21_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road08_21: std::sync::OnceLock<Road08_21_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road08_21_get() -> &'static TemplateTypeClass {
    &Road08_21.get_or_init(|| unsafe { __static_init_Road08_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road08_21_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road08_21.get_or_init(|| unsafe { __static_init_Road08_21() });
    &mut (*(cell as *const Road08_21_SyncCell<TemplateTypeClass> as *mut Road08_21_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road09_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Road09_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road09_22_SyncCell<T> {}
unsafe impl<T> Send for Road09_22_SyncCell<T> {}

unsafe fn __static_init_Road09_22() -> Road09_22_SyncCell<TemplateTypeClass> {
    Road09_22_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road09_22: std::sync::OnceLock<Road09_22_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road09_22_get() -> &'static TemplateTypeClass {
    &Road09_22.get_or_init(|| unsafe { __static_init_Road09_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road09_22_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road09_22.get_or_init(|| unsafe { __static_init_Road09_22() });
    &mut (*(cell as *const Road09_22_SyncCell<TemplateTypeClass> as *mut Road09_22_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road10_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Road10_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road10_23_SyncCell<T> {}
unsafe impl<T> Send for Road10_23_SyncCell<T> {}

unsafe fn __static_init_Road10_23() -> Road10_23_SyncCell<TemplateTypeClass> {
    Road10_23_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road10_23: std::sync::OnceLock<Road10_23_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road10_23_get() -> &'static TemplateTypeClass {
    &Road10_23.get_or_init(|| unsafe { __static_init_Road10_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road10_23_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road10_23.get_or_init(|| unsafe { __static_init_Road10_23() });
    &mut (*(cell as *const Road10_23_SyncCell<TemplateTypeClass> as *mut Road10_23_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road11_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Road11_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road11_24_SyncCell<T> {}
unsafe impl<T> Send for Road11_24_SyncCell<T> {}

unsafe fn __static_init_Road11_24() -> Road11_24_SyncCell<TemplateTypeClass> {
    Road11_24_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road11_24: std::sync::OnceLock<Road11_24_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road11_24_get() -> &'static TemplateTypeClass {
    &Road11_24.get_or_init(|| unsafe { __static_init_Road11_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road11_24_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road11_24.get_or_init(|| unsafe { __static_init_Road11_24() });
    &mut (*(cell as *const Road11_24_SyncCell<TemplateTypeClass> as *mut Road11_24_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road12_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Road12_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road12_25_SyncCell<T> {}
unsafe impl<T> Send for Road12_25_SyncCell<T> {}

unsafe fn __static_init_Road12_25() -> Road12_25_SyncCell<TemplateTypeClass> {
    Road12_25_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road12_25: std::sync::OnceLock<Road12_25_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road12_25_get() -> &'static TemplateTypeClass {
    &Road12_25.get_or_init(|| unsafe { __static_init_Road12_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road12_25_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road12_25.get_or_init(|| unsafe { __static_init_Road12_25() });
    &mut (*(cell as *const Road12_25_SyncCell<TemplateTypeClass> as *mut Road12_25_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road13_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Road13_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road13_26_SyncCell<T> {}
unsafe impl<T> Send for Road13_26_SyncCell<T> {}

unsafe fn __static_init_Road13_26() -> Road13_26_SyncCell<TemplateTypeClass> {
    Road13_26_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road13_26: std::sync::OnceLock<Road13_26_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road13_26_get() -> &'static TemplateTypeClass {
    &Road13_26.get_or_init(|| unsafe { __static_init_Road13_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road13_26_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road13_26.get_or_init(|| unsafe { __static_init_Road13_26() });
    &mut (*(cell as *const Road13_26_SyncCell<TemplateTypeClass> as *mut Road13_26_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road14_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Road14_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road14_27_SyncCell<T> {}
unsafe impl<T> Send for Road14_27_SyncCell<T> {}

unsafe fn __static_init_Road14_27() -> Road14_27_SyncCell<TemplateTypeClass> {
    Road14_27_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road14_27: std::sync::OnceLock<Road14_27_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road14_27_get() -> &'static TemplateTypeClass {
    &Road14_27.get_or_init(|| unsafe { __static_init_Road14_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road14_27_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road14_27.get_or_init(|| unsafe { __static_init_Road14_27() });
    &mut (*(cell as *const Road14_27_SyncCell<TemplateTypeClass> as *mut Road14_27_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road15_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Road15_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road15_28_SyncCell<T> {}
unsafe impl<T> Send for Road15_28_SyncCell<T> {}

unsafe fn __static_init_Road15_28() -> Road15_28_SyncCell<TemplateTypeClass> {
    Road15_28_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road15_28: std::sync::OnceLock<Road15_28_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road15_28_get() -> &'static TemplateTypeClass {
    &Road15_28.get_or_init(|| unsafe { __static_init_Road15_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road15_28_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road15_28.get_or_init(|| unsafe { __static_init_Road15_28() });
    &mut (*(cell as *const Road15_28_SyncCell<TemplateTypeClass> as *mut Road15_28_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road16_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Road16_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road16_29_SyncCell<T> {}
unsafe impl<T> Send for Road16_29_SyncCell<T> {}

unsafe fn __static_init_Road16_29() -> Road16_29_SyncCell<TemplateTypeClass> {
    Road16_29_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road16_29: std::sync::OnceLock<Road16_29_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road16_29_get() -> &'static TemplateTypeClass {
    &Road16_29.get_or_init(|| unsafe { __static_init_Road16_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road16_29_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road16_29.get_or_init(|| unsafe { __static_init_Road16_29() });
    &mut (*(cell as *const Road16_29_SyncCell<TemplateTypeClass> as *mut Road16_29_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road17_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Road17_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road17_30_SyncCell<T> {}
unsafe impl<T> Send for Road17_30_SyncCell<T> {}

unsafe fn __static_init_Road17_30() -> Road17_30_SyncCell<TemplateTypeClass> {
    Road17_30_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road17_30: std::sync::OnceLock<Road17_30_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road17_30_get() -> &'static TemplateTypeClass {
    &Road17_30.get_or_init(|| unsafe { __static_init_Road17_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road17_30_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road17_30.get_or_init(|| unsafe { __static_init_Road17_30() });
    &mut (*(cell as *const Road17_30_SyncCell<TemplateTypeClass> as *mut Road17_30_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road18_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Road18_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road18_31_SyncCell<T> {}
unsafe impl<T> Send for Road18_31_SyncCell<T> {}

unsafe fn __static_init_Road18_31() -> Road18_31_SyncCell<TemplateTypeClass> {
    Road18_31_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road18_31: std::sync::OnceLock<Road18_31_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road18_31_get() -> &'static TemplateTypeClass {
    &Road18_31.get_or_init(|| unsafe { __static_init_Road18_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road18_31_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road18_31.get_or_init(|| unsafe { __static_init_Road18_31() });
    &mut (*(cell as *const Road18_31_SyncCell<TemplateTypeClass> as *mut Road18_31_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road19_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Road19_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road19_32_SyncCell<T> {}
unsafe impl<T> Send for Road19_32_SyncCell<T> {}

unsafe fn __static_init_Road19_32() -> Road19_32_SyncCell<TemplateTypeClass> {
    Road19_32_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road19_32: std::sync::OnceLock<Road19_32_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road19_32_get() -> &'static TemplateTypeClass {
    &Road19_32.get_or_init(|| unsafe { __static_init_Road19_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road19_32_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road19_32.get_or_init(|| unsafe { __static_init_Road19_32() });
    &mut (*(cell as *const Road19_32_SyncCell<TemplateTypeClass> as *mut Road19_32_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road20_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Road20_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road20_33_SyncCell<T> {}
unsafe impl<T> Send for Road20_33_SyncCell<T> {}

unsafe fn __static_init_Road20_33() -> Road20_33_SyncCell<TemplateTypeClass> {
    Road20_33_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road20_33: std::sync::OnceLock<Road20_33_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road20_33_get() -> &'static TemplateTypeClass {
    &Road20_33.get_or_init(|| unsafe { __static_init_Road20_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road20_33_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road20_33.get_or_init(|| unsafe { __static_init_Road20_33() });
    &mut (*(cell as *const Road20_33_SyncCell<TemplateTypeClass> as *mut Road20_33_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road21_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Road21_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road21_34_SyncCell<T> {}
unsafe impl<T> Send for Road21_34_SyncCell<T> {}

unsafe fn __static_init_Road21_34() -> Road21_34_SyncCell<TemplateTypeClass> {
    Road21_34_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road21_34: std::sync::OnceLock<Road21_34_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road21_34_get() -> &'static TemplateTypeClass {
    &Road21_34.get_or_init(|| unsafe { __static_init_Road21_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road21_34_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road21_34.get_or_init(|| unsafe { __static_init_Road21_34() });
    &mut (*(cell as *const Road21_34_SyncCell<TemplateTypeClass> as *mut Road21_34_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road22_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Road22_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road22_35_SyncCell<T> {}
unsafe impl<T> Send for Road22_35_SyncCell<T> {}

unsafe fn __static_init_Road22_35() -> Road22_35_SyncCell<TemplateTypeClass> {
    Road22_35_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road22_35: std::sync::OnceLock<Road22_35_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road22_35_get() -> &'static TemplateTypeClass {
    &Road22_35.get_or_init(|| unsafe { __static_init_Road22_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road22_35_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road22_35.get_or_init(|| unsafe { __static_init_Road22_35() });
    &mut (*(cell as *const Road22_35_SyncCell<TemplateTypeClass> as *mut Road22_35_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road23_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Road23_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road23_36_SyncCell<T> {}
unsafe impl<T> Send for Road23_36_SyncCell<T> {}

unsafe fn __static_init_Road23_36() -> Road23_36_SyncCell<TemplateTypeClass> {
    Road23_36_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road23_36: std::sync::OnceLock<Road23_36_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road23_36_get() -> &'static TemplateTypeClass {
    &Road23_36.get_or_init(|| unsafe { __static_init_Road23_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road23_36_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road23_36.get_or_init(|| unsafe { __static_init_Road23_36() });
    &mut (*(cell as *const Road23_36_SyncCell<TemplateTypeClass> as *mut Road23_36_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road24_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Road24_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road24_37_SyncCell<T> {}
unsafe impl<T> Send for Road24_37_SyncCell<T> {}

unsafe fn __static_init_Road24_37() -> Road24_37_SyncCell<TemplateTypeClass> {
    Road24_37_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road24_37: std::sync::OnceLock<Road24_37_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road24_37_get() -> &'static TemplateTypeClass {
    &Road24_37.get_or_init(|| unsafe { __static_init_Road24_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road24_37_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road24_37.get_or_init(|| unsafe { __static_init_Road24_37() });
    &mut (*(cell as *const Road24_37_SyncCell<TemplateTypeClass> as *mut Road24_37_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road25_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Road25_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road25_38_SyncCell<T> {}
unsafe impl<T> Send for Road25_38_SyncCell<T> {}

unsafe fn __static_init_Road25_38() -> Road25_38_SyncCell<TemplateTypeClass> {
    Road25_38_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road25_38: std::sync::OnceLock<Road25_38_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road25_38_get() -> &'static TemplateTypeClass {
    &Road25_38.get_or_init(|| unsafe { __static_init_Road25_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road25_38_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road25_38.get_or_init(|| unsafe { __static_init_Road25_38() });
    &mut (*(cell as *const Road25_38_SyncCell<TemplateTypeClass> as *mut Road25_38_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road26_39_SyncCell<T>(T);
impl<T> std::ops::Deref for Road26_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road26_39_SyncCell<T> {}
unsafe impl<T> Send for Road26_39_SyncCell<T> {}

unsafe fn __static_init_Road26_39() -> Road26_39_SyncCell<TemplateTypeClass> {
    Road26_39_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road26_39: std::sync::OnceLock<Road26_39_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road26_39_get() -> &'static TemplateTypeClass {
    &Road26_39.get_or_init(|| unsafe { __static_init_Road26_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road26_39_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road26_39.get_or_init(|| unsafe { __static_init_Road26_39() });
    &mut (*(cell as *const Road26_39_SyncCell<TemplateTypeClass> as *mut Road26_39_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road27_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Road27_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road27_40_SyncCell<T> {}
unsafe impl<T> Send for Road27_40_SyncCell<T> {}

unsafe fn __static_init_Road27_40() -> Road27_40_SyncCell<TemplateTypeClass> {
    Road27_40_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road27_40: std::sync::OnceLock<Road27_40_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road27_40_get() -> &'static TemplateTypeClass {
    &Road27_40.get_or_init(|| unsafe { __static_init_Road27_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road27_40_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road27_40.get_or_init(|| unsafe { __static_init_Road27_40() });
    &mut (*(cell as *const Road27_40_SyncCell<TemplateTypeClass> as *mut Road27_40_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road28_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Road28_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road28_41_SyncCell<T> {}
unsafe impl<T> Send for Road28_41_SyncCell<T> {}

unsafe fn __static_init_Road28_41() -> Road28_41_SyncCell<TemplateTypeClass> {
    Road28_41_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road28_41: std::sync::OnceLock<Road28_41_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road28_41_get() -> &'static TemplateTypeClass {
    &Road28_41.get_or_init(|| unsafe { __static_init_Road28_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road28_41_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road28_41.get_or_init(|| unsafe { __static_init_Road28_41() });
    &mut (*(cell as *const Road28_41_SyncCell<TemplateTypeClass> as *mut Road28_41_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road29_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Road29_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road29_42_SyncCell<T> {}
unsafe impl<T> Send for Road29_42_SyncCell<T> {}

unsafe fn __static_init_Road29_42() -> Road29_42_SyncCell<TemplateTypeClass> {
    Road29_42_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road29_42: std::sync::OnceLock<Road29_42_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road29_42_get() -> &'static TemplateTypeClass {
    &Road29_42.get_or_init(|| unsafe { __static_init_Road29_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road29_42_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road29_42.get_or_init(|| unsafe { __static_init_Road29_42() });
    &mut (*(cell as *const Road29_42_SyncCell<TemplateTypeClass> as *mut Road29_42_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road30_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Road30_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road30_43_SyncCell<T> {}
unsafe impl<T> Send for Road30_43_SyncCell<T> {}

unsafe fn __static_init_Road30_43() -> Road30_43_SyncCell<TemplateTypeClass> {
    Road30_43_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road30_43: std::sync::OnceLock<Road30_43_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road30_43_get() -> &'static TemplateTypeClass {
    &Road30_43.get_or_init(|| unsafe { __static_init_Road30_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road30_43_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road30_43.get_or_init(|| unsafe { __static_init_Road30_43() });
    &mut (*(cell as *const Road30_43_SyncCell<TemplateTypeClass> as *mut Road30_43_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road31_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Road31_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road31_44_SyncCell<T> {}
unsafe impl<T> Send for Road31_44_SyncCell<T> {}

unsafe fn __static_init_Road31_44() -> Road31_44_SyncCell<TemplateTypeClass> {
    Road31_44_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road31_44: std::sync::OnceLock<Road31_44_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road31_44_get() -> &'static TemplateTypeClass {
    &Road31_44.get_or_init(|| unsafe { __static_init_Road31_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road31_44_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road31_44.get_or_init(|| unsafe { __static_init_Road31_44() });
    &mut (*(cell as *const Road31_44_SyncCell<TemplateTypeClass> as *mut Road31_44_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road32_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Road32_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road32_45_SyncCell<T> {}
unsafe impl<T> Send for Road32_45_SyncCell<T> {}

unsafe fn __static_init_Road32_45() -> Road32_45_SyncCell<TemplateTypeClass> {
    Road32_45_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road32_45: std::sync::OnceLock<Road32_45_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road32_45_get() -> &'static TemplateTypeClass {
    &Road32_45.get_or_init(|| unsafe { __static_init_Road32_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road32_45_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road32_45.get_or_init(|| unsafe { __static_init_Road32_45() });
    &mut (*(cell as *const Road32_45_SyncCell<TemplateTypeClass> as *mut Road32_45_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road33_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Road33_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road33_46_SyncCell<T> {}
unsafe impl<T> Send for Road33_46_SyncCell<T> {}

unsafe fn __static_init_Road33_46() -> Road33_46_SyncCell<TemplateTypeClass> {
    Road33_46_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road33_46: std::sync::OnceLock<Road33_46_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road33_46_get() -> &'static TemplateTypeClass {
    &Road33_46.get_or_init(|| unsafe { __static_init_Road33_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road33_46_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road33_46.get_or_init(|| unsafe { __static_init_Road33_46() });
    &mut (*(cell as *const Road33_46_SyncCell<TemplateTypeClass> as *mut Road33_46_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road34_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Road34_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road34_47_SyncCell<T> {}
unsafe impl<T> Send for Road34_47_SyncCell<T> {}

unsafe fn __static_init_Road34_47() -> Road34_47_SyncCell<TemplateTypeClass> {
    Road34_47_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road34_47: std::sync::OnceLock<Road34_47_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road34_47_get() -> &'static TemplateTypeClass {
    &Road34_47.get_or_init(|| unsafe { __static_init_Road34_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road34_47_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road34_47.get_or_init(|| unsafe { __static_init_Road34_47() });
    &mut (*(cell as *const Road34_47_SyncCell<TemplateTypeClass> as *mut Road34_47_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road35_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Road35_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road35_48_SyncCell<T> {}
unsafe impl<T> Send for Road35_48_SyncCell<T> {}

unsafe fn __static_init_Road35_48() -> Road35_48_SyncCell<TemplateTypeClass> {
    Road35_48_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road35_48: std::sync::OnceLock<Road35_48_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road35_48_get() -> &'static TemplateTypeClass {
    &Road35_48.get_or_init(|| unsafe { __static_init_Road35_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road35_48_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road35_48.get_or_init(|| unsafe { __static_init_Road35_48() });
    &mut (*(cell as *const Road35_48_SyncCell<TemplateTypeClass> as *mut Road35_48_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road36_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Road36_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road36_49_SyncCell<T> {}
unsafe impl<T> Send for Road36_49_SyncCell<T> {}

unsafe fn __static_init_Road36_49() -> Road36_49_SyncCell<TemplateTypeClass> {
    Road36_49_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road36_49: std::sync::OnceLock<Road36_49_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road36_49_get() -> &'static TemplateTypeClass {
    &Road36_49.get_or_init(|| unsafe { __static_init_Road36_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road36_49_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road36_49.get_or_init(|| unsafe { __static_init_Road36_49() });
    &mut (*(cell as *const Road36_49_SyncCell<TemplateTypeClass> as *mut Road36_49_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road37_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Road37_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road37_50_SyncCell<T> {}
unsafe impl<T> Send for Road37_50_SyncCell<T> {}

unsafe fn __static_init_Road37_50() -> Road37_50_SyncCell<TemplateTypeClass> {
    Road37_50_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road37_50: std::sync::OnceLock<Road37_50_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road37_50_get() -> &'static TemplateTypeClass {
    &Road37_50.get_or_init(|| unsafe { __static_init_Road37_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road37_50_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road37_50.get_or_init(|| unsafe { __static_init_Road37_50() });
    &mut (*(cell as *const Road37_50_SyncCell<TemplateTypeClass> as *mut Road37_50_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road38_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Road38_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road38_51_SyncCell<T> {}
unsafe impl<T> Send for Road38_51_SyncCell<T> {}

unsafe fn __static_init_Road38_51() -> Road38_51_SyncCell<TemplateTypeClass> {
    Road38_51_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road38_51: std::sync::OnceLock<Road38_51_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road38_51_get() -> &'static TemplateTypeClass {
    &Road38_51.get_or_init(|| unsafe { __static_init_Road38_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road38_51_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road38_51.get_or_init(|| unsafe { __static_init_Road38_51() });
    &mut (*(cell as *const Road38_51_SyncCell<TemplateTypeClass> as *mut Road38_51_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road39_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Road39_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road39_52_SyncCell<T> {}
unsafe impl<T> Send for Road39_52_SyncCell<T> {}

unsafe fn __static_init_Road39_52() -> Road39_52_SyncCell<TemplateTypeClass> {
    Road39_52_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road39_52: std::sync::OnceLock<Road39_52_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road39_52_get() -> &'static TemplateTypeClass {
    &Road39_52.get_or_init(|| unsafe { __static_init_Road39_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road39_52_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road39_52.get_or_init(|| unsafe { __static_init_Road39_52() });
    &mut (*(cell as *const Road39_52_SyncCell<TemplateTypeClass> as *mut Road39_52_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road40_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Road40_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road40_53_SyncCell<T> {}
unsafe impl<T> Send for Road40_53_SyncCell<T> {}

unsafe fn __static_init_Road40_53() -> Road40_53_SyncCell<TemplateTypeClass> {
    Road40_53_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road40_53: std::sync::OnceLock<Road40_53_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road40_53_get() -> &'static TemplateTypeClass {
    &Road40_53.get_or_init(|| unsafe { __static_init_Road40_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road40_53_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road40_53.get_or_init(|| unsafe { __static_init_Road40_53() });
    &mut (*(cell as *const Road40_53_SyncCell<TemplateTypeClass> as *mut Road40_53_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road41_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Road41_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road41_54_SyncCell<T> {}
unsafe impl<T> Send for Road41_54_SyncCell<T> {}

unsafe fn __static_init_Road41_54() -> Road41_54_SyncCell<TemplateTypeClass> {
    Road41_54_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road41_54: std::sync::OnceLock<Road41_54_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road41_54_get() -> &'static TemplateTypeClass {
    &Road41_54.get_or_init(|| unsafe { __static_init_Road41_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road41_54_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road41_54.get_or_init(|| unsafe { __static_init_Road41_54() });
    &mut (*(cell as *const Road41_54_SyncCell<TemplateTypeClass> as *mut Road41_54_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road42_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Road42_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road42_55_SyncCell<T> {}
unsafe impl<T> Send for Road42_55_SyncCell<T> {}

unsafe fn __static_init_Road42_55() -> Road42_55_SyncCell<TemplateTypeClass> {
    Road42_55_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road42_55: std::sync::OnceLock<Road42_55_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road42_55_get() -> &'static TemplateTypeClass {
    &Road42_55.get_or_init(|| unsafe { __static_init_Road42_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road42_55_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road42_55.get_or_init(|| unsafe { __static_init_Road42_55() });
    &mut (*(cell as *const Road42_55_SyncCell<TemplateTypeClass> as *mut Road42_55_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road43_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Road43_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road43_56_SyncCell<T> {}
unsafe impl<T> Send for Road43_56_SyncCell<T> {}

unsafe fn __static_init_Road43_56() -> Road43_56_SyncCell<TemplateTypeClass> {
    Road43_56_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road43_56: std::sync::OnceLock<Road43_56_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road43_56_get() -> &'static TemplateTypeClass {
    &Road43_56.get_or_init(|| unsafe { __static_init_Road43_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road43_56_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road43_56.get_or_init(|| unsafe { __static_init_Road43_56() });
    &mut (*(cell as *const Road43_56_SyncCell<TemplateTypeClass> as *mut Road43_56_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road44_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Road44_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road44_57_SyncCell<T> {}
unsafe impl<T> Send for Road44_57_SyncCell<T> {}

unsafe fn __static_init_Road44_57() -> Road44_57_SyncCell<TemplateTypeClass> {
    Road44_57_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road44_57: std::sync::OnceLock<Road44_57_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road44_57_get() -> &'static TemplateTypeClass {
    &Road44_57.get_or_init(|| unsafe { __static_init_Road44_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road44_57_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road44_57.get_or_init(|| unsafe { __static_init_Road44_57() });
    &mut (*(cell as *const Road44_57_SyncCell<TemplateTypeClass> as *mut Road44_57_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road45_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Road45_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road45_58_SyncCell<T> {}
unsafe impl<T> Send for Road45_58_SyncCell<T> {}

unsafe fn __static_init_Road45_58() -> Road45_58_SyncCell<TemplateTypeClass> {
    Road45_58_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road45_58: std::sync::OnceLock<Road45_58_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road45_58_get() -> &'static TemplateTypeClass {
    &Road45_58.get_or_init(|| unsafe { __static_init_Road45_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road45_58_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road45_58.get_or_init(|| unsafe { __static_init_Road45_58() });
    &mut (*(cell as *const Road45_58_SyncCell<TemplateTypeClass> as *mut Road45_58_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Water_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Water_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Water_59_SyncCell<T> {}
unsafe impl<T> Send for Water_59_SyncCell<T> {}

unsafe fn __static_init_Water_59() -> Water_59_SyncCell<TemplateTypeClass> {
    Water_59_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Water_59: std::sync::OnceLock<Water_59_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Water_59_get() -> &'static TemplateTypeClass {
    &Water_59.get_or_init(|| unsafe { __static_init_Water_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Water_59_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Water_59.get_or_init(|| unsafe { __static_init_Water_59() });
    &mut (*(cell as *const Water_59_SyncCell<TemplateTypeClass> as *mut Water_59_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Water2_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Water2_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Water2_60_SyncCell<T> {}
unsafe impl<T> Send for Water2_60_SyncCell<T> {}

unsafe fn __static_init_Water2_60() -> Water2_60_SyncCell<TemplateTypeClass> {
    Water2_60_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Water2_60: std::sync::OnceLock<Water2_60_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Water2_60_get() -> &'static TemplateTypeClass {
    &Water2_60.get_or_init(|| unsafe { __static_init_Water2_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Water2_60_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Water2_60.get_or_init(|| unsafe { __static_init_Water2_60() });
    &mut (*(cell as *const Water2_60_SyncCell<TemplateTypeClass> as *mut Water2_60_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore01_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore01_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore01_61_SyncCell<T> {}
unsafe impl<T> Send for Shore01_61_SyncCell<T> {}

unsafe fn __static_init_Shore01_61() -> Shore01_61_SyncCell<TemplateTypeClass> {
    Shore01_61_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore01_61: std::sync::OnceLock<Shore01_61_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore01_61_get() -> &'static TemplateTypeClass {
    &Shore01_61.get_or_init(|| unsafe { __static_init_Shore01_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore01_61_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore01_61.get_or_init(|| unsafe { __static_init_Shore01_61() });
    &mut (*(cell as *const Shore01_61_SyncCell<TemplateTypeClass> as *mut Shore01_61_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore02_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore02_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore02_62_SyncCell<T> {}
unsafe impl<T> Send for Shore02_62_SyncCell<T> {}

unsafe fn __static_init_Shore02_62() -> Shore02_62_SyncCell<TemplateTypeClass> {
    Shore02_62_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore02_62: std::sync::OnceLock<Shore02_62_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore02_62_get() -> &'static TemplateTypeClass {
    &Shore02_62.get_or_init(|| unsafe { __static_init_Shore02_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore02_62_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore02_62.get_or_init(|| unsafe { __static_init_Shore02_62() });
    &mut (*(cell as *const Shore02_62_SyncCell<TemplateTypeClass> as *mut Shore02_62_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore03_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore03_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore03_63_SyncCell<T> {}
unsafe impl<T> Send for Shore03_63_SyncCell<T> {}

unsafe fn __static_init_Shore03_63() -> Shore03_63_SyncCell<TemplateTypeClass> {
    Shore03_63_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore03_63: std::sync::OnceLock<Shore03_63_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore03_63_get() -> &'static TemplateTypeClass {
    &Shore03_63.get_or_init(|| unsafe { __static_init_Shore03_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore03_63_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore03_63.get_or_init(|| unsafe { __static_init_Shore03_63() });
    &mut (*(cell as *const Shore03_63_SyncCell<TemplateTypeClass> as *mut Shore03_63_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore04_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore04_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore04_64_SyncCell<T> {}
unsafe impl<T> Send for Shore04_64_SyncCell<T> {}

unsafe fn __static_init_Shore04_64() -> Shore04_64_SyncCell<TemplateTypeClass> {
    Shore04_64_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore04_64: std::sync::OnceLock<Shore04_64_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore04_64_get() -> &'static TemplateTypeClass {
    &Shore04_64.get_or_init(|| unsafe { __static_init_Shore04_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore04_64_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore04_64.get_or_init(|| unsafe { __static_init_Shore04_64() });
    &mut (*(cell as *const Shore04_64_SyncCell<TemplateTypeClass> as *mut Shore04_64_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore05_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore05_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore05_65_SyncCell<T> {}
unsafe impl<T> Send for Shore05_65_SyncCell<T> {}

unsafe fn __static_init_Shore05_65() -> Shore05_65_SyncCell<TemplateTypeClass> {
    Shore05_65_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore05_65: std::sync::OnceLock<Shore05_65_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore05_65_get() -> &'static TemplateTypeClass {
    &Shore05_65.get_or_init(|| unsafe { __static_init_Shore05_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore05_65_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore05_65.get_or_init(|| unsafe { __static_init_Shore05_65() });
    &mut (*(cell as *const Shore05_65_SyncCell<TemplateTypeClass> as *mut Shore05_65_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore06_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore06_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore06_66_SyncCell<T> {}
unsafe impl<T> Send for Shore06_66_SyncCell<T> {}

unsafe fn __static_init_Shore06_66() -> Shore06_66_SyncCell<TemplateTypeClass> {
    Shore06_66_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore06_66: std::sync::OnceLock<Shore06_66_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore06_66_get() -> &'static TemplateTypeClass {
    &Shore06_66.get_or_init(|| unsafe { __static_init_Shore06_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore06_66_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore06_66.get_or_init(|| unsafe { __static_init_Shore06_66() });
    &mut (*(cell as *const Shore06_66_SyncCell<TemplateTypeClass> as *mut Shore06_66_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore07_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore07_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore07_67_SyncCell<T> {}
unsafe impl<T> Send for Shore07_67_SyncCell<T> {}

unsafe fn __static_init_Shore07_67() -> Shore07_67_SyncCell<TemplateTypeClass> {
    Shore07_67_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore07_67: std::sync::OnceLock<Shore07_67_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore07_67_get() -> &'static TemplateTypeClass {
    &Shore07_67.get_or_init(|| unsafe { __static_init_Shore07_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore07_67_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore07_67.get_or_init(|| unsafe { __static_init_Shore07_67() });
    &mut (*(cell as *const Shore07_67_SyncCell<TemplateTypeClass> as *mut Shore07_67_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore08_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore08_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore08_68_SyncCell<T> {}
unsafe impl<T> Send for Shore08_68_SyncCell<T> {}

unsafe fn __static_init_Shore08_68() -> Shore08_68_SyncCell<TemplateTypeClass> {
    Shore08_68_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore08_68: std::sync::OnceLock<Shore08_68_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore08_68_get() -> &'static TemplateTypeClass {
    &Shore08_68.get_or_init(|| unsafe { __static_init_Shore08_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore08_68_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore08_68.get_or_init(|| unsafe { __static_init_Shore08_68() });
    &mut (*(cell as *const Shore08_68_SyncCell<TemplateTypeClass> as *mut Shore08_68_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore09_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore09_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore09_69_SyncCell<T> {}
unsafe impl<T> Send for Shore09_69_SyncCell<T> {}

unsafe fn __static_init_Shore09_69() -> Shore09_69_SyncCell<TemplateTypeClass> {
    Shore09_69_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore09_69: std::sync::OnceLock<Shore09_69_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore09_69_get() -> &'static TemplateTypeClass {
    &Shore09_69.get_or_init(|| unsafe { __static_init_Shore09_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore09_69_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore09_69.get_or_init(|| unsafe { __static_init_Shore09_69() });
    &mut (*(cell as *const Shore09_69_SyncCell<TemplateTypeClass> as *mut Shore09_69_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore10_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore10_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore10_70_SyncCell<T> {}
unsafe impl<T> Send for Shore10_70_SyncCell<T> {}

unsafe fn __static_init_Shore10_70() -> Shore10_70_SyncCell<TemplateTypeClass> {
    Shore10_70_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore10_70: std::sync::OnceLock<Shore10_70_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore10_70_get() -> &'static TemplateTypeClass {
    &Shore10_70.get_or_init(|| unsafe { __static_init_Shore10_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore10_70_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore10_70.get_or_init(|| unsafe { __static_init_Shore10_70() });
    &mut (*(cell as *const Shore10_70_SyncCell<TemplateTypeClass> as *mut Shore10_70_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore11_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore11_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore11_71_SyncCell<T> {}
unsafe impl<T> Send for Shore11_71_SyncCell<T> {}

unsafe fn __static_init_Shore11_71() -> Shore11_71_SyncCell<TemplateTypeClass> {
    Shore11_71_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore11_71: std::sync::OnceLock<Shore11_71_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore11_71_get() -> &'static TemplateTypeClass {
    &Shore11_71.get_or_init(|| unsafe { __static_init_Shore11_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore11_71_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore11_71.get_or_init(|| unsafe { __static_init_Shore11_71() });
    &mut (*(cell as *const Shore11_71_SyncCell<TemplateTypeClass> as *mut Shore11_71_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore12_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore12_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore12_72_SyncCell<T> {}
unsafe impl<T> Send for Shore12_72_SyncCell<T> {}

unsafe fn __static_init_Shore12_72() -> Shore12_72_SyncCell<TemplateTypeClass> {
    Shore12_72_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore12_72: std::sync::OnceLock<Shore12_72_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore12_72_get() -> &'static TemplateTypeClass {
    &Shore12_72.get_or_init(|| unsafe { __static_init_Shore12_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore12_72_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore12_72.get_or_init(|| unsafe { __static_init_Shore12_72() });
    &mut (*(cell as *const Shore12_72_SyncCell<TemplateTypeClass> as *mut Shore12_72_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore13_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore13_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore13_73_SyncCell<T> {}
unsafe impl<T> Send for Shore13_73_SyncCell<T> {}

unsafe fn __static_init_Shore13_73() -> Shore13_73_SyncCell<TemplateTypeClass> {
    Shore13_73_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore13_73: std::sync::OnceLock<Shore13_73_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore13_73_get() -> &'static TemplateTypeClass {
    &Shore13_73.get_or_init(|| unsafe { __static_init_Shore13_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore13_73_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore13_73.get_or_init(|| unsafe { __static_init_Shore13_73() });
    &mut (*(cell as *const Shore13_73_SyncCell<TemplateTypeClass> as *mut Shore13_73_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore14_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore14_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore14_74_SyncCell<T> {}
unsafe impl<T> Send for Shore14_74_SyncCell<T> {}

unsafe fn __static_init_Shore14_74() -> Shore14_74_SyncCell<TemplateTypeClass> {
    Shore14_74_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore14_74: std::sync::OnceLock<Shore14_74_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore14_74_get() -> &'static TemplateTypeClass {
    &Shore14_74.get_or_init(|| unsafe { __static_init_Shore14_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore14_74_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore14_74.get_or_init(|| unsafe { __static_init_Shore14_74() });
    &mut (*(cell as *const Shore14_74_SyncCell<TemplateTypeClass> as *mut Shore14_74_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore15_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore15_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore15_75_SyncCell<T> {}
unsafe impl<T> Send for Shore15_75_SyncCell<T> {}

unsafe fn __static_init_Shore15_75() -> Shore15_75_SyncCell<TemplateTypeClass> {
    Shore15_75_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore15_75: std::sync::OnceLock<Shore15_75_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore15_75_get() -> &'static TemplateTypeClass {
    &Shore15_75.get_or_init(|| unsafe { __static_init_Shore15_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore15_75_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore15_75.get_or_init(|| unsafe { __static_init_Shore15_75() });
    &mut (*(cell as *const Shore15_75_SyncCell<TemplateTypeClass> as *mut Shore15_75_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore16_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore16_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore16_76_SyncCell<T> {}
unsafe impl<T> Send for Shore16_76_SyncCell<T> {}

unsafe fn __static_init_Shore16_76() -> Shore16_76_SyncCell<TemplateTypeClass> {
    Shore16_76_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore16_76: std::sync::OnceLock<Shore16_76_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore16_76_get() -> &'static TemplateTypeClass {
    &Shore16_76.get_or_init(|| unsafe { __static_init_Shore16_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore16_76_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore16_76.get_or_init(|| unsafe { __static_init_Shore16_76() });
    &mut (*(cell as *const Shore16_76_SyncCell<TemplateTypeClass> as *mut Shore16_76_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore17_77_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore17_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore17_77_SyncCell<T> {}
unsafe impl<T> Send for Shore17_77_SyncCell<T> {}

unsafe fn __static_init_Shore17_77() -> Shore17_77_SyncCell<TemplateTypeClass> {
    Shore17_77_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore17_77: std::sync::OnceLock<Shore17_77_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore17_77_get() -> &'static TemplateTypeClass {
    &Shore17_77.get_or_init(|| unsafe { __static_init_Shore17_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore17_77_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore17_77.get_or_init(|| unsafe { __static_init_Shore17_77() });
    &mut (*(cell as *const Shore17_77_SyncCell<TemplateTypeClass> as *mut Shore17_77_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore18_78_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore18_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore18_78_SyncCell<T> {}
unsafe impl<T> Send for Shore18_78_SyncCell<T> {}

unsafe fn __static_init_Shore18_78() -> Shore18_78_SyncCell<TemplateTypeClass> {
    Shore18_78_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore18_78: std::sync::OnceLock<Shore18_78_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore18_78_get() -> &'static TemplateTypeClass {
    &Shore18_78.get_or_init(|| unsafe { __static_init_Shore18_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore18_78_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore18_78.get_or_init(|| unsafe { __static_init_Shore18_78() });
    &mut (*(cell as *const Shore18_78_SyncCell<TemplateTypeClass> as *mut Shore18_78_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore19_79_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore19_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore19_79_SyncCell<T> {}
unsafe impl<T> Send for Shore19_79_SyncCell<T> {}

unsafe fn __static_init_Shore19_79() -> Shore19_79_SyncCell<TemplateTypeClass> {
    Shore19_79_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore19_79: std::sync::OnceLock<Shore19_79_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore19_79_get() -> &'static TemplateTypeClass {
    &Shore19_79.get_or_init(|| unsafe { __static_init_Shore19_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore19_79_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore19_79.get_or_init(|| unsafe { __static_init_Shore19_79() });
    &mut (*(cell as *const Shore19_79_SyncCell<TemplateTypeClass> as *mut Shore19_79_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore20_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore20_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore20_80_SyncCell<T> {}
unsafe impl<T> Send for Shore20_80_SyncCell<T> {}

unsafe fn __static_init_Shore20_80() -> Shore20_80_SyncCell<TemplateTypeClass> {
    Shore20_80_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore20_80: std::sync::OnceLock<Shore20_80_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore20_80_get() -> &'static TemplateTypeClass {
    &Shore20_80.get_or_init(|| unsafe { __static_init_Shore20_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore20_80_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore20_80.get_or_init(|| unsafe { __static_init_Shore20_80() });
    &mut (*(cell as *const Shore20_80_SyncCell<TemplateTypeClass> as *mut Shore20_80_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore21_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore21_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore21_81_SyncCell<T> {}
unsafe impl<T> Send for Shore21_81_SyncCell<T> {}

unsafe fn __static_init_Shore21_81() -> Shore21_81_SyncCell<TemplateTypeClass> {
    Shore21_81_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore21_81: std::sync::OnceLock<Shore21_81_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore21_81_get() -> &'static TemplateTypeClass {
    &Shore21_81.get_or_init(|| unsafe { __static_init_Shore21_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore21_81_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore21_81.get_or_init(|| unsafe { __static_init_Shore21_81() });
    &mut (*(cell as *const Shore21_81_SyncCell<TemplateTypeClass> as *mut Shore21_81_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore22_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore22_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore22_82_SyncCell<T> {}
unsafe impl<T> Send for Shore22_82_SyncCell<T> {}

unsafe fn __static_init_Shore22_82() -> Shore22_82_SyncCell<TemplateTypeClass> {
    Shore22_82_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore22_82: std::sync::OnceLock<Shore22_82_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore22_82_get() -> &'static TemplateTypeClass {
    &Shore22_82.get_or_init(|| unsafe { __static_init_Shore22_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore22_82_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore22_82.get_or_init(|| unsafe { __static_init_Shore22_82() });
    &mut (*(cell as *const Shore22_82_SyncCell<TemplateTypeClass> as *mut Shore22_82_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore23_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore23_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore23_83_SyncCell<T> {}
unsafe impl<T> Send for Shore23_83_SyncCell<T> {}

unsafe fn __static_init_Shore23_83() -> Shore23_83_SyncCell<TemplateTypeClass> {
    Shore23_83_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore23_83: std::sync::OnceLock<Shore23_83_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore23_83_get() -> &'static TemplateTypeClass {
    &Shore23_83.get_or_init(|| unsafe { __static_init_Shore23_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore23_83_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore23_83.get_or_init(|| unsafe { __static_init_Shore23_83() });
    &mut (*(cell as *const Shore23_83_SyncCell<TemplateTypeClass> as *mut Shore23_83_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore24_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore24_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore24_84_SyncCell<T> {}
unsafe impl<T> Send for Shore24_84_SyncCell<T> {}

unsafe fn __static_init_Shore24_84() -> Shore24_84_SyncCell<TemplateTypeClass> {
    Shore24_84_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore24_84: std::sync::OnceLock<Shore24_84_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore24_84_get() -> &'static TemplateTypeClass {
    &Shore24_84.get_or_init(|| unsafe { __static_init_Shore24_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore24_84_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore24_84.get_or_init(|| unsafe { __static_init_Shore24_84() });
    &mut (*(cell as *const Shore24_84_SyncCell<TemplateTypeClass> as *mut Shore24_84_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore25_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore25_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore25_85_SyncCell<T> {}
unsafe impl<T> Send for Shore25_85_SyncCell<T> {}

unsafe fn __static_init_Shore25_85() -> Shore25_85_SyncCell<TemplateTypeClass> {
    Shore25_85_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore25_85: std::sync::OnceLock<Shore25_85_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore25_85_get() -> &'static TemplateTypeClass {
    &Shore25_85.get_or_init(|| unsafe { __static_init_Shore25_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore25_85_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore25_85.get_or_init(|| unsafe { __static_init_Shore25_85() });
    &mut (*(cell as *const Shore25_85_SyncCell<TemplateTypeClass> as *mut Shore25_85_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore26_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore26_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore26_86_SyncCell<T> {}
unsafe impl<T> Send for Shore26_86_SyncCell<T> {}

unsafe fn __static_init_Shore26_86() -> Shore26_86_SyncCell<TemplateTypeClass> {
    Shore26_86_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore26_86: std::sync::OnceLock<Shore26_86_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore26_86_get() -> &'static TemplateTypeClass {
    &Shore26_86.get_or_init(|| unsafe { __static_init_Shore26_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore26_86_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore26_86.get_or_init(|| unsafe { __static_init_Shore26_86() });
    &mut (*(cell as *const Shore26_86_SyncCell<TemplateTypeClass> as *mut Shore26_86_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore27_87_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore27_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore27_87_SyncCell<T> {}
unsafe impl<T> Send for Shore27_87_SyncCell<T> {}

unsafe fn __static_init_Shore27_87() -> Shore27_87_SyncCell<TemplateTypeClass> {
    Shore27_87_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore27_87: std::sync::OnceLock<Shore27_87_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore27_87_get() -> &'static TemplateTypeClass {
    &Shore27_87.get_or_init(|| unsafe { __static_init_Shore27_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore27_87_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore27_87.get_or_init(|| unsafe { __static_init_Shore27_87() });
    &mut (*(cell as *const Shore27_87_SyncCell<TemplateTypeClass> as *mut Shore27_87_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore28_88_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore28_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore28_88_SyncCell<T> {}
unsafe impl<T> Send for Shore28_88_SyncCell<T> {}

unsafe fn __static_init_Shore28_88() -> Shore28_88_SyncCell<TemplateTypeClass> {
    Shore28_88_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore28_88: std::sync::OnceLock<Shore28_88_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore28_88_get() -> &'static TemplateTypeClass {
    &Shore28_88.get_or_init(|| unsafe { __static_init_Shore28_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore28_88_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore28_88.get_or_init(|| unsafe { __static_init_Shore28_88() });
    &mut (*(cell as *const Shore28_88_SyncCell<TemplateTypeClass> as *mut Shore28_88_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore29_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore29_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore29_89_SyncCell<T> {}
unsafe impl<T> Send for Shore29_89_SyncCell<T> {}

unsafe fn __static_init_Shore29_89() -> Shore29_89_SyncCell<TemplateTypeClass> {
    Shore29_89_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore29_89: std::sync::OnceLock<Shore29_89_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore29_89_get() -> &'static TemplateTypeClass {
    &Shore29_89.get_or_init(|| unsafe { __static_init_Shore29_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore29_89_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore29_89.get_or_init(|| unsafe { __static_init_Shore29_89() });
    &mut (*(cell as *const Shore29_89_SyncCell<TemplateTypeClass> as *mut Shore29_89_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore30_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore30_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore30_90_SyncCell<T> {}
unsafe impl<T> Send for Shore30_90_SyncCell<T> {}

unsafe fn __static_init_Shore30_90() -> Shore30_90_SyncCell<TemplateTypeClass> {
    Shore30_90_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore30_90: std::sync::OnceLock<Shore30_90_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore30_90_get() -> &'static TemplateTypeClass {
    &Shore30_90.get_or_init(|| unsafe { __static_init_Shore30_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore30_90_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore30_90.get_or_init(|| unsafe { __static_init_Shore30_90() });
    &mut (*(cell as *const Shore30_90_SyncCell<TemplateTypeClass> as *mut Shore30_90_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore31_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore31_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore31_91_SyncCell<T> {}
unsafe impl<T> Send for Shore31_91_SyncCell<T> {}

unsafe fn __static_init_Shore31_91() -> Shore31_91_SyncCell<TemplateTypeClass> {
    Shore31_91_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore31_91: std::sync::OnceLock<Shore31_91_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore31_91_get() -> &'static TemplateTypeClass {
    &Shore31_91.get_or_init(|| unsafe { __static_init_Shore31_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore31_91_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore31_91.get_or_init(|| unsafe { __static_init_Shore31_91() });
    &mut (*(cell as *const Shore31_91_SyncCell<TemplateTypeClass> as *mut Shore31_91_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore32_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore32_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore32_92_SyncCell<T> {}
unsafe impl<T> Send for Shore32_92_SyncCell<T> {}

unsafe fn __static_init_Shore32_92() -> Shore32_92_SyncCell<TemplateTypeClass> {
    Shore32_92_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore32_92: std::sync::OnceLock<Shore32_92_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore32_92_get() -> &'static TemplateTypeClass {
    &Shore32_92.get_or_init(|| unsafe { __static_init_Shore32_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore32_92_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore32_92.get_or_init(|| unsafe { __static_init_Shore32_92() });
    &mut (*(cell as *const Shore32_92_SyncCell<TemplateTypeClass> as *mut Shore32_92_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore33_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore33_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore33_93_SyncCell<T> {}
unsafe impl<T> Send for Shore33_93_SyncCell<T> {}

unsafe fn __static_init_Shore33_93() -> Shore33_93_SyncCell<TemplateTypeClass> {
    Shore33_93_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore33_93: std::sync::OnceLock<Shore33_93_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore33_93_get() -> &'static TemplateTypeClass {
    &Shore33_93.get_or_init(|| unsafe { __static_init_Shore33_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore33_93_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore33_93.get_or_init(|| unsafe { __static_init_Shore33_93() });
    &mut (*(cell as *const Shore33_93_SyncCell<TemplateTypeClass> as *mut Shore33_93_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore34_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore34_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore34_94_SyncCell<T> {}
unsafe impl<T> Send for Shore34_94_SyncCell<T> {}

unsafe fn __static_init_Shore34_94() -> Shore34_94_SyncCell<TemplateTypeClass> {
    Shore34_94_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore34_94: std::sync::OnceLock<Shore34_94_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore34_94_get() -> &'static TemplateTypeClass {
    &Shore34_94.get_or_init(|| unsafe { __static_init_Shore34_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore34_94_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore34_94.get_or_init(|| unsafe { __static_init_Shore34_94() });
    &mut (*(cell as *const Shore34_94_SyncCell<TemplateTypeClass> as *mut Shore34_94_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore35_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore35_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore35_95_SyncCell<T> {}
unsafe impl<T> Send for Shore35_95_SyncCell<T> {}

unsafe fn __static_init_Shore35_95() -> Shore35_95_SyncCell<TemplateTypeClass> {
    Shore35_95_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore35_95: std::sync::OnceLock<Shore35_95_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore35_95_get() -> &'static TemplateTypeClass {
    &Shore35_95.get_or_init(|| unsafe { __static_init_Shore35_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore35_95_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore35_95.get_or_init(|| unsafe { __static_init_Shore35_95() });
    &mut (*(cell as *const Shore35_95_SyncCell<TemplateTypeClass> as *mut Shore35_95_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore36_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore36_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore36_96_SyncCell<T> {}
unsafe impl<T> Send for Shore36_96_SyncCell<T> {}

unsafe fn __static_init_Shore36_96() -> Shore36_96_SyncCell<TemplateTypeClass> {
    Shore36_96_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore36_96: std::sync::OnceLock<Shore36_96_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore36_96_get() -> &'static TemplateTypeClass {
    &Shore36_96.get_or_init(|| unsafe { __static_init_Shore36_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore36_96_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore36_96.get_or_init(|| unsafe { __static_init_Shore36_96() });
    &mut (*(cell as *const Shore36_96_SyncCell<TemplateTypeClass> as *mut Shore36_96_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore37_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore37_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore37_97_SyncCell<T> {}
unsafe impl<T> Send for Shore37_97_SyncCell<T> {}

unsafe fn __static_init_Shore37_97() -> Shore37_97_SyncCell<TemplateTypeClass> {
    Shore37_97_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore37_97: std::sync::OnceLock<Shore37_97_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore37_97_get() -> &'static TemplateTypeClass {
    &Shore37_97.get_or_init(|| unsafe { __static_init_Shore37_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore37_97_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore37_97.get_or_init(|| unsafe { __static_init_Shore37_97() });
    &mut (*(cell as *const Shore37_97_SyncCell<TemplateTypeClass> as *mut Shore37_97_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore38_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore38_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore38_98_SyncCell<T> {}
unsafe impl<T> Send for Shore38_98_SyncCell<T> {}

unsafe fn __static_init_Shore38_98() -> Shore38_98_SyncCell<TemplateTypeClass> {
    Shore38_98_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore38_98: std::sync::OnceLock<Shore38_98_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore38_98_get() -> &'static TemplateTypeClass {
    &Shore38_98.get_or_init(|| unsafe { __static_init_Shore38_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore38_98_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore38_98.get_or_init(|| unsafe { __static_init_Shore38_98() });
    &mut (*(cell as *const Shore38_98_SyncCell<TemplateTypeClass> as *mut Shore38_98_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore39_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore39_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore39_99_SyncCell<T> {}
unsafe impl<T> Send for Shore39_99_SyncCell<T> {}

unsafe fn __static_init_Shore39_99() -> Shore39_99_SyncCell<TemplateTypeClass> {
    Shore39_99_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore39_99: std::sync::OnceLock<Shore39_99_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore39_99_get() -> &'static TemplateTypeClass {
    &Shore39_99.get_or_init(|| unsafe { __static_init_Shore39_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore39_99_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore39_99.get_or_init(|| unsafe { __static_init_Shore39_99() });
    &mut (*(cell as *const Shore39_99_SyncCell<TemplateTypeClass> as *mut Shore39_99_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore40_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore40_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore40_100_SyncCell<T> {}
unsafe impl<T> Send for Shore40_100_SyncCell<T> {}

unsafe fn __static_init_Shore40_100() -> Shore40_100_SyncCell<TemplateTypeClass> {
    Shore40_100_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore40_100: std::sync::OnceLock<Shore40_100_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore40_100_get() -> &'static TemplateTypeClass {
    &Shore40_100.get_or_init(|| unsafe { __static_init_Shore40_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore40_100_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore40_100.get_or_init(|| unsafe { __static_init_Shore40_100() });
    &mut (*(cell as *const Shore40_100_SyncCell<TemplateTypeClass> as *mut Shore40_100_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore41_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore41_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore41_101_SyncCell<T> {}
unsafe impl<T> Send for Shore41_101_SyncCell<T> {}

unsafe fn __static_init_Shore41_101() -> Shore41_101_SyncCell<TemplateTypeClass> {
    Shore41_101_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore41_101: std::sync::OnceLock<Shore41_101_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore41_101_get() -> &'static TemplateTypeClass {
    &Shore41_101.get_or_init(|| unsafe { __static_init_Shore41_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore41_101_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore41_101.get_or_init(|| unsafe { __static_init_Shore41_101() });
    &mut (*(cell as *const Shore41_101_SyncCell<TemplateTypeClass> as *mut Shore41_101_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore42_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore42_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore42_102_SyncCell<T> {}
unsafe impl<T> Send for Shore42_102_SyncCell<T> {}

unsafe fn __static_init_Shore42_102() -> Shore42_102_SyncCell<TemplateTypeClass> {
    Shore42_102_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore42_102: std::sync::OnceLock<Shore42_102_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore42_102_get() -> &'static TemplateTypeClass {
    &Shore42_102.get_or_init(|| unsafe { __static_init_Shore42_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore42_102_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore42_102.get_or_init(|| unsafe { __static_init_Shore42_102() });
    &mut (*(cell as *const Shore42_102_SyncCell<TemplateTypeClass> as *mut Shore42_102_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore43_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore43_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore43_103_SyncCell<T> {}
unsafe impl<T> Send for Shore43_103_SyncCell<T> {}

unsafe fn __static_init_Shore43_103() -> Shore43_103_SyncCell<TemplateTypeClass> {
    Shore43_103_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore43_103: std::sync::OnceLock<Shore43_103_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore43_103_get() -> &'static TemplateTypeClass {
    &Shore43_103.get_or_init(|| unsafe { __static_init_Shore43_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore43_103_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore43_103.get_or_init(|| unsafe { __static_init_Shore43_103() });
    &mut (*(cell as *const Shore43_103_SyncCell<TemplateTypeClass> as *mut Shore43_103_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore44_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore44_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore44_104_SyncCell<T> {}
unsafe impl<T> Send for Shore44_104_SyncCell<T> {}

unsafe fn __static_init_Shore44_104() -> Shore44_104_SyncCell<TemplateTypeClass> {
    Shore44_104_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore44_104: std::sync::OnceLock<Shore44_104_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore44_104_get() -> &'static TemplateTypeClass {
    &Shore44_104.get_or_init(|| unsafe { __static_init_Shore44_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore44_104_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore44_104.get_or_init(|| unsafe { __static_init_Shore44_104() });
    &mut (*(cell as *const Shore44_104_SyncCell<TemplateTypeClass> as *mut Shore44_104_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore45_105_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore45_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore45_105_SyncCell<T> {}
unsafe impl<T> Send for Shore45_105_SyncCell<T> {}

unsafe fn __static_init_Shore45_105() -> Shore45_105_SyncCell<TemplateTypeClass> {
    Shore45_105_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore45_105: std::sync::OnceLock<Shore45_105_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore45_105_get() -> &'static TemplateTypeClass {
    &Shore45_105.get_or_init(|| unsafe { __static_init_Shore45_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore45_105_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore45_105.get_or_init(|| unsafe { __static_init_Shore45_105() });
    &mut (*(cell as *const Shore45_105_SyncCell<TemplateTypeClass> as *mut Shore45_105_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore46_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore46_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore46_106_SyncCell<T> {}
unsafe impl<T> Send for Shore46_106_SyncCell<T> {}

unsafe fn __static_init_Shore46_106() -> Shore46_106_SyncCell<TemplateTypeClass> {
    Shore46_106_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore46_106: std::sync::OnceLock<Shore46_106_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore46_106_get() -> &'static TemplateTypeClass {
    &Shore46_106.get_or_init(|| unsafe { __static_init_Shore46_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore46_106_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore46_106.get_or_init(|| unsafe { __static_init_Shore46_106() });
    &mut (*(cell as *const Shore46_106_SyncCell<TemplateTypeClass> as *mut Shore46_106_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore47_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore47_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore47_107_SyncCell<T> {}
unsafe impl<T> Send for Shore47_107_SyncCell<T> {}

unsafe fn __static_init_Shore47_107() -> Shore47_107_SyncCell<TemplateTypeClass> {
    Shore47_107_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore47_107: std::sync::OnceLock<Shore47_107_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore47_107_get() -> &'static TemplateTypeClass {
    &Shore47_107.get_or_init(|| unsafe { __static_init_Shore47_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore47_107_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore47_107.get_or_init(|| unsafe { __static_init_Shore47_107() });
    &mut (*(cell as *const Shore47_107_SyncCell<TemplateTypeClass> as *mut Shore47_107_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore48_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore48_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore48_108_SyncCell<T> {}
unsafe impl<T> Send for Shore48_108_SyncCell<T> {}

unsafe fn __static_init_Shore48_108() -> Shore48_108_SyncCell<TemplateTypeClass> {
    Shore48_108_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore48_108: std::sync::OnceLock<Shore48_108_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore48_108_get() -> &'static TemplateTypeClass {
    &Shore48_108.get_or_init(|| unsafe { __static_init_Shore48_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore48_108_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore48_108.get_or_init(|| unsafe { __static_init_Shore48_108() });
    &mut (*(cell as *const Shore48_108_SyncCell<TemplateTypeClass> as *mut Shore48_108_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore49_109_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore49_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore49_109_SyncCell<T> {}
unsafe impl<T> Send for Shore49_109_SyncCell<T> {}

unsafe fn __static_init_Shore49_109() -> Shore49_109_SyncCell<TemplateTypeClass> {
    Shore49_109_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore49_109: std::sync::OnceLock<Shore49_109_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore49_109_get() -> &'static TemplateTypeClass {
    &Shore49_109.get_or_init(|| unsafe { __static_init_Shore49_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore49_109_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore49_109.get_or_init(|| unsafe { __static_init_Shore49_109() });
    &mut (*(cell as *const Shore49_109_SyncCell<TemplateTypeClass> as *mut Shore49_109_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore50_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore50_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore50_110_SyncCell<T> {}
unsafe impl<T> Send for Shore50_110_SyncCell<T> {}

unsafe fn __static_init_Shore50_110() -> Shore50_110_SyncCell<TemplateTypeClass> {
    Shore50_110_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore50_110: std::sync::OnceLock<Shore50_110_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore50_110_get() -> &'static TemplateTypeClass {
    &Shore50_110.get_or_init(|| unsafe { __static_init_Shore50_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore50_110_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore50_110.get_or_init(|| unsafe { __static_init_Shore50_110() });
    &mut (*(cell as *const Shore50_110_SyncCell<TemplateTypeClass> as *mut Shore50_110_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore51_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore51_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore51_111_SyncCell<T> {}
unsafe impl<T> Send for Shore51_111_SyncCell<T> {}

unsafe fn __static_init_Shore51_111() -> Shore51_111_SyncCell<TemplateTypeClass> {
    Shore51_111_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore51_111: std::sync::OnceLock<Shore51_111_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore51_111_get() -> &'static TemplateTypeClass {
    &Shore51_111.get_or_init(|| unsafe { __static_init_Shore51_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore51_111_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore51_111.get_or_init(|| unsafe { __static_init_Shore51_111() });
    &mut (*(cell as *const Shore51_111_SyncCell<TemplateTypeClass> as *mut Shore51_111_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore52_112_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore52_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore52_112_SyncCell<T> {}
unsafe impl<T> Send for Shore52_112_SyncCell<T> {}

unsafe fn __static_init_Shore52_112() -> Shore52_112_SyncCell<TemplateTypeClass> {
    Shore52_112_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore52_112: std::sync::OnceLock<Shore52_112_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore52_112_get() -> &'static TemplateTypeClass {
    &Shore52_112.get_or_init(|| unsafe { __static_init_Shore52_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore52_112_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore52_112.get_or_init(|| unsafe { __static_init_Shore52_112() });
    &mut (*(cell as *const Shore52_112_SyncCell<TemplateTypeClass> as *mut Shore52_112_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore53_113_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore53_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore53_113_SyncCell<T> {}
unsafe impl<T> Send for Shore53_113_SyncCell<T> {}

unsafe fn __static_init_Shore53_113() -> Shore53_113_SyncCell<TemplateTypeClass> {
    Shore53_113_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore53_113: std::sync::OnceLock<Shore53_113_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore53_113_get() -> &'static TemplateTypeClass {
    &Shore53_113.get_or_init(|| unsafe { __static_init_Shore53_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore53_113_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore53_113.get_or_init(|| unsafe { __static_init_Shore53_113() });
    &mut (*(cell as *const Shore53_113_SyncCell<TemplateTypeClass> as *mut Shore53_113_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore54_114_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore54_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore54_114_SyncCell<T> {}
unsafe impl<T> Send for Shore54_114_SyncCell<T> {}

unsafe fn __static_init_Shore54_114() -> Shore54_114_SyncCell<TemplateTypeClass> {
    Shore54_114_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore54_114: std::sync::OnceLock<Shore54_114_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore54_114_get() -> &'static TemplateTypeClass {
    &Shore54_114.get_or_init(|| unsafe { __static_init_Shore54_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore54_114_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore54_114.get_or_init(|| unsafe { __static_init_Shore54_114() });
    &mut (*(cell as *const Shore54_114_SyncCell<TemplateTypeClass> as *mut Shore54_114_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore55_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore55_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore55_115_SyncCell<T> {}
unsafe impl<T> Send for Shore55_115_SyncCell<T> {}

unsafe fn __static_init_Shore55_115() -> Shore55_115_SyncCell<TemplateTypeClass> {
    Shore55_115_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore55_115: std::sync::OnceLock<Shore55_115_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore55_115_get() -> &'static TemplateTypeClass {
    &Shore55_115.get_or_init(|| unsafe { __static_init_Shore55_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore55_115_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore55_115.get_or_init(|| unsafe { __static_init_Shore55_115() });
    &mut (*(cell as *const Shore55_115_SyncCell<TemplateTypeClass> as *mut Shore55_115_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore56_116_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore56_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore56_116_SyncCell<T> {}
unsafe impl<T> Send for Shore56_116_SyncCell<T> {}

unsafe fn __static_init_Shore56_116() -> Shore56_116_SyncCell<TemplateTypeClass> {
    Shore56_116_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore56_116: std::sync::OnceLock<Shore56_116_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore56_116_get() -> &'static TemplateTypeClass {
    &Shore56_116.get_or_init(|| unsafe { __static_init_Shore56_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore56_116_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore56_116.get_or_init(|| unsafe { __static_init_Shore56_116() });
    &mut (*(cell as *const Shore56_116_SyncCell<TemplateTypeClass> as *mut Shore56_116_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder1_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder1_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder1_117_SyncCell<T> {}
unsafe impl<T> Send for Boulder1_117_SyncCell<T> {}

unsafe fn __static_init_Boulder1_117() -> Boulder1_117_SyncCell<TemplateTypeClass> {
    Boulder1_117_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder1_117: std::sync::OnceLock<Boulder1_117_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder1_117_get() -> &'static TemplateTypeClass {
    &Boulder1_117.get_or_init(|| unsafe { __static_init_Boulder1_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder1_117_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder1_117.get_or_init(|| unsafe { __static_init_Boulder1_117() });
    &mut (*(cell as *const Boulder1_117_SyncCell<TemplateTypeClass> as *mut Boulder1_117_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder2_118_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder2_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder2_118_SyncCell<T> {}
unsafe impl<T> Send for Boulder2_118_SyncCell<T> {}

unsafe fn __static_init_Boulder2_118() -> Boulder2_118_SyncCell<TemplateTypeClass> {
    Boulder2_118_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder2_118: std::sync::OnceLock<Boulder2_118_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder2_118_get() -> &'static TemplateTypeClass {
    &Boulder2_118.get_or_init(|| unsafe { __static_init_Boulder2_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder2_118_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder2_118.get_or_init(|| unsafe { __static_init_Boulder2_118() });
    &mut (*(cell as *const Boulder2_118_SyncCell<TemplateTypeClass> as *mut Boulder2_118_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder3_119_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder3_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder3_119_SyncCell<T> {}
unsafe impl<T> Send for Boulder3_119_SyncCell<T> {}

unsafe fn __static_init_Boulder3_119() -> Boulder3_119_SyncCell<TemplateTypeClass> {
    Boulder3_119_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder3_119: std::sync::OnceLock<Boulder3_119_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder3_119_get() -> &'static TemplateTypeClass {
    &Boulder3_119.get_or_init(|| unsafe { __static_init_Boulder3_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder3_119_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder3_119.get_or_init(|| unsafe { __static_init_Boulder3_119() });
    &mut (*(cell as *const Boulder3_119_SyncCell<TemplateTypeClass> as *mut Boulder3_119_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder4_120_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder4_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder4_120_SyncCell<T> {}
unsafe impl<T> Send for Boulder4_120_SyncCell<T> {}

unsafe fn __static_init_Boulder4_120() -> Boulder4_120_SyncCell<TemplateTypeClass> {
    Boulder4_120_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder4_120: std::sync::OnceLock<Boulder4_120_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder4_120_get() -> &'static TemplateTypeClass {
    &Boulder4_120.get_or_init(|| unsafe { __static_init_Boulder4_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder4_120_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder4_120.get_or_init(|| unsafe { __static_init_Boulder4_120() });
    &mut (*(cell as *const Boulder4_120_SyncCell<TemplateTypeClass> as *mut Boulder4_120_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder5_121_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder5_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder5_121_SyncCell<T> {}
unsafe impl<T> Send for Boulder5_121_SyncCell<T> {}

unsafe fn __static_init_Boulder5_121() -> Boulder5_121_SyncCell<TemplateTypeClass> {
    Boulder5_121_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder5_121: std::sync::OnceLock<Boulder5_121_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder5_121_get() -> &'static TemplateTypeClass {
    &Boulder5_121.get_or_init(|| unsafe { __static_init_Boulder5_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder5_121_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder5_121.get_or_init(|| unsafe { __static_init_Boulder5_121() });
    &mut (*(cell as *const Boulder5_121_SyncCell<TemplateTypeClass> as *mut Boulder5_121_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder6_122_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder6_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder6_122_SyncCell<T> {}
unsafe impl<T> Send for Boulder6_122_SyncCell<T> {}

unsafe fn __static_init_Boulder6_122() -> Boulder6_122_SyncCell<TemplateTypeClass> {
    Boulder6_122_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder6_122: std::sync::OnceLock<Boulder6_122_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder6_122_get() -> &'static TemplateTypeClass {
    &Boulder6_122.get_or_init(|| unsafe { __static_init_Boulder6_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder6_122_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder6_122.get_or_init(|| unsafe { __static_init_Boulder6_122() });
    &mut (*(cell as *const Boulder6_122_SyncCell<TemplateTypeClass> as *mut Boulder6_122_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope01_123_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope01_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope01_123_SyncCell<T> {}
unsafe impl<T> Send for Slope01_123_SyncCell<T> {}

unsafe fn __static_init_Slope01_123() -> Slope01_123_SyncCell<TemplateTypeClass> {
    Slope01_123_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope01_123: std::sync::OnceLock<Slope01_123_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope01_123_get() -> &'static TemplateTypeClass {
    &Slope01_123.get_or_init(|| unsafe { __static_init_Slope01_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope01_123_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope01_123.get_or_init(|| unsafe { __static_init_Slope01_123() });
    &mut (*(cell as *const Slope01_123_SyncCell<TemplateTypeClass> as *mut Slope01_123_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope02_124_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope02_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope02_124_SyncCell<T> {}
unsafe impl<T> Send for Slope02_124_SyncCell<T> {}

unsafe fn __static_init_Slope02_124() -> Slope02_124_SyncCell<TemplateTypeClass> {
    Slope02_124_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope02_124: std::sync::OnceLock<Slope02_124_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope02_124_get() -> &'static TemplateTypeClass {
    &Slope02_124.get_or_init(|| unsafe { __static_init_Slope02_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope02_124_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope02_124.get_or_init(|| unsafe { __static_init_Slope02_124() });
    &mut (*(cell as *const Slope02_124_SyncCell<TemplateTypeClass> as *mut Slope02_124_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope03_125_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope03_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope03_125_SyncCell<T> {}
unsafe impl<T> Send for Slope03_125_SyncCell<T> {}

unsafe fn __static_init_Slope03_125() -> Slope03_125_SyncCell<TemplateTypeClass> {
    Slope03_125_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope03_125: std::sync::OnceLock<Slope03_125_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope03_125_get() -> &'static TemplateTypeClass {
    &Slope03_125.get_or_init(|| unsafe { __static_init_Slope03_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope03_125_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope03_125.get_or_init(|| unsafe { __static_init_Slope03_125() });
    &mut (*(cell as *const Slope03_125_SyncCell<TemplateTypeClass> as *mut Slope03_125_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope04_126_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope04_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope04_126_SyncCell<T> {}
unsafe impl<T> Send for Slope04_126_SyncCell<T> {}

unsafe fn __static_init_Slope04_126() -> Slope04_126_SyncCell<TemplateTypeClass> {
    Slope04_126_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope04_126: std::sync::OnceLock<Slope04_126_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope04_126_get() -> &'static TemplateTypeClass {
    &Slope04_126.get_or_init(|| unsafe { __static_init_Slope04_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope04_126_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope04_126.get_or_init(|| unsafe { __static_init_Slope04_126() });
    &mut (*(cell as *const Slope04_126_SyncCell<TemplateTypeClass> as *mut Slope04_126_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope05_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope05_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope05_127_SyncCell<T> {}
unsafe impl<T> Send for Slope05_127_SyncCell<T> {}

unsafe fn __static_init_Slope05_127() -> Slope05_127_SyncCell<TemplateTypeClass> {
    Slope05_127_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope05_127: std::sync::OnceLock<Slope05_127_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope05_127_get() -> &'static TemplateTypeClass {
    &Slope05_127.get_or_init(|| unsafe { __static_init_Slope05_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope05_127_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope05_127.get_or_init(|| unsafe { __static_init_Slope05_127() });
    &mut (*(cell as *const Slope05_127_SyncCell<TemplateTypeClass> as *mut Slope05_127_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope06_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope06_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope06_128_SyncCell<T> {}
unsafe impl<T> Send for Slope06_128_SyncCell<T> {}

unsafe fn __static_init_Slope06_128() -> Slope06_128_SyncCell<TemplateTypeClass> {
    Slope06_128_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope06_128: std::sync::OnceLock<Slope06_128_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope06_128_get() -> &'static TemplateTypeClass {
    &Slope06_128.get_or_init(|| unsafe { __static_init_Slope06_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope06_128_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope06_128.get_or_init(|| unsafe { __static_init_Slope06_128() });
    &mut (*(cell as *const Slope06_128_SyncCell<TemplateTypeClass> as *mut Slope06_128_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope07_129_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope07_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope07_129_SyncCell<T> {}
unsafe impl<T> Send for Slope07_129_SyncCell<T> {}

unsafe fn __static_init_Slope07_129() -> Slope07_129_SyncCell<TemplateTypeClass> {
    Slope07_129_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope07_129: std::sync::OnceLock<Slope07_129_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope07_129_get() -> &'static TemplateTypeClass {
    &Slope07_129.get_or_init(|| unsafe { __static_init_Slope07_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope07_129_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope07_129.get_or_init(|| unsafe { __static_init_Slope07_129() });
    &mut (*(cell as *const Slope07_129_SyncCell<TemplateTypeClass> as *mut Slope07_129_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope08_130_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope08_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope08_130_SyncCell<T> {}
unsafe impl<T> Send for Slope08_130_SyncCell<T> {}

unsafe fn __static_init_Slope08_130() -> Slope08_130_SyncCell<TemplateTypeClass> {
    Slope08_130_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope08_130: std::sync::OnceLock<Slope08_130_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope08_130_get() -> &'static TemplateTypeClass {
    &Slope08_130.get_or_init(|| unsafe { __static_init_Slope08_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope08_130_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope08_130.get_or_init(|| unsafe { __static_init_Slope08_130() });
    &mut (*(cell as *const Slope08_130_SyncCell<TemplateTypeClass> as *mut Slope08_130_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope09_131_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope09_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope09_131_SyncCell<T> {}
unsafe impl<T> Send for Slope09_131_SyncCell<T> {}

unsafe fn __static_init_Slope09_131() -> Slope09_131_SyncCell<TemplateTypeClass> {
    Slope09_131_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope09_131: std::sync::OnceLock<Slope09_131_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope09_131_get() -> &'static TemplateTypeClass {
    &Slope09_131.get_or_init(|| unsafe { __static_init_Slope09_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope09_131_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope09_131.get_or_init(|| unsafe { __static_init_Slope09_131() });
    &mut (*(cell as *const Slope09_131_SyncCell<TemplateTypeClass> as *mut Slope09_131_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope10_132_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope10_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope10_132_SyncCell<T> {}
unsafe impl<T> Send for Slope10_132_SyncCell<T> {}

unsafe fn __static_init_Slope10_132() -> Slope10_132_SyncCell<TemplateTypeClass> {
    Slope10_132_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope10_132: std::sync::OnceLock<Slope10_132_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope10_132_get() -> &'static TemplateTypeClass {
    &Slope10_132.get_or_init(|| unsafe { __static_init_Slope10_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope10_132_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope10_132.get_or_init(|| unsafe { __static_init_Slope10_132() });
    &mut (*(cell as *const Slope10_132_SyncCell<TemplateTypeClass> as *mut Slope10_132_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope11_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope11_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope11_133_SyncCell<T> {}
unsafe impl<T> Send for Slope11_133_SyncCell<T> {}

unsafe fn __static_init_Slope11_133() -> Slope11_133_SyncCell<TemplateTypeClass> {
    Slope11_133_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope11_133: std::sync::OnceLock<Slope11_133_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope11_133_get() -> &'static TemplateTypeClass {
    &Slope11_133.get_or_init(|| unsafe { __static_init_Slope11_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope11_133_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope11_133.get_or_init(|| unsafe { __static_init_Slope11_133() });
    &mut (*(cell as *const Slope11_133_SyncCell<TemplateTypeClass> as *mut Slope11_133_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope12_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope12_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope12_134_SyncCell<T> {}
unsafe impl<T> Send for Slope12_134_SyncCell<T> {}

unsafe fn __static_init_Slope12_134() -> Slope12_134_SyncCell<TemplateTypeClass> {
    Slope12_134_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope12_134: std::sync::OnceLock<Slope12_134_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope12_134_get() -> &'static TemplateTypeClass {
    &Slope12_134.get_or_init(|| unsafe { __static_init_Slope12_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope12_134_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope12_134.get_or_init(|| unsafe { __static_init_Slope12_134() });
    &mut (*(cell as *const Slope12_134_SyncCell<TemplateTypeClass> as *mut Slope12_134_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope13_135_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope13_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope13_135_SyncCell<T> {}
unsafe impl<T> Send for Slope13_135_SyncCell<T> {}

unsafe fn __static_init_Slope13_135() -> Slope13_135_SyncCell<TemplateTypeClass> {
    Slope13_135_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope13_135: std::sync::OnceLock<Slope13_135_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope13_135_get() -> &'static TemplateTypeClass {
    &Slope13_135.get_or_init(|| unsafe { __static_init_Slope13_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope13_135_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope13_135.get_or_init(|| unsafe { __static_init_Slope13_135() });
    &mut (*(cell as *const Slope13_135_SyncCell<TemplateTypeClass> as *mut Slope13_135_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope14_136_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope14_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope14_136_SyncCell<T> {}
unsafe impl<T> Send for Slope14_136_SyncCell<T> {}

unsafe fn __static_init_Slope14_136() -> Slope14_136_SyncCell<TemplateTypeClass> {
    Slope14_136_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope14_136: std::sync::OnceLock<Slope14_136_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope14_136_get() -> &'static TemplateTypeClass {
    &Slope14_136.get_or_init(|| unsafe { __static_init_Slope14_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope14_136_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope14_136.get_or_init(|| unsafe { __static_init_Slope14_136() });
    &mut (*(cell as *const Slope14_136_SyncCell<TemplateTypeClass> as *mut Slope14_136_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope15_137_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope15_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope15_137_SyncCell<T> {}
unsafe impl<T> Send for Slope15_137_SyncCell<T> {}

unsafe fn __static_init_Slope15_137() -> Slope15_137_SyncCell<TemplateTypeClass> {
    Slope15_137_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope15_137: std::sync::OnceLock<Slope15_137_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope15_137_get() -> &'static TemplateTypeClass {
    &Slope15_137.get_or_init(|| unsafe { __static_init_Slope15_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope15_137_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope15_137.get_or_init(|| unsafe { __static_init_Slope15_137() });
    &mut (*(cell as *const Slope15_137_SyncCell<TemplateTypeClass> as *mut Slope15_137_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope16_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope16_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope16_138_SyncCell<T> {}
unsafe impl<T> Send for Slope16_138_SyncCell<T> {}

unsafe fn __static_init_Slope16_138() -> Slope16_138_SyncCell<TemplateTypeClass> {
    Slope16_138_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope16_138: std::sync::OnceLock<Slope16_138_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope16_138_get() -> &'static TemplateTypeClass {
    &Slope16_138.get_or_init(|| unsafe { __static_init_Slope16_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope16_138_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope16_138.get_or_init(|| unsafe { __static_init_Slope16_138() });
    &mut (*(cell as *const Slope16_138_SyncCell<TemplateTypeClass> as *mut Slope16_138_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope17_139_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope17_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope17_139_SyncCell<T> {}
unsafe impl<T> Send for Slope17_139_SyncCell<T> {}

unsafe fn __static_init_Slope17_139() -> Slope17_139_SyncCell<TemplateTypeClass> {
    Slope17_139_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope17_139: std::sync::OnceLock<Slope17_139_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope17_139_get() -> &'static TemplateTypeClass {
    &Slope17_139.get_or_init(|| unsafe { __static_init_Slope17_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope17_139_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope17_139.get_or_init(|| unsafe { __static_init_Slope17_139() });
    &mut (*(cell as *const Slope17_139_SyncCell<TemplateTypeClass> as *mut Slope17_139_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope18_140_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope18_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope18_140_SyncCell<T> {}
unsafe impl<T> Send for Slope18_140_SyncCell<T> {}

unsafe fn __static_init_Slope18_140() -> Slope18_140_SyncCell<TemplateTypeClass> {
    Slope18_140_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope18_140: std::sync::OnceLock<Slope18_140_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope18_140_get() -> &'static TemplateTypeClass {
    &Slope18_140.get_or_init(|| unsafe { __static_init_Slope18_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope18_140_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope18_140.get_or_init(|| unsafe { __static_init_Slope18_140() });
    &mut (*(cell as *const Slope18_140_SyncCell<TemplateTypeClass> as *mut Slope18_140_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope19_141_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope19_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope19_141_SyncCell<T> {}
unsafe impl<T> Send for Slope19_141_SyncCell<T> {}

unsafe fn __static_init_Slope19_141() -> Slope19_141_SyncCell<TemplateTypeClass> {
    Slope19_141_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope19_141: std::sync::OnceLock<Slope19_141_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope19_141_get() -> &'static TemplateTypeClass {
    &Slope19_141.get_or_init(|| unsafe { __static_init_Slope19_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope19_141_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope19_141.get_or_init(|| unsafe { __static_init_Slope19_141() });
    &mut (*(cell as *const Slope19_141_SyncCell<TemplateTypeClass> as *mut Slope19_141_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope20_142_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope20_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope20_142_SyncCell<T> {}
unsafe impl<T> Send for Slope20_142_SyncCell<T> {}

unsafe fn __static_init_Slope20_142() -> Slope20_142_SyncCell<TemplateTypeClass> {
    Slope20_142_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope20_142: std::sync::OnceLock<Slope20_142_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope20_142_get() -> &'static TemplateTypeClass {
    &Slope20_142.get_or_init(|| unsafe { __static_init_Slope20_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope20_142_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope20_142.get_or_init(|| unsafe { __static_init_Slope20_142() });
    &mut (*(cell as *const Slope20_142_SyncCell<TemplateTypeClass> as *mut Slope20_142_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope21_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope21_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope21_143_SyncCell<T> {}
unsafe impl<T> Send for Slope21_143_SyncCell<T> {}

unsafe fn __static_init_Slope21_143() -> Slope21_143_SyncCell<TemplateTypeClass> {
    Slope21_143_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope21_143: std::sync::OnceLock<Slope21_143_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope21_143_get() -> &'static TemplateTypeClass {
    &Slope21_143.get_or_init(|| unsafe { __static_init_Slope21_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope21_143_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope21_143.get_or_init(|| unsafe { __static_init_Slope21_143() });
    &mut (*(cell as *const Slope21_143_SyncCell<TemplateTypeClass> as *mut Slope21_143_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope22_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope22_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope22_144_SyncCell<T> {}
unsafe impl<T> Send for Slope22_144_SyncCell<T> {}

unsafe fn __static_init_Slope22_144() -> Slope22_144_SyncCell<TemplateTypeClass> {
    Slope22_144_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope22_144: std::sync::OnceLock<Slope22_144_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope22_144_get() -> &'static TemplateTypeClass {
    &Slope22_144.get_or_init(|| unsafe { __static_init_Slope22_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope22_144_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope22_144.get_or_init(|| unsafe { __static_init_Slope22_144() });
    &mut (*(cell as *const Slope22_144_SyncCell<TemplateTypeClass> as *mut Slope22_144_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope23_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope23_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope23_145_SyncCell<T> {}
unsafe impl<T> Send for Slope23_145_SyncCell<T> {}

unsafe fn __static_init_Slope23_145() -> Slope23_145_SyncCell<TemplateTypeClass> {
    Slope23_145_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope23_145: std::sync::OnceLock<Slope23_145_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope23_145_get() -> &'static TemplateTypeClass {
    &Slope23_145.get_or_init(|| unsafe { __static_init_Slope23_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope23_145_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope23_145.get_or_init(|| unsafe { __static_init_Slope23_145() });
    &mut (*(cell as *const Slope23_145_SyncCell<TemplateTypeClass> as *mut Slope23_145_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope24_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope24_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope24_146_SyncCell<T> {}
unsafe impl<T> Send for Slope24_146_SyncCell<T> {}

unsafe fn __static_init_Slope24_146() -> Slope24_146_SyncCell<TemplateTypeClass> {
    Slope24_146_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope24_146: std::sync::OnceLock<Slope24_146_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope24_146_get() -> &'static TemplateTypeClass {
    &Slope24_146.get_or_init(|| unsafe { __static_init_Slope24_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope24_146_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope24_146.get_or_init(|| unsafe { __static_init_Slope24_146() });
    &mut (*(cell as *const Slope24_146_SyncCell<TemplateTypeClass> as *mut Slope24_146_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope25_147_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope25_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope25_147_SyncCell<T> {}
unsafe impl<T> Send for Slope25_147_SyncCell<T> {}

unsafe fn __static_init_Slope25_147() -> Slope25_147_SyncCell<TemplateTypeClass> {
    Slope25_147_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope25_147: std::sync::OnceLock<Slope25_147_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope25_147_get() -> &'static TemplateTypeClass {
    &Slope25_147.get_or_init(|| unsafe { __static_init_Slope25_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope25_147_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope25_147.get_or_init(|| unsafe { __static_init_Slope25_147() });
    &mut (*(cell as *const Slope25_147_SyncCell<TemplateTypeClass> as *mut Slope25_147_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope26_148_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope26_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope26_148_SyncCell<T> {}
unsafe impl<T> Send for Slope26_148_SyncCell<T> {}

unsafe fn __static_init_Slope26_148() -> Slope26_148_SyncCell<TemplateTypeClass> {
    Slope26_148_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope26_148: std::sync::OnceLock<Slope26_148_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope26_148_get() -> &'static TemplateTypeClass {
    &Slope26_148.get_or_init(|| unsafe { __static_init_Slope26_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope26_148_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope26_148.get_or_init(|| unsafe { __static_init_Slope26_148() });
    &mut (*(cell as *const Slope26_148_SyncCell<TemplateTypeClass> as *mut Slope26_148_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope27_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope27_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope27_149_SyncCell<T> {}
unsafe impl<T> Send for Slope27_149_SyncCell<T> {}

unsafe fn __static_init_Slope27_149() -> Slope27_149_SyncCell<TemplateTypeClass> {
    Slope27_149_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope27_149: std::sync::OnceLock<Slope27_149_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope27_149_get() -> &'static TemplateTypeClass {
    &Slope27_149.get_or_init(|| unsafe { __static_init_Slope27_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope27_149_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope27_149.get_or_init(|| unsafe { __static_init_Slope27_149() });
    &mut (*(cell as *const Slope27_149_SyncCell<TemplateTypeClass> as *mut Slope27_149_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope28_150_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope28_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope28_150_SyncCell<T> {}
unsafe impl<T> Send for Slope28_150_SyncCell<T> {}

unsafe fn __static_init_Slope28_150() -> Slope28_150_SyncCell<TemplateTypeClass> {
    Slope28_150_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope28_150: std::sync::OnceLock<Slope28_150_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope28_150_get() -> &'static TemplateTypeClass {
    &Slope28_150.get_or_init(|| unsafe { __static_init_Slope28_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope28_150_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope28_150.get_or_init(|| unsafe { __static_init_Slope28_150() });
    &mut (*(cell as *const Slope28_150_SyncCell<TemplateTypeClass> as *mut Slope28_150_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope29_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope29_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope29_151_SyncCell<T> {}
unsafe impl<T> Send for Slope29_151_SyncCell<T> {}

unsafe fn __static_init_Slope29_151() -> Slope29_151_SyncCell<TemplateTypeClass> {
    Slope29_151_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope29_151: std::sync::OnceLock<Slope29_151_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope29_151_get() -> &'static TemplateTypeClass {
    &Slope29_151.get_or_init(|| unsafe { __static_init_Slope29_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope29_151_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope29_151.get_or_init(|| unsafe { __static_init_Slope29_151() });
    &mut (*(cell as *const Slope29_151_SyncCell<TemplateTypeClass> as *mut Slope29_151_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope30_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope30_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope30_152_SyncCell<T> {}
unsafe impl<T> Send for Slope30_152_SyncCell<T> {}

unsafe fn __static_init_Slope30_152() -> Slope30_152_SyncCell<TemplateTypeClass> {
    Slope30_152_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope30_152: std::sync::OnceLock<Slope30_152_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope30_152_get() -> &'static TemplateTypeClass {
    &Slope30_152.get_or_init(|| unsafe { __static_init_Slope30_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope30_152_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope30_152.get_or_init(|| unsafe { __static_init_Slope30_152() });
    &mut (*(cell as *const Slope30_152_SyncCell<TemplateTypeClass> as *mut Slope30_152_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope31_153_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope31_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope31_153_SyncCell<T> {}
unsafe impl<T> Send for Slope31_153_SyncCell<T> {}

unsafe fn __static_init_Slope31_153() -> Slope31_153_SyncCell<TemplateTypeClass> {
    Slope31_153_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope31_153: std::sync::OnceLock<Slope31_153_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope31_153_get() -> &'static TemplateTypeClass {
    &Slope31_153.get_or_init(|| unsafe { __static_init_Slope31_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope31_153_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope31_153.get_or_init(|| unsafe { __static_init_Slope31_153() });
    &mut (*(cell as *const Slope31_153_SyncCell<TemplateTypeClass> as *mut Slope31_153_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope32_154_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope32_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope32_154_SyncCell<T> {}
unsafe impl<T> Send for Slope32_154_SyncCell<T> {}

unsafe fn __static_init_Slope32_154() -> Slope32_154_SyncCell<TemplateTypeClass> {
    Slope32_154_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope32_154: std::sync::OnceLock<Slope32_154_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope32_154_get() -> &'static TemplateTypeClass {
    &Slope32_154.get_or_init(|| unsafe { __static_init_Slope32_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope32_154_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope32_154.get_or_init(|| unsafe { __static_init_Slope32_154() });
    &mut (*(cell as *const Slope32_154_SyncCell<TemplateTypeClass> as *mut Slope32_154_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope33_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope33_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope33_155_SyncCell<T> {}
unsafe impl<T> Send for Slope33_155_SyncCell<T> {}

unsafe fn __static_init_Slope33_155() -> Slope33_155_SyncCell<TemplateTypeClass> {
    Slope33_155_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope33_155: std::sync::OnceLock<Slope33_155_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope33_155_get() -> &'static TemplateTypeClass {
    &Slope33_155.get_or_init(|| unsafe { __static_init_Slope33_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope33_155_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope33_155.get_or_init(|| unsafe { __static_init_Slope33_155() });
    &mut (*(cell as *const Slope33_155_SyncCell<TemplateTypeClass> as *mut Slope33_155_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope34_156_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope34_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope34_156_SyncCell<T> {}
unsafe impl<T> Send for Slope34_156_SyncCell<T> {}

unsafe fn __static_init_Slope34_156() -> Slope34_156_SyncCell<TemplateTypeClass> {
    Slope34_156_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope34_156: std::sync::OnceLock<Slope34_156_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope34_156_get() -> &'static TemplateTypeClass {
    &Slope34_156.get_or_init(|| unsafe { __static_init_Slope34_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope34_156_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope34_156.get_or_init(|| unsafe { __static_init_Slope34_156() });
    &mut (*(cell as *const Slope34_156_SyncCell<TemplateTypeClass> as *mut Slope34_156_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope35_157_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope35_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope35_157_SyncCell<T> {}
unsafe impl<T> Send for Slope35_157_SyncCell<T> {}

unsafe fn __static_init_Slope35_157() -> Slope35_157_SyncCell<TemplateTypeClass> {
    Slope35_157_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope35_157: std::sync::OnceLock<Slope35_157_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope35_157_get() -> &'static TemplateTypeClass {
    &Slope35_157.get_or_init(|| unsafe { __static_init_Slope35_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope35_157_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope35_157.get_or_init(|| unsafe { __static_init_Slope35_157() });
    &mut (*(cell as *const Slope35_157_SyncCell<TemplateTypeClass> as *mut Slope35_157_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope36_158_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope36_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope36_158_SyncCell<T> {}
unsafe impl<T> Send for Slope36_158_SyncCell<T> {}

unsafe fn __static_init_Slope36_158() -> Slope36_158_SyncCell<TemplateTypeClass> {
    Slope36_158_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope36_158: std::sync::OnceLock<Slope36_158_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope36_158_get() -> &'static TemplateTypeClass {
    &Slope36_158.get_or_init(|| unsafe { __static_init_Slope36_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope36_158_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope36_158.get_or_init(|| unsafe { __static_init_Slope36_158() });
    &mut (*(cell as *const Slope36_158_SyncCell<TemplateTypeClass> as *mut Slope36_158_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope37_159_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope37_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope37_159_SyncCell<T> {}
unsafe impl<T> Send for Slope37_159_SyncCell<T> {}

unsafe fn __static_init_Slope37_159() -> Slope37_159_SyncCell<TemplateTypeClass> {
    Slope37_159_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope37_159: std::sync::OnceLock<Slope37_159_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope37_159_get() -> &'static TemplateTypeClass {
    &Slope37_159.get_or_init(|| unsafe { __static_init_Slope37_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope37_159_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope37_159.get_or_init(|| unsafe { __static_init_Slope37_159() });
    &mut (*(cell as *const Slope37_159_SyncCell<TemplateTypeClass> as *mut Slope37_159_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope38_160_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope38_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope38_160_SyncCell<T> {}
unsafe impl<T> Send for Slope38_160_SyncCell<T> {}

unsafe fn __static_init_Slope38_160() -> Slope38_160_SyncCell<TemplateTypeClass> {
    Slope38_160_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope38_160: std::sync::OnceLock<Slope38_160_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope38_160_get() -> &'static TemplateTypeClass {
    &Slope38_160.get_or_init(|| unsafe { __static_init_Slope38_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope38_160_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope38_160.get_or_init(|| unsafe { __static_init_Slope38_160() });
    &mut (*(cell as *const Slope38_160_SyncCell<TemplateTypeClass> as *mut Slope38_160_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch01_161_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch01_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch01_161_SyncCell<T> {}
unsafe impl<T> Send for Patch01_161_SyncCell<T> {}

unsafe fn __static_init_Patch01_161() -> Patch01_161_SyncCell<TemplateTypeClass> {
    Patch01_161_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch01_161: std::sync::OnceLock<Patch01_161_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch01_161_get() -> &'static TemplateTypeClass {
    &Patch01_161.get_or_init(|| unsafe { __static_init_Patch01_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch01_161_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch01_161.get_or_init(|| unsafe { __static_init_Patch01_161() });
    &mut (*(cell as *const Patch01_161_SyncCell<TemplateTypeClass> as *mut Patch01_161_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch02_162_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch02_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch02_162_SyncCell<T> {}
unsafe impl<T> Send for Patch02_162_SyncCell<T> {}

unsafe fn __static_init_Patch02_162() -> Patch02_162_SyncCell<TemplateTypeClass> {
    Patch02_162_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch02_162: std::sync::OnceLock<Patch02_162_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch02_162_get() -> &'static TemplateTypeClass {
    &Patch02_162.get_or_init(|| unsafe { __static_init_Patch02_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch02_162_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch02_162.get_or_init(|| unsafe { __static_init_Patch02_162() });
    &mut (*(cell as *const Patch02_162_SyncCell<TemplateTypeClass> as *mut Patch02_162_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch03_163_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch03_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch03_163_SyncCell<T> {}
unsafe impl<T> Send for Patch03_163_SyncCell<T> {}

unsafe fn __static_init_Patch03_163() -> Patch03_163_SyncCell<TemplateTypeClass> {
    Patch03_163_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch03_163: std::sync::OnceLock<Patch03_163_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch03_163_get() -> &'static TemplateTypeClass {
    &Patch03_163.get_or_init(|| unsafe { __static_init_Patch03_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch03_163_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch03_163.get_or_init(|| unsafe { __static_init_Patch03_163() });
    &mut (*(cell as *const Patch03_163_SyncCell<TemplateTypeClass> as *mut Patch03_163_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch04_164_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch04_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch04_164_SyncCell<T> {}
unsafe impl<T> Send for Patch04_164_SyncCell<T> {}

unsafe fn __static_init_Patch04_164() -> Patch04_164_SyncCell<TemplateTypeClass> {
    Patch04_164_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch04_164: std::sync::OnceLock<Patch04_164_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch04_164_get() -> &'static TemplateTypeClass {
    &Patch04_164.get_or_init(|| unsafe { __static_init_Patch04_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch04_164_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch04_164.get_or_init(|| unsafe { __static_init_Patch04_164() });
    &mut (*(cell as *const Patch04_164_SyncCell<TemplateTypeClass> as *mut Patch04_164_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch07_165_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch07_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch07_165_SyncCell<T> {}
unsafe impl<T> Send for Patch07_165_SyncCell<T> {}

unsafe fn __static_init_Patch07_165() -> Patch07_165_SyncCell<TemplateTypeClass> {
    Patch07_165_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch07_165: std::sync::OnceLock<Patch07_165_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch07_165_get() -> &'static TemplateTypeClass {
    &Patch07_165.get_or_init(|| unsafe { __static_init_Patch07_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch07_165_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch07_165.get_or_init(|| unsafe { __static_init_Patch07_165() });
    &mut (*(cell as *const Patch07_165_SyncCell<TemplateTypeClass> as *mut Patch07_165_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch08_166_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch08_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch08_166_SyncCell<T> {}
unsafe impl<T> Send for Patch08_166_SyncCell<T> {}

unsafe fn __static_init_Patch08_166() -> Patch08_166_SyncCell<TemplateTypeClass> {
    Patch08_166_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch08_166: std::sync::OnceLock<Patch08_166_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch08_166_get() -> &'static TemplateTypeClass {
    &Patch08_166.get_or_init(|| unsafe { __static_init_Patch08_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch08_166_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch08_166.get_or_init(|| unsafe { __static_init_Patch08_166() });
    &mut (*(cell as *const Patch08_166_SyncCell<TemplateTypeClass> as *mut Patch08_166_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch13_167_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch13_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch13_167_SyncCell<T> {}
unsafe impl<T> Send for Patch13_167_SyncCell<T> {}

unsafe fn __static_init_Patch13_167() -> Patch13_167_SyncCell<TemplateTypeClass> {
    Patch13_167_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch13_167: std::sync::OnceLock<Patch13_167_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch13_167_get() -> &'static TemplateTypeClass {
    &Patch13_167.get_or_init(|| unsafe { __static_init_Patch13_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch13_167_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch13_167.get_or_init(|| unsafe { __static_init_Patch13_167() });
    &mut (*(cell as *const Patch13_167_SyncCell<TemplateTypeClass> as *mut Patch13_167_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch14_168_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch14_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch14_168_SyncCell<T> {}
unsafe impl<T> Send for Patch14_168_SyncCell<T> {}

unsafe fn __static_init_Patch14_168() -> Patch14_168_SyncCell<TemplateTypeClass> {
    Patch14_168_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch14_168: std::sync::OnceLock<Patch14_168_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch14_168_get() -> &'static TemplateTypeClass {
    &Patch14_168.get_or_init(|| unsafe { __static_init_Patch14_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch14_168_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch14_168.get_or_init(|| unsafe { __static_init_Patch14_168() });
    &mut (*(cell as *const Patch14_168_SyncCell<TemplateTypeClass> as *mut Patch14_168_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch15_169_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch15_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch15_169_SyncCell<T> {}
unsafe impl<T> Send for Patch15_169_SyncCell<T> {}

unsafe fn __static_init_Patch15_169() -> Patch15_169_SyncCell<TemplateTypeClass> {
    Patch15_169_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch15_169: std::sync::OnceLock<Patch15_169_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch15_169_get() -> &'static TemplateTypeClass {
    &Patch15_169.get_or_init(|| unsafe { __static_init_Patch15_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch15_169_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch15_169.get_or_init(|| unsafe { __static_init_Patch15_169() });
    &mut (*(cell as *const Patch15_169_SyncCell<TemplateTypeClass> as *mut Patch15_169_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River01_170_SyncCell<T>(T);
impl<T> std::ops::Deref for River01_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River01_170_SyncCell<T> {}
unsafe impl<T> Send for River01_170_SyncCell<T> {}

unsafe fn __static_init_River01_170() -> River01_170_SyncCell<TemplateTypeClass> {
    River01_170_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River01_170: std::sync::OnceLock<River01_170_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River01_170_get() -> &'static TemplateTypeClass {
    &River01_170.get_or_init(|| unsafe { __static_init_River01_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River01_170_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River01_170.get_or_init(|| unsafe { __static_init_River01_170() });
    &mut (*(cell as *const River01_170_SyncCell<TemplateTypeClass> as *mut River01_170_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River02_171_SyncCell<T>(T);
impl<T> std::ops::Deref for River02_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River02_171_SyncCell<T> {}
unsafe impl<T> Send for River02_171_SyncCell<T> {}

unsafe fn __static_init_River02_171() -> River02_171_SyncCell<TemplateTypeClass> {
    River02_171_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River02_171: std::sync::OnceLock<River02_171_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River02_171_get() -> &'static TemplateTypeClass {
    &River02_171.get_or_init(|| unsafe { __static_init_River02_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River02_171_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River02_171.get_or_init(|| unsafe { __static_init_River02_171() });
    &mut (*(cell as *const River02_171_SyncCell<TemplateTypeClass> as *mut River02_171_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River03_172_SyncCell<T>(T);
impl<T> std::ops::Deref for River03_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River03_172_SyncCell<T> {}
unsafe impl<T> Send for River03_172_SyncCell<T> {}

unsafe fn __static_init_River03_172() -> River03_172_SyncCell<TemplateTypeClass> {
    River03_172_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River03_172: std::sync::OnceLock<River03_172_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River03_172_get() -> &'static TemplateTypeClass {
    &River03_172.get_or_init(|| unsafe { __static_init_River03_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River03_172_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River03_172.get_or_init(|| unsafe { __static_init_River03_172() });
    &mut (*(cell as *const River03_172_SyncCell<TemplateTypeClass> as *mut River03_172_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River04_173_SyncCell<T>(T);
impl<T> std::ops::Deref for River04_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River04_173_SyncCell<T> {}
unsafe impl<T> Send for River04_173_SyncCell<T> {}

unsafe fn __static_init_River04_173() -> River04_173_SyncCell<TemplateTypeClass> {
    River04_173_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River04_173: std::sync::OnceLock<River04_173_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River04_173_get() -> &'static TemplateTypeClass {
    &River04_173.get_or_init(|| unsafe { __static_init_River04_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River04_173_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River04_173.get_or_init(|| unsafe { __static_init_River04_173() });
    &mut (*(cell as *const River04_173_SyncCell<TemplateTypeClass> as *mut River04_173_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River05_174_SyncCell<T>(T);
impl<T> std::ops::Deref for River05_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River05_174_SyncCell<T> {}
unsafe impl<T> Send for River05_174_SyncCell<T> {}

unsafe fn __static_init_River05_174() -> River05_174_SyncCell<TemplateTypeClass> {
    River05_174_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River05_174: std::sync::OnceLock<River05_174_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River05_174_get() -> &'static TemplateTypeClass {
    &River05_174.get_or_init(|| unsafe { __static_init_River05_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River05_174_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River05_174.get_or_init(|| unsafe { __static_init_River05_174() });
    &mut (*(cell as *const River05_174_SyncCell<TemplateTypeClass> as *mut River05_174_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River06_175_SyncCell<T>(T);
impl<T> std::ops::Deref for River06_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River06_175_SyncCell<T> {}
unsafe impl<T> Send for River06_175_SyncCell<T> {}

unsafe fn __static_init_River06_175() -> River06_175_SyncCell<TemplateTypeClass> {
    River06_175_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River06_175: std::sync::OnceLock<River06_175_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River06_175_get() -> &'static TemplateTypeClass {
    &River06_175.get_or_init(|| unsafe { __static_init_River06_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River06_175_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River06_175.get_or_init(|| unsafe { __static_init_River06_175() });
    &mut (*(cell as *const River06_175_SyncCell<TemplateTypeClass> as *mut River06_175_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River07_176_SyncCell<T>(T);
impl<T> std::ops::Deref for River07_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River07_176_SyncCell<T> {}
unsafe impl<T> Send for River07_176_SyncCell<T> {}

unsafe fn __static_init_River07_176() -> River07_176_SyncCell<TemplateTypeClass> {
    River07_176_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River07_176: std::sync::OnceLock<River07_176_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River07_176_get() -> &'static TemplateTypeClass {
    &River07_176.get_or_init(|| unsafe { __static_init_River07_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River07_176_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River07_176.get_or_init(|| unsafe { __static_init_River07_176() });
    &mut (*(cell as *const River07_176_SyncCell<TemplateTypeClass> as *mut River07_176_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River08_177_SyncCell<T>(T);
impl<T> std::ops::Deref for River08_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River08_177_SyncCell<T> {}
unsafe impl<T> Send for River08_177_SyncCell<T> {}

unsafe fn __static_init_River08_177() -> River08_177_SyncCell<TemplateTypeClass> {
    River08_177_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River08_177: std::sync::OnceLock<River08_177_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River08_177_get() -> &'static TemplateTypeClass {
    &River08_177.get_or_init(|| unsafe { __static_init_River08_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River08_177_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River08_177.get_or_init(|| unsafe { __static_init_River08_177() });
    &mut (*(cell as *const River08_177_SyncCell<TemplateTypeClass> as *mut River08_177_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River09_178_SyncCell<T>(T);
impl<T> std::ops::Deref for River09_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River09_178_SyncCell<T> {}
unsafe impl<T> Send for River09_178_SyncCell<T> {}

unsafe fn __static_init_River09_178() -> River09_178_SyncCell<TemplateTypeClass> {
    River09_178_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River09_178: std::sync::OnceLock<River09_178_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River09_178_get() -> &'static TemplateTypeClass {
    &River09_178.get_or_init(|| unsafe { __static_init_River09_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River09_178_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River09_178.get_or_init(|| unsafe { __static_init_River09_178() });
    &mut (*(cell as *const River09_178_SyncCell<TemplateTypeClass> as *mut River09_178_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River10_179_SyncCell<T>(T);
impl<T> std::ops::Deref for River10_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River10_179_SyncCell<T> {}
unsafe impl<T> Send for River10_179_SyncCell<T> {}

unsafe fn __static_init_River10_179() -> River10_179_SyncCell<TemplateTypeClass> {
    River10_179_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River10_179: std::sync::OnceLock<River10_179_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River10_179_get() -> &'static TemplateTypeClass {
    &River10_179.get_or_init(|| unsafe { __static_init_River10_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River10_179_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River10_179.get_or_init(|| unsafe { __static_init_River10_179() });
    &mut (*(cell as *const River10_179_SyncCell<TemplateTypeClass> as *mut River10_179_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River11_180_SyncCell<T>(T);
impl<T> std::ops::Deref for River11_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River11_180_SyncCell<T> {}
unsafe impl<T> Send for River11_180_SyncCell<T> {}

unsafe fn __static_init_River11_180() -> River11_180_SyncCell<TemplateTypeClass> {
    River11_180_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River11_180: std::sync::OnceLock<River11_180_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River11_180_get() -> &'static TemplateTypeClass {
    &River11_180.get_or_init(|| unsafe { __static_init_River11_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River11_180_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River11_180.get_or_init(|| unsafe { __static_init_River11_180() });
    &mut (*(cell as *const River11_180_SyncCell<TemplateTypeClass> as *mut River11_180_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River12_181_SyncCell<T>(T);
impl<T> std::ops::Deref for River12_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River12_181_SyncCell<T> {}
unsafe impl<T> Send for River12_181_SyncCell<T> {}

unsafe fn __static_init_River12_181() -> River12_181_SyncCell<TemplateTypeClass> {
    River12_181_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River12_181: std::sync::OnceLock<River12_181_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River12_181_get() -> &'static TemplateTypeClass {
    &River12_181.get_or_init(|| unsafe { __static_init_River12_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River12_181_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River12_181.get_or_init(|| unsafe { __static_init_River12_181() });
    &mut (*(cell as *const River12_181_SyncCell<TemplateTypeClass> as *mut River12_181_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River13_182_SyncCell<T>(T);
impl<T> std::ops::Deref for River13_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River13_182_SyncCell<T> {}
unsafe impl<T> Send for River13_182_SyncCell<T> {}

unsafe fn __static_init_River13_182() -> River13_182_SyncCell<TemplateTypeClass> {
    River13_182_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River13_182: std::sync::OnceLock<River13_182_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River13_182_get() -> &'static TemplateTypeClass {
    &River13_182.get_or_init(|| unsafe { __static_init_River13_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River13_182_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River13_182.get_or_init(|| unsafe { __static_init_River13_182() });
    &mut (*(cell as *const River13_182_SyncCell<TemplateTypeClass> as *mut River13_182_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River14_183_SyncCell<T>(T);
impl<T> std::ops::Deref for River14_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River14_183_SyncCell<T> {}
unsafe impl<T> Send for River14_183_SyncCell<T> {}

unsafe fn __static_init_River14_183() -> River14_183_SyncCell<TemplateTypeClass> {
    River14_183_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River14_183: std::sync::OnceLock<River14_183_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River14_183_get() -> &'static TemplateTypeClass {
    &River14_183.get_or_init(|| unsafe { __static_init_River14_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River14_183_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River14_183.get_or_init(|| unsafe { __static_init_River14_183() });
    &mut (*(cell as *const River14_183_SyncCell<TemplateTypeClass> as *mut River14_183_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River15_184_SyncCell<T>(T);
impl<T> std::ops::Deref for River15_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River15_184_SyncCell<T> {}
unsafe impl<T> Send for River15_184_SyncCell<T> {}

unsafe fn __static_init_River15_184() -> River15_184_SyncCell<TemplateTypeClass> {
    River15_184_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River15_184: std::sync::OnceLock<River15_184_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River15_184_get() -> &'static TemplateTypeClass {
    &River15_184.get_or_init(|| unsafe { __static_init_River15_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River15_184_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River15_184.get_or_init(|| unsafe { __static_init_River15_184() });
    &mut (*(cell as *const River15_184_SyncCell<TemplateTypeClass> as *mut River15_184_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ford1_185_SyncCell<T>(T);
impl<T> std::ops::Deref for Ford1_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ford1_185_SyncCell<T> {}
unsafe impl<T> Send for Ford1_185_SyncCell<T> {}

unsafe fn __static_init_Ford1_185() -> Ford1_185_SyncCell<TemplateTypeClass> {
    Ford1_185_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Ford1_185: std::sync::OnceLock<Ford1_185_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ford1_185_get() -> &'static TemplateTypeClass {
    &Ford1_185.get_or_init(|| unsafe { __static_init_Ford1_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ford1_185_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Ford1_185.get_or_init(|| unsafe { __static_init_Ford1_185() });
    &mut (*(cell as *const Ford1_185_SyncCell<TemplateTypeClass> as *mut Ford1_185_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ford2_186_SyncCell<T>(T);
impl<T> std::ops::Deref for Ford2_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ford2_186_SyncCell<T> {}
unsafe impl<T> Send for Ford2_186_SyncCell<T> {}

unsafe fn __static_init_Ford2_186() -> Ford2_186_SyncCell<TemplateTypeClass> {
    Ford2_186_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Ford2_186: std::sync::OnceLock<Ford2_186_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ford2_186_get() -> &'static TemplateTypeClass {
    &Ford2_186.get_or_init(|| unsafe { __static_init_Ford2_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ford2_186_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Ford2_186.get_or_init(|| unsafe { __static_init_Ford2_186() });
    &mut (*(cell as *const Ford2_186_SyncCell<TemplateTypeClass> as *mut Ford2_186_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls1_187_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls1_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls1_187_SyncCell<T> {}
unsafe impl<T> Send for Falls1_187_SyncCell<T> {}

unsafe fn __static_init_Falls1_187() -> Falls1_187_SyncCell<TemplateTypeClass> {
    Falls1_187_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Falls1_187: std::sync::OnceLock<Falls1_187_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls1_187_get() -> &'static TemplateTypeClass {
    &Falls1_187.get_or_init(|| unsafe { __static_init_Falls1_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls1_187_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls1_187.get_or_init(|| unsafe { __static_init_Falls1_187() });
    &mut (*(cell as *const Falls1_187_SyncCell<TemplateTypeClass> as *mut Falls1_187_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls1a_188_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls1a_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls1a_188_SyncCell<T> {}
unsafe impl<T> Send for Falls1a_188_SyncCell<T> {}

unsafe fn __static_init_Falls1a_188() -> Falls1a_188_SyncCell<TemplateTypeClass> {
    Falls1a_188_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Falls1a_188: std::sync::OnceLock<Falls1a_188_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls1a_188_get() -> &'static TemplateTypeClass {
    &Falls1a_188.get_or_init(|| unsafe { __static_init_Falls1a_188() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls1a_188_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls1a_188.get_or_init(|| unsafe { __static_init_Falls1a_188() });
    &mut (*(cell as *const Falls1a_188_SyncCell<TemplateTypeClass> as *mut Falls1a_188_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls2_189_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls2_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls2_189_SyncCell<T> {}
unsafe impl<T> Send for Falls2_189_SyncCell<T> {}

unsafe fn __static_init_Falls2_189() -> Falls2_189_SyncCell<TemplateTypeClass> {
    Falls2_189_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Falls2_189: std::sync::OnceLock<Falls2_189_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls2_189_get() -> &'static TemplateTypeClass {
    &Falls2_189.get_or_init(|| unsafe { __static_init_Falls2_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls2_189_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls2_189.get_or_init(|| unsafe { __static_init_Falls2_189() });
    &mut (*(cell as *const Falls2_189_SyncCell<TemplateTypeClass> as *mut Falls2_189_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls2a_190_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls2a_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls2a_190_SyncCell<T> {}
unsafe impl<T> Send for Falls2a_190_SyncCell<T> {}

unsafe fn __static_init_Falls2a_190() -> Falls2a_190_SyncCell<TemplateTypeClass> {
    Falls2a_190_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Falls2a_190: std::sync::OnceLock<Falls2a_190_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls2a_190_get() -> &'static TemplateTypeClass {
    &Falls2a_190.get_or_init(|| unsafe { __static_init_Falls2a_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls2a_190_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls2a_190.get_or_init(|| unsafe { __static_init_Falls2a_190() });
    &mut (*(cell as *const Falls2a_190_SyncCell<TemplateTypeClass> as *mut Falls2a_190_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1x_191_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1x_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1x_191_SyncCell<T> {}
unsafe impl<T> Send for Bridge1x_191_SyncCell<T> {}

unsafe fn __static_init_Bridge1x_191() -> Bridge1x_191_SyncCell<TemplateTypeClass> {
    Bridge1x_191_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1x_191: std::sync::OnceLock<Bridge1x_191_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1x_191_get() -> &'static TemplateTypeClass {
    &Bridge1x_191.get_or_init(|| unsafe { __static_init_Bridge1x_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1x_191_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1x_191.get_or_init(|| unsafe { __static_init_Bridge1x_191() });
    &mut (*(cell as *const Bridge1x_191_SyncCell<TemplateTypeClass> as *mut Bridge1x_191_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1_192_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1_192_SyncCell<T> {}
unsafe impl<T> Send for Bridge1_192_SyncCell<T> {}

unsafe fn __static_init_Bridge1_192() -> Bridge1_192_SyncCell<TemplateTypeClass> {
    Bridge1_192_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1_192: std::sync::OnceLock<Bridge1_192_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1_192_get() -> &'static TemplateTypeClass {
    &Bridge1_192.get_or_init(|| unsafe { __static_init_Bridge1_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1_192_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1_192.get_or_init(|| unsafe { __static_init_Bridge1_192() });
    &mut (*(cell as *const Bridge1_192_SyncCell<TemplateTypeClass> as *mut Bridge1_192_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1h_193_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1h_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1h_193_SyncCell<T> {}
unsafe impl<T> Send for Bridge1h_193_SyncCell<T> {}

unsafe fn __static_init_Bridge1h_193() -> Bridge1h_193_SyncCell<TemplateTypeClass> {
    Bridge1h_193_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1h_193: std::sync::OnceLock<Bridge1h_193_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1h_193_get() -> &'static TemplateTypeClass {
    &Bridge1h_193.get_or_init(|| unsafe { __static_init_Bridge1h_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1h_193_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1h_193.get_or_init(|| unsafe { __static_init_Bridge1h_193() });
    &mut (*(cell as *const Bridge1h_193_SyncCell<TemplateTypeClass> as *mut Bridge1h_193_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1d_194_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1d_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1d_194_SyncCell<T> {}
unsafe impl<T> Send for Bridge1d_194_SyncCell<T> {}

unsafe fn __static_init_Bridge1d_194() -> Bridge1d_194_SyncCell<TemplateTypeClass> {
    Bridge1d_194_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1d_194: std::sync::OnceLock<Bridge1d_194_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1d_194_get() -> &'static TemplateTypeClass {
    &Bridge1d_194.get_or_init(|| unsafe { __static_init_Bridge1d_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1d_194_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1d_194.get_or_init(|| unsafe { __static_init_Bridge1d_194() });
    &mut (*(cell as *const Bridge1d_194_SyncCell<TemplateTypeClass> as *mut Bridge1d_194_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2x_195_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2x_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2x_195_SyncCell<T> {}
unsafe impl<T> Send for Bridge2x_195_SyncCell<T> {}

unsafe fn __static_init_Bridge2x_195() -> Bridge2x_195_SyncCell<TemplateTypeClass> {
    Bridge2x_195_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2x_195: std::sync::OnceLock<Bridge2x_195_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2x_195_get() -> &'static TemplateTypeClass {
    &Bridge2x_195.get_or_init(|| unsafe { __static_init_Bridge2x_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2x_195_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2x_195.get_or_init(|| unsafe { __static_init_Bridge2x_195() });
    &mut (*(cell as *const Bridge2x_195_SyncCell<TemplateTypeClass> as *mut Bridge2x_195_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2_196_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2_196_SyncCell<T> {}
unsafe impl<T> Send for Bridge2_196_SyncCell<T> {}

unsafe fn __static_init_Bridge2_196() -> Bridge2_196_SyncCell<TemplateTypeClass> {
    Bridge2_196_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2_196: std::sync::OnceLock<Bridge2_196_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2_196_get() -> &'static TemplateTypeClass {
    &Bridge2_196.get_or_init(|| unsafe { __static_init_Bridge2_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2_196_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2_196.get_or_init(|| unsafe { __static_init_Bridge2_196() });
    &mut (*(cell as *const Bridge2_196_SyncCell<TemplateTypeClass> as *mut Bridge2_196_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2h_197_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2h_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2h_197_SyncCell<T> {}
unsafe impl<T> Send for Bridge2h_197_SyncCell<T> {}

unsafe fn __static_init_Bridge2h_197() -> Bridge2h_197_SyncCell<TemplateTypeClass> {
    Bridge2h_197_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2h_197: std::sync::OnceLock<Bridge2h_197_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2h_197_get() -> &'static TemplateTypeClass {
    &Bridge2h_197.get_or_init(|| unsafe { __static_init_Bridge2h_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2h_197_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2h_197.get_or_init(|| unsafe { __static_init_Bridge2h_197() });
    &mut (*(cell as *const Bridge2h_197_SyncCell<TemplateTypeClass> as *mut Bridge2h_197_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2d_198_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2d_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2d_198_SyncCell<T> {}
unsafe impl<T> Send for Bridge2d_198_SyncCell<T> {}

unsafe fn __static_init_Bridge2d_198() -> Bridge2d_198_SyncCell<TemplateTypeClass> {
    Bridge2d_198_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2d_198: std::sync::OnceLock<Bridge2d_198_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2d_198_get() -> &'static TemplateTypeClass {
    &Bridge2d_198.get_or_init(|| unsafe { __static_init_Bridge2d_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2d_198_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2d_198.get_or_init(|| unsafe { __static_init_Bridge2d_198() });
    &mut (*(cell as *const Bridge2d_198_SyncCell<TemplateTypeClass> as *mut Bridge2d_198_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1ax_199_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1ax_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1ax_199_SyncCell<T> {}
unsafe impl<T> Send for Bridge1ax_199_SyncCell<T> {}

unsafe fn __static_init_Bridge1ax_199() -> Bridge1ax_199_SyncCell<TemplateTypeClass> {
    Bridge1ax_199_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1ax_199: std::sync::OnceLock<Bridge1ax_199_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1ax_199_get() -> &'static TemplateTypeClass {
    &Bridge1ax_199.get_or_init(|| unsafe { __static_init_Bridge1ax_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1ax_199_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1ax_199.get_or_init(|| unsafe { __static_init_Bridge1ax_199() });
    &mut (*(cell as *const Bridge1ax_199_SyncCell<TemplateTypeClass> as *mut Bridge1ax_199_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1a_200_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1a_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1a_200_SyncCell<T> {}
unsafe impl<T> Send for Bridge1a_200_SyncCell<T> {}

unsafe fn __static_init_Bridge1a_200() -> Bridge1a_200_SyncCell<TemplateTypeClass> {
    Bridge1a_200_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1a_200: std::sync::OnceLock<Bridge1a_200_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1a_200_get() -> &'static TemplateTypeClass {
    &Bridge1a_200.get_or_init(|| unsafe { __static_init_Bridge1a_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1a_200_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1a_200.get_or_init(|| unsafe { __static_init_Bridge1a_200() });
    &mut (*(cell as *const Bridge1a_200_SyncCell<TemplateTypeClass> as *mut Bridge1a_200_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1b_201_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1b_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1b_201_SyncCell<T> {}
unsafe impl<T> Send for Bridge1b_201_SyncCell<T> {}

unsafe fn __static_init_Bridge1b_201() -> Bridge1b_201_SyncCell<TemplateTypeClass> {
    Bridge1b_201_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1b_201: std::sync::OnceLock<Bridge1b_201_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1b_201_get() -> &'static TemplateTypeClass {
    &Bridge1b_201.get_or_init(|| unsafe { __static_init_Bridge1b_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1b_201_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1b_201.get_or_init(|| unsafe { __static_init_Bridge1b_201() });
    &mut (*(cell as *const Bridge1b_201_SyncCell<TemplateTypeClass> as *mut Bridge1b_201_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1c_202_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1c_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1c_202_SyncCell<T> {}
unsafe impl<T> Send for Bridge1c_202_SyncCell<T> {}

unsafe fn __static_init_Bridge1c_202() -> Bridge1c_202_SyncCell<TemplateTypeClass> {
    Bridge1c_202_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1c_202: std::sync::OnceLock<Bridge1c_202_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1c_202_get() -> &'static TemplateTypeClass {
    &Bridge1c_202.get_or_init(|| unsafe { __static_init_Bridge1c_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1c_202_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1c_202.get_or_init(|| unsafe { __static_init_Bridge1c_202() });
    &mut (*(cell as *const Bridge1c_202_SyncCell<TemplateTypeClass> as *mut Bridge1c_202_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2ax_203_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2ax_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2ax_203_SyncCell<T> {}
unsafe impl<T> Send for Bridge2ax_203_SyncCell<T> {}

unsafe fn __static_init_Bridge2ax_203() -> Bridge2ax_203_SyncCell<TemplateTypeClass> {
    Bridge2ax_203_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2ax_203: std::sync::OnceLock<Bridge2ax_203_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2ax_203_get() -> &'static TemplateTypeClass {
    &Bridge2ax_203.get_or_init(|| unsafe { __static_init_Bridge2ax_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2ax_203_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2ax_203.get_or_init(|| unsafe { __static_init_Bridge2ax_203() });
    &mut (*(cell as *const Bridge2ax_203_SyncCell<TemplateTypeClass> as *mut Bridge2ax_203_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2a_204_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2a_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2a_204_SyncCell<T> {}
unsafe impl<T> Send for Bridge2a_204_SyncCell<T> {}

unsafe fn __static_init_Bridge2a_204() -> Bridge2a_204_SyncCell<TemplateTypeClass> {
    Bridge2a_204_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2a_204: std::sync::OnceLock<Bridge2a_204_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2a_204_get() -> &'static TemplateTypeClass {
    &Bridge2a_204.get_or_init(|| unsafe { __static_init_Bridge2a_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2a_204_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2a_204.get_or_init(|| unsafe { __static_init_Bridge2a_204() });
    &mut (*(cell as *const Bridge2a_204_SyncCell<TemplateTypeClass> as *mut Bridge2a_204_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2b_205_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2b_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2b_205_SyncCell<T> {}
unsafe impl<T> Send for Bridge2b_205_SyncCell<T> {}

unsafe fn __static_init_Bridge2b_205() -> Bridge2b_205_SyncCell<TemplateTypeClass> {
    Bridge2b_205_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2b_205: std::sync::OnceLock<Bridge2b_205_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2b_205_get() -> &'static TemplateTypeClass {
    &Bridge2b_205.get_or_init(|| unsafe { __static_init_Bridge2b_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2b_205_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2b_205.get_or_init(|| unsafe { __static_init_Bridge2b_205() });
    &mut (*(cell as *const Bridge2b_205_SyncCell<TemplateTypeClass> as *mut Bridge2b_205_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2c_206_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2c_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2c_206_SyncCell<T> {}
unsafe impl<T> Send for Bridge2c_206_SyncCell<T> {}

unsafe fn __static_init_Bridge2c_206() -> Bridge2c_206_SyncCell<TemplateTypeClass> {
    Bridge2c_206_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2c_206: std::sync::OnceLock<Bridge2c_206_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2c_206_get() -> &'static TemplateTypeClass {
    &Bridge2c_206.get_or_init(|| unsafe { __static_init_Bridge2c_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2c_206_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2c_206.get_or_init(|| unsafe { __static_init_Bridge2c_206() });
    &mut (*(cell as *const Bridge2c_206_SyncCell<TemplateTypeClass> as *mut Bridge2c_206_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3a_207_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3a_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3a_207_SyncCell<T> {}
unsafe impl<T> Send for Bridge3a_207_SyncCell<T> {}

unsafe fn __static_init_Bridge3a_207() -> Bridge3a_207_SyncCell<TemplateTypeClass> {
    Bridge3a_207_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3a_207: std::sync::OnceLock<Bridge3a_207_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3a_207_get() -> &'static TemplateTypeClass {
    &Bridge3a_207.get_or_init(|| unsafe { __static_init_Bridge3a_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3a_207_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3a_207.get_or_init(|| unsafe { __static_init_Bridge3a_207() });
    &mut (*(cell as *const Bridge3a_207_SyncCell<TemplateTypeClass> as *mut Bridge3a_207_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3b_208_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3b_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3b_208_SyncCell<T> {}
unsafe impl<T> Send for Bridge3b_208_SyncCell<T> {}

unsafe fn __static_init_Bridge3b_208() -> Bridge3b_208_SyncCell<TemplateTypeClass> {
    Bridge3b_208_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3b_208: std::sync::OnceLock<Bridge3b_208_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3b_208_get() -> &'static TemplateTypeClass {
    &Bridge3b_208.get_or_init(|| unsafe { __static_init_Bridge3b_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3b_208_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3b_208.get_or_init(|| unsafe { __static_init_Bridge3b_208() });
    &mut (*(cell as *const Bridge3b_208_SyncCell<TemplateTypeClass> as *mut Bridge3b_208_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3c_209_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3c_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3c_209_SyncCell<T> {}
unsafe impl<T> Send for Bridge3c_209_SyncCell<T> {}

unsafe fn __static_init_Bridge3c_209() -> Bridge3c_209_SyncCell<TemplateTypeClass> {
    Bridge3c_209_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3c_209: std::sync::OnceLock<Bridge3c_209_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3c_209_get() -> &'static TemplateTypeClass {
    &Bridge3c_209.get_or_init(|| unsafe { __static_init_Bridge3c_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3c_209_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3c_209.get_or_init(|| unsafe { __static_init_Bridge3c_209() });
    &mut (*(cell as *const Bridge3c_209_SyncCell<TemplateTypeClass> as *mut Bridge3c_209_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3d_210_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3d_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3d_210_SyncCell<T> {}
unsafe impl<T> Send for Bridge3d_210_SyncCell<T> {}

unsafe fn __static_init_Bridge3d_210() -> Bridge3d_210_SyncCell<TemplateTypeClass> {
    Bridge3d_210_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3d_210: std::sync::OnceLock<Bridge3d_210_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3d_210_get() -> &'static TemplateTypeClass {
    &Bridge3d_210.get_or_init(|| unsafe { __static_init_Bridge3d_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3d_210_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3d_210.get_or_init(|| unsafe { __static_init_Bridge3d_210() });
    &mut (*(cell as *const Bridge3d_210_SyncCell<TemplateTypeClass> as *mut Bridge3d_210_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3e_211_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3e_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3e_211_SyncCell<T> {}
unsafe impl<T> Send for Bridge3e_211_SyncCell<T> {}

unsafe fn __static_init_Bridge3e_211() -> Bridge3e_211_SyncCell<TemplateTypeClass> {
    Bridge3e_211_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3e_211: std::sync::OnceLock<Bridge3e_211_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3e_211_get() -> &'static TemplateTypeClass {
    &Bridge3e_211.get_or_init(|| unsafe { __static_init_Bridge3e_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3e_211_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3e_211.get_or_init(|| unsafe { __static_init_Bridge3e_211() });
    &mut (*(cell as *const Bridge3e_211_SyncCell<TemplateTypeClass> as *mut Bridge3e_211_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3f_212_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3f_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3f_212_SyncCell<T> {}
unsafe impl<T> Send for Bridge3f_212_SyncCell<T> {}

unsafe fn __static_init_Bridge3f_212() -> Bridge3f_212_SyncCell<TemplateTypeClass> {
    Bridge3f_212_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3f_212: std::sync::OnceLock<Bridge3f_212_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3f_212_get() -> &'static TemplateTypeClass {
    &Bridge3f_212.get_or_init(|| unsafe { __static_init_Bridge3f_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3f_212_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3f_212.get_or_init(|| unsafe { __static_init_Bridge3f_212() });
    &mut (*(cell as *const Bridge3f_212_SyncCell<TemplateTypeClass> as *mut Bridge3f_212_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff01_213_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff01_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff01_213_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff01_213_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff01_213() -> ShoreCliff01_213_SyncCell<TemplateTypeClass> {
    ShoreCliff01_213_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff01_213: std::sync::OnceLock<ShoreCliff01_213_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff01_213_get() -> &'static TemplateTypeClass {
    &ShoreCliff01_213.get_or_init(|| unsafe { __static_init_ShoreCliff01_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff01_213_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff01_213.get_or_init(|| unsafe { __static_init_ShoreCliff01_213() });
    &mut (*(cell as *const ShoreCliff01_213_SyncCell<TemplateTypeClass> as *mut ShoreCliff01_213_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff02_214_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff02_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff02_214_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff02_214_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff02_214() -> ShoreCliff02_214_SyncCell<TemplateTypeClass> {
    ShoreCliff02_214_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff02_214: std::sync::OnceLock<ShoreCliff02_214_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff02_214_get() -> &'static TemplateTypeClass {
    &ShoreCliff02_214.get_or_init(|| unsafe { __static_init_ShoreCliff02_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff02_214_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff02_214.get_or_init(|| unsafe { __static_init_ShoreCliff02_214() });
    &mut (*(cell as *const ShoreCliff02_214_SyncCell<TemplateTypeClass> as *mut ShoreCliff02_214_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff03_215_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff03_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff03_215_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff03_215_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff03_215() -> ShoreCliff03_215_SyncCell<TemplateTypeClass> {
    ShoreCliff03_215_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff03_215: std::sync::OnceLock<ShoreCliff03_215_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff03_215_get() -> &'static TemplateTypeClass {
    &ShoreCliff03_215.get_or_init(|| unsafe { __static_init_ShoreCliff03_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff03_215_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff03_215.get_or_init(|| unsafe { __static_init_ShoreCliff03_215() });
    &mut (*(cell as *const ShoreCliff03_215_SyncCell<TemplateTypeClass> as *mut ShoreCliff03_215_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff04_216_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff04_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff04_216_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff04_216_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff04_216() -> ShoreCliff04_216_SyncCell<TemplateTypeClass> {
    ShoreCliff04_216_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff04_216: std::sync::OnceLock<ShoreCliff04_216_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff04_216_get() -> &'static TemplateTypeClass {
    &ShoreCliff04_216.get_or_init(|| unsafe { __static_init_ShoreCliff04_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff04_216_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff04_216.get_or_init(|| unsafe { __static_init_ShoreCliff04_216() });
    &mut (*(cell as *const ShoreCliff04_216_SyncCell<TemplateTypeClass> as *mut ShoreCliff04_216_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff05_217_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff05_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff05_217_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff05_217_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff05_217() -> ShoreCliff05_217_SyncCell<TemplateTypeClass> {
    ShoreCliff05_217_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff05_217: std::sync::OnceLock<ShoreCliff05_217_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff05_217_get() -> &'static TemplateTypeClass {
    &ShoreCliff05_217.get_or_init(|| unsafe { __static_init_ShoreCliff05_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff05_217_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff05_217.get_or_init(|| unsafe { __static_init_ShoreCliff05_217() });
    &mut (*(cell as *const ShoreCliff05_217_SyncCell<TemplateTypeClass> as *mut ShoreCliff05_217_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff06_218_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff06_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff06_218_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff06_218_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff06_218() -> ShoreCliff06_218_SyncCell<TemplateTypeClass> {
    ShoreCliff06_218_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff06_218: std::sync::OnceLock<ShoreCliff06_218_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff06_218_get() -> &'static TemplateTypeClass {
    &ShoreCliff06_218.get_or_init(|| unsafe { __static_init_ShoreCliff06_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff06_218_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff06_218.get_or_init(|| unsafe { __static_init_ShoreCliff06_218() });
    &mut (*(cell as *const ShoreCliff06_218_SyncCell<TemplateTypeClass> as *mut ShoreCliff06_218_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff07_219_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff07_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff07_219_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff07_219_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff07_219() -> ShoreCliff07_219_SyncCell<TemplateTypeClass> {
    ShoreCliff07_219_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff07_219: std::sync::OnceLock<ShoreCliff07_219_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff07_219_get() -> &'static TemplateTypeClass {
    &ShoreCliff07_219.get_or_init(|| unsafe { __static_init_ShoreCliff07_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff07_219_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff07_219.get_or_init(|| unsafe { __static_init_ShoreCliff07_219() });
    &mut (*(cell as *const ShoreCliff07_219_SyncCell<TemplateTypeClass> as *mut ShoreCliff07_219_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff08_220_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff08_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff08_220_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff08_220_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff08_220() -> ShoreCliff08_220_SyncCell<TemplateTypeClass> {
    ShoreCliff08_220_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff08_220: std::sync::OnceLock<ShoreCliff08_220_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff08_220_get() -> &'static TemplateTypeClass {
    &ShoreCliff08_220.get_or_init(|| unsafe { __static_init_ShoreCliff08_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff08_220_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff08_220.get_or_init(|| unsafe { __static_init_ShoreCliff08_220() });
    &mut (*(cell as *const ShoreCliff08_220_SyncCell<TemplateTypeClass> as *mut ShoreCliff08_220_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff09_221_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff09_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff09_221_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff09_221_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff09_221() -> ShoreCliff09_221_SyncCell<TemplateTypeClass> {
    ShoreCliff09_221_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff09_221: std::sync::OnceLock<ShoreCliff09_221_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff09_221_get() -> &'static TemplateTypeClass {
    &ShoreCliff09_221.get_or_init(|| unsafe { __static_init_ShoreCliff09_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff09_221_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff09_221.get_or_init(|| unsafe { __static_init_ShoreCliff09_221() });
    &mut (*(cell as *const ShoreCliff09_221_SyncCell<TemplateTypeClass> as *mut ShoreCliff09_221_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff10_222_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff10_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff10_222_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff10_222_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff10_222() -> ShoreCliff10_222_SyncCell<TemplateTypeClass> {
    ShoreCliff10_222_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff10_222: std::sync::OnceLock<ShoreCliff10_222_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff10_222_get() -> &'static TemplateTypeClass {
    &ShoreCliff10_222.get_or_init(|| unsafe { __static_init_ShoreCliff10_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff10_222_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff10_222.get_or_init(|| unsafe { __static_init_ShoreCliff10_222() });
    &mut (*(cell as *const ShoreCliff10_222_SyncCell<TemplateTypeClass> as *mut ShoreCliff10_222_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff11_223_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff11_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff11_223_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff11_223_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff11_223() -> ShoreCliff11_223_SyncCell<TemplateTypeClass> {
    ShoreCliff11_223_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff11_223: std::sync::OnceLock<ShoreCliff11_223_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff11_223_get() -> &'static TemplateTypeClass {
    &ShoreCliff11_223.get_or_init(|| unsafe { __static_init_ShoreCliff11_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff11_223_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff11_223.get_or_init(|| unsafe { __static_init_ShoreCliff11_223() });
    &mut (*(cell as *const ShoreCliff11_223_SyncCell<TemplateTypeClass> as *mut ShoreCliff11_223_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff12_224_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff12_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff12_224_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff12_224_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff12_224() -> ShoreCliff12_224_SyncCell<TemplateTypeClass> {
    ShoreCliff12_224_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff12_224: std::sync::OnceLock<ShoreCliff12_224_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff12_224_get() -> &'static TemplateTypeClass {
    &ShoreCliff12_224.get_or_init(|| unsafe { __static_init_ShoreCliff12_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff12_224_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff12_224.get_or_init(|| unsafe { __static_init_ShoreCliff12_224() });
    &mut (*(cell as *const ShoreCliff12_224_SyncCell<TemplateTypeClass> as *mut ShoreCliff12_224_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff13_225_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff13_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff13_225_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff13_225_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff13_225() -> ShoreCliff13_225_SyncCell<TemplateTypeClass> {
    ShoreCliff13_225_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff13_225: std::sync::OnceLock<ShoreCliff13_225_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff13_225_get() -> &'static TemplateTypeClass {
    &ShoreCliff13_225.get_or_init(|| unsafe { __static_init_ShoreCliff13_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff13_225_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff13_225.get_or_init(|| unsafe { __static_init_ShoreCliff13_225() });
    &mut (*(cell as *const ShoreCliff13_225_SyncCell<TemplateTypeClass> as *mut ShoreCliff13_225_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff14_226_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff14_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff14_226_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff14_226_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff14_226() -> ShoreCliff14_226_SyncCell<TemplateTypeClass> {
    ShoreCliff14_226_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff14_226: std::sync::OnceLock<ShoreCliff14_226_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff14_226_get() -> &'static TemplateTypeClass {
    &ShoreCliff14_226.get_or_init(|| unsafe { __static_init_ShoreCliff14_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff14_226_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff14_226.get_or_init(|| unsafe { __static_init_ShoreCliff14_226() });
    &mut (*(cell as *const ShoreCliff14_226_SyncCell<TemplateTypeClass> as *mut ShoreCliff14_226_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff15_227_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff15_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff15_227_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff15_227_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff15_227() -> ShoreCliff15_227_SyncCell<TemplateTypeClass> {
    ShoreCliff15_227_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff15_227: std::sync::OnceLock<ShoreCliff15_227_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff15_227_get() -> &'static TemplateTypeClass {
    &ShoreCliff15_227.get_or_init(|| unsafe { __static_init_ShoreCliff15_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff15_227_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff15_227.get_or_init(|| unsafe { __static_init_ShoreCliff15_227() });
    &mut (*(cell as *const ShoreCliff15_227_SyncCell<TemplateTypeClass> as *mut ShoreCliff15_227_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff16_228_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff16_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff16_228_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff16_228_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff16_228() -> ShoreCliff16_228_SyncCell<TemplateTypeClass> {
    ShoreCliff16_228_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff16_228: std::sync::OnceLock<ShoreCliff16_228_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff16_228_get() -> &'static TemplateTypeClass {
    &ShoreCliff16_228.get_or_init(|| unsafe { __static_init_ShoreCliff16_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff16_228_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff16_228.get_or_init(|| unsafe { __static_init_ShoreCliff16_228() });
    &mut (*(cell as *const ShoreCliff16_228_SyncCell<TemplateTypeClass> as *mut ShoreCliff16_228_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff17_229_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff17_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff17_229_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff17_229_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff17_229() -> ShoreCliff17_229_SyncCell<TemplateTypeClass> {
    ShoreCliff17_229_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff17_229: std::sync::OnceLock<ShoreCliff17_229_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff17_229_get() -> &'static TemplateTypeClass {
    &ShoreCliff17_229.get_or_init(|| unsafe { __static_init_ShoreCliff17_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff17_229_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff17_229.get_or_init(|| unsafe { __static_init_ShoreCliff17_229() });
    &mut (*(cell as *const ShoreCliff17_229_SyncCell<TemplateTypeClass> as *mut ShoreCliff17_229_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff18_230_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff18_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff18_230_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff18_230_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff18_230() -> ShoreCliff18_230_SyncCell<TemplateTypeClass> {
    ShoreCliff18_230_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff18_230: std::sync::OnceLock<ShoreCliff18_230_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff18_230_get() -> &'static TemplateTypeClass {
    &ShoreCliff18_230.get_or_init(|| unsafe { __static_init_ShoreCliff18_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff18_230_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff18_230.get_or_init(|| unsafe { __static_init_ShoreCliff18_230() });
    &mut (*(cell as *const ShoreCliff18_230_SyncCell<TemplateTypeClass> as *mut ShoreCliff18_230_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff19_231_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff19_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff19_231_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff19_231_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff19_231() -> ShoreCliff19_231_SyncCell<TemplateTypeClass> {
    ShoreCliff19_231_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff19_231: std::sync::OnceLock<ShoreCliff19_231_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff19_231_get() -> &'static TemplateTypeClass {
    &ShoreCliff19_231.get_or_init(|| unsafe { __static_init_ShoreCliff19_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff19_231_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff19_231.get_or_init(|| unsafe { __static_init_ShoreCliff19_231() });
    &mut (*(cell as *const ShoreCliff19_231_SyncCell<TemplateTypeClass> as *mut ShoreCliff19_231_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff20_232_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff20_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff20_232_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff20_232_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff20_232() -> ShoreCliff20_232_SyncCell<TemplateTypeClass> {
    ShoreCliff20_232_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff20_232: std::sync::OnceLock<ShoreCliff20_232_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff20_232_get() -> &'static TemplateTypeClass {
    &ShoreCliff20_232.get_or_init(|| unsafe { __static_init_ShoreCliff20_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff20_232_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff20_232.get_or_init(|| unsafe { __static_init_ShoreCliff20_232() });
    &mut (*(cell as *const ShoreCliff20_232_SyncCell<TemplateTypeClass> as *mut ShoreCliff20_232_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff21_233_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff21_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff21_233_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff21_233_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff21_233() -> ShoreCliff21_233_SyncCell<TemplateTypeClass> {
    ShoreCliff21_233_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff21_233: std::sync::OnceLock<ShoreCliff21_233_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff21_233_get() -> &'static TemplateTypeClass {
    &ShoreCliff21_233.get_or_init(|| unsafe { __static_init_ShoreCliff21_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff21_233_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff21_233.get_or_init(|| unsafe { __static_init_ShoreCliff21_233() });
    &mut (*(cell as *const ShoreCliff21_233_SyncCell<TemplateTypeClass> as *mut ShoreCliff21_233_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff22_234_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff22_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff22_234_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff22_234_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff22_234() -> ShoreCliff22_234_SyncCell<TemplateTypeClass> {
    ShoreCliff22_234_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff22_234: std::sync::OnceLock<ShoreCliff22_234_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff22_234_get() -> &'static TemplateTypeClass {
    &ShoreCliff22_234.get_or_init(|| unsafe { __static_init_ShoreCliff22_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff22_234_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff22_234.get_or_init(|| unsafe { __static_init_ShoreCliff22_234() });
    &mut (*(cell as *const ShoreCliff22_234_SyncCell<TemplateTypeClass> as *mut ShoreCliff22_234_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff23_235_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff23_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff23_235_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff23_235_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff23_235() -> ShoreCliff23_235_SyncCell<TemplateTypeClass> {
    ShoreCliff23_235_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff23_235: std::sync::OnceLock<ShoreCliff23_235_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff23_235_get() -> &'static TemplateTypeClass {
    &ShoreCliff23_235.get_or_init(|| unsafe { __static_init_ShoreCliff23_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff23_235_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff23_235.get_or_init(|| unsafe { __static_init_ShoreCliff23_235() });
    &mut (*(cell as *const ShoreCliff23_235_SyncCell<TemplateTypeClass> as *mut ShoreCliff23_235_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff24_236_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff24_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff24_236_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff24_236_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff24_236() -> ShoreCliff24_236_SyncCell<TemplateTypeClass> {
    ShoreCliff24_236_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff24_236: std::sync::OnceLock<ShoreCliff24_236_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff24_236_get() -> &'static TemplateTypeClass {
    &ShoreCliff24_236.get_or_init(|| unsafe { __static_init_ShoreCliff24_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff24_236_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff24_236.get_or_init(|| unsafe { __static_init_ShoreCliff24_236() });
    &mut (*(cell as *const ShoreCliff24_236_SyncCell<TemplateTypeClass> as *mut ShoreCliff24_236_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff25_237_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff25_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff25_237_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff25_237_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff25_237() -> ShoreCliff25_237_SyncCell<TemplateTypeClass> {
    ShoreCliff25_237_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff25_237: std::sync::OnceLock<ShoreCliff25_237_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff25_237_get() -> &'static TemplateTypeClass {
    &ShoreCliff25_237.get_or_init(|| unsafe { __static_init_ShoreCliff25_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff25_237_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff25_237.get_or_init(|| unsafe { __static_init_ShoreCliff25_237() });
    &mut (*(cell as *const ShoreCliff25_237_SyncCell<TemplateTypeClass> as *mut ShoreCliff25_237_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff26_238_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff26_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff26_238_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff26_238_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff26_238() -> ShoreCliff26_238_SyncCell<TemplateTypeClass> {
    ShoreCliff26_238_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff26_238: std::sync::OnceLock<ShoreCliff26_238_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff26_238_get() -> &'static TemplateTypeClass {
    &ShoreCliff26_238.get_or_init(|| unsafe { __static_init_ShoreCliff26_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff26_238_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff26_238.get_or_init(|| unsafe { __static_init_ShoreCliff26_238() });
    &mut (*(cell as *const ShoreCliff26_238_SyncCell<TemplateTypeClass> as *mut ShoreCliff26_238_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff27_239_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff27_239_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff27_239_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff27_239_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff27_239() -> ShoreCliff27_239_SyncCell<TemplateTypeClass> {
    ShoreCliff27_239_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff27_239: std::sync::OnceLock<ShoreCliff27_239_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff27_239_get() -> &'static TemplateTypeClass {
    &ShoreCliff27_239.get_or_init(|| unsafe { __static_init_ShoreCliff27_239() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff27_239_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff27_239.get_or_init(|| unsafe { __static_init_ShoreCliff27_239() });
    &mut (*(cell as *const ShoreCliff27_239_SyncCell<TemplateTypeClass> as *mut ShoreCliff27_239_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff28_240_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff28_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff28_240_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff28_240_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff28_240() -> ShoreCliff28_240_SyncCell<TemplateTypeClass> {
    ShoreCliff28_240_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff28_240: std::sync::OnceLock<ShoreCliff28_240_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff28_240_get() -> &'static TemplateTypeClass {
    &ShoreCliff28_240.get_or_init(|| unsafe { __static_init_ShoreCliff28_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff28_240_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff28_240.get_or_init(|| unsafe { __static_init_ShoreCliff28_240() });
    &mut (*(cell as *const ShoreCliff28_240_SyncCell<TemplateTypeClass> as *mut ShoreCliff28_240_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff29_241_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff29_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff29_241_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff29_241_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff29_241() -> ShoreCliff29_241_SyncCell<TemplateTypeClass> {
    ShoreCliff29_241_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff29_241: std::sync::OnceLock<ShoreCliff29_241_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff29_241_get() -> &'static TemplateTypeClass {
    &ShoreCliff29_241.get_or_init(|| unsafe { __static_init_ShoreCliff29_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff29_241_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff29_241.get_or_init(|| unsafe { __static_init_ShoreCliff29_241() });
    &mut (*(cell as *const ShoreCliff29_241_SyncCell<TemplateTypeClass> as *mut ShoreCliff29_241_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff30_242_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff30_242_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff30_242_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff30_242_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff30_242() -> ShoreCliff30_242_SyncCell<TemplateTypeClass> {
    ShoreCliff30_242_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff30_242: std::sync::OnceLock<ShoreCliff30_242_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff30_242_get() -> &'static TemplateTypeClass {
    &ShoreCliff30_242.get_or_init(|| unsafe { __static_init_ShoreCliff30_242() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff30_242_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff30_242.get_or_init(|| unsafe { __static_init_ShoreCliff30_242() });
    &mut (*(cell as *const ShoreCliff30_242_SyncCell<TemplateTypeClass> as *mut ShoreCliff30_242_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff31_243_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff31_243_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff31_243_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff31_243_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff31_243() -> ShoreCliff31_243_SyncCell<TemplateTypeClass> {
    ShoreCliff31_243_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff31_243: std::sync::OnceLock<ShoreCliff31_243_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff31_243_get() -> &'static TemplateTypeClass {
    &ShoreCliff31_243.get_or_init(|| unsafe { __static_init_ShoreCliff31_243() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff31_243_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff31_243.get_or_init(|| unsafe { __static_init_ShoreCliff31_243() });
    &mut (*(cell as *const ShoreCliff31_243_SyncCell<TemplateTypeClass> as *mut ShoreCliff31_243_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff32_244_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff32_244_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff32_244_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff32_244_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff32_244() -> ShoreCliff32_244_SyncCell<TemplateTypeClass> {
    ShoreCliff32_244_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff32_244: std::sync::OnceLock<ShoreCliff32_244_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff32_244_get() -> &'static TemplateTypeClass {
    &ShoreCliff32_244.get_or_init(|| unsafe { __static_init_ShoreCliff32_244() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff32_244_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff32_244.get_or_init(|| unsafe { __static_init_ShoreCliff32_244() });
    &mut (*(cell as *const ShoreCliff32_244_SyncCell<TemplateTypeClass> as *mut ShoreCliff32_244_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff33_245_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff33_245_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff33_245_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff33_245_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff33_245() -> ShoreCliff33_245_SyncCell<TemplateTypeClass> {
    ShoreCliff33_245_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff33_245: std::sync::OnceLock<ShoreCliff33_245_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff33_245_get() -> &'static TemplateTypeClass {
    &ShoreCliff33_245.get_or_init(|| unsafe { __static_init_ShoreCliff33_245() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff33_245_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff33_245.get_or_init(|| unsafe { __static_init_ShoreCliff33_245() });
    &mut (*(cell as *const ShoreCliff33_245_SyncCell<TemplateTypeClass> as *mut ShoreCliff33_245_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff34_246_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff34_246_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff34_246_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff34_246_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff34_246() -> ShoreCliff34_246_SyncCell<TemplateTypeClass> {
    ShoreCliff34_246_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff34_246: std::sync::OnceLock<ShoreCliff34_246_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff34_246_get() -> &'static TemplateTypeClass {
    &ShoreCliff34_246.get_or_init(|| unsafe { __static_init_ShoreCliff34_246() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff34_246_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff34_246.get_or_init(|| unsafe { __static_init_ShoreCliff34_246() });
    &mut (*(cell as *const ShoreCliff34_246_SyncCell<TemplateTypeClass> as *mut ShoreCliff34_246_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff35_247_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff35_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff35_247_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff35_247_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff35_247() -> ShoreCliff35_247_SyncCell<TemplateTypeClass> {
    ShoreCliff35_247_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff35_247: std::sync::OnceLock<ShoreCliff35_247_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff35_247_get() -> &'static TemplateTypeClass {
    &ShoreCliff35_247.get_or_init(|| unsafe { __static_init_ShoreCliff35_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff35_247_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff35_247.get_or_init(|| unsafe { __static_init_ShoreCliff35_247() });
    &mut (*(cell as *const ShoreCliff35_247_SyncCell<TemplateTypeClass> as *mut ShoreCliff35_247_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff36_248_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff36_248_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff36_248_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff36_248_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff36_248() -> ShoreCliff36_248_SyncCell<TemplateTypeClass> {
    ShoreCliff36_248_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff36_248: std::sync::OnceLock<ShoreCliff36_248_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff36_248_get() -> &'static TemplateTypeClass {
    &ShoreCliff36_248.get_or_init(|| unsafe { __static_init_ShoreCliff36_248() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff36_248_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff36_248.get_or_init(|| unsafe { __static_init_ShoreCliff36_248() });
    &mut (*(cell as *const ShoreCliff36_248_SyncCell<TemplateTypeClass> as *mut ShoreCliff36_248_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff37_249_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff37_249_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff37_249_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff37_249_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff37_249() -> ShoreCliff37_249_SyncCell<TemplateTypeClass> {
    ShoreCliff37_249_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff37_249: std::sync::OnceLock<ShoreCliff37_249_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff37_249_get() -> &'static TemplateTypeClass {
    &ShoreCliff37_249.get_or_init(|| unsafe { __static_init_ShoreCliff37_249() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff37_249_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff37_249.get_or_init(|| unsafe { __static_init_ShoreCliff37_249() });
    &mut (*(cell as *const ShoreCliff37_249_SyncCell<TemplateTypeClass> as *mut ShoreCliff37_249_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShoreCliff38_250_SyncCell<T>(T);
impl<T> std::ops::Deref for ShoreCliff38_250_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShoreCliff38_250_SyncCell<T> {}
unsafe impl<T> Send for ShoreCliff38_250_SyncCell<T> {}

unsafe fn __static_init_ShoreCliff38_250() -> ShoreCliff38_250_SyncCell<TemplateTypeClass> {
    ShoreCliff38_250_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ShoreCliff38_250: std::sync::OnceLock<ShoreCliff38_250_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff38_250_get() -> &'static TemplateTypeClass {
    &ShoreCliff38_250.get_or_init(|| unsafe { __static_init_ShoreCliff38_250() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShoreCliff38_250_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ShoreCliff38_250.get_or_init(|| unsafe { __static_init_ShoreCliff38_250() });
    &mut (*(cell as *const ShoreCliff38_250_SyncCell<TemplateTypeClass> as *mut ShoreCliff38_250_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough01_251_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough01_251_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough01_251_SyncCell<T> {}
unsafe impl<T> Send for Rough01_251_SyncCell<T> {}

unsafe fn __static_init_Rough01_251() -> Rough01_251_SyncCell<TemplateTypeClass> {
    Rough01_251_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough01_251: std::sync::OnceLock<Rough01_251_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough01_251_get() -> &'static TemplateTypeClass {
    &Rough01_251.get_or_init(|| unsafe { __static_init_Rough01_251() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough01_251_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough01_251.get_or_init(|| unsafe { __static_init_Rough01_251() });
    &mut (*(cell as *const Rough01_251_SyncCell<TemplateTypeClass> as *mut Rough01_251_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough02_252_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough02_252_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough02_252_SyncCell<T> {}
unsafe impl<T> Send for Rough02_252_SyncCell<T> {}

unsafe fn __static_init_Rough02_252() -> Rough02_252_SyncCell<TemplateTypeClass> {
    Rough02_252_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough02_252: std::sync::OnceLock<Rough02_252_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough02_252_get() -> &'static TemplateTypeClass {
    &Rough02_252.get_or_init(|| unsafe { __static_init_Rough02_252() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough02_252_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough02_252.get_or_init(|| unsafe { __static_init_Rough02_252() });
    &mut (*(cell as *const Rough02_252_SyncCell<TemplateTypeClass> as *mut Rough02_252_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough03_253_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough03_253_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough03_253_SyncCell<T> {}
unsafe impl<T> Send for Rough03_253_SyncCell<T> {}

unsafe fn __static_init_Rough03_253() -> Rough03_253_SyncCell<TemplateTypeClass> {
    Rough03_253_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough03_253: std::sync::OnceLock<Rough03_253_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough03_253_get() -> &'static TemplateTypeClass {
    &Rough03_253.get_or_init(|| unsafe { __static_init_Rough03_253() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough03_253_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough03_253.get_or_init(|| unsafe { __static_init_Rough03_253() });
    &mut (*(cell as *const Rough03_253_SyncCell<TemplateTypeClass> as *mut Rough03_253_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough04_254_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough04_254_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough04_254_SyncCell<T> {}
unsafe impl<T> Send for Rough04_254_SyncCell<T> {}

unsafe fn __static_init_Rough04_254() -> Rough04_254_SyncCell<TemplateTypeClass> {
    Rough04_254_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough04_254: std::sync::OnceLock<Rough04_254_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough04_254_get() -> &'static TemplateTypeClass {
    &Rough04_254.get_or_init(|| unsafe { __static_init_Rough04_254() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough04_254_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough04_254.get_or_init(|| unsafe { __static_init_Rough04_254() });
    &mut (*(cell as *const Rough04_254_SyncCell<TemplateTypeClass> as *mut Rough04_254_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough05_255_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough05_255_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough05_255_SyncCell<T> {}
unsafe impl<T> Send for Rough05_255_SyncCell<T> {}

unsafe fn __static_init_Rough05_255() -> Rough05_255_SyncCell<TemplateTypeClass> {
    Rough05_255_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough05_255: std::sync::OnceLock<Rough05_255_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough05_255_get() -> &'static TemplateTypeClass {
    &Rough05_255.get_or_init(|| unsafe { __static_init_Rough05_255() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough05_255_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough05_255.get_or_init(|| unsafe { __static_init_Rough05_255() });
    &mut (*(cell as *const Rough05_255_SyncCell<TemplateTypeClass> as *mut Rough05_255_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough06_256_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough06_256_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough06_256_SyncCell<T> {}
unsafe impl<T> Send for Rough06_256_SyncCell<T> {}

unsafe fn __static_init_Rough06_256() -> Rough06_256_SyncCell<TemplateTypeClass> {
    Rough06_256_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough06_256: std::sync::OnceLock<Rough06_256_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough06_256_get() -> &'static TemplateTypeClass {
    &Rough06_256.get_or_init(|| unsafe { __static_init_Rough06_256() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough06_256_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough06_256.get_or_init(|| unsafe { __static_init_Rough06_256() });
    &mut (*(cell as *const Rough06_256_SyncCell<TemplateTypeClass> as *mut Rough06_256_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough07_257_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough07_257_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough07_257_SyncCell<T> {}
unsafe impl<T> Send for Rough07_257_SyncCell<T> {}

unsafe fn __static_init_Rough07_257() -> Rough07_257_SyncCell<TemplateTypeClass> {
    Rough07_257_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough07_257: std::sync::OnceLock<Rough07_257_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough07_257_get() -> &'static TemplateTypeClass {
    &Rough07_257.get_or_init(|| unsafe { __static_init_Rough07_257() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough07_257_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough07_257.get_or_init(|| unsafe { __static_init_Rough07_257() });
    &mut (*(cell as *const Rough07_257_SyncCell<TemplateTypeClass> as *mut Rough07_257_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough08_258_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough08_258_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough08_258_SyncCell<T> {}
unsafe impl<T> Send for Rough08_258_SyncCell<T> {}

unsafe fn __static_init_Rough08_258() -> Rough08_258_SyncCell<TemplateTypeClass> {
    Rough08_258_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough08_258: std::sync::OnceLock<Rough08_258_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough08_258_get() -> &'static TemplateTypeClass {
    &Rough08_258.get_or_init(|| unsafe { __static_init_Rough08_258() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough08_258_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough08_258.get_or_init(|| unsafe { __static_init_Rough08_258() });
    &mut (*(cell as *const Rough08_258_SyncCell<TemplateTypeClass> as *mut Rough08_258_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough09_259_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough09_259_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough09_259_SyncCell<T> {}
unsafe impl<T> Send for Rough09_259_SyncCell<T> {}

unsafe fn __static_init_Rough09_259() -> Rough09_259_SyncCell<TemplateTypeClass> {
    Rough09_259_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough09_259: std::sync::OnceLock<Rough09_259_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough09_259_get() -> &'static TemplateTypeClass {
    &Rough09_259.get_or_init(|| unsafe { __static_init_Rough09_259() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough09_259_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough09_259.get_or_init(|| unsafe { __static_init_Rough09_259() });
    &mut (*(cell as *const Rough09_259_SyncCell<TemplateTypeClass> as *mut Rough09_259_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough10_260_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough10_260_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough10_260_SyncCell<T> {}
unsafe impl<T> Send for Rough10_260_SyncCell<T> {}

unsafe fn __static_init_Rough10_260() -> Rough10_260_SyncCell<TemplateTypeClass> {
    Rough10_260_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough10_260: std::sync::OnceLock<Rough10_260_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough10_260_get() -> &'static TemplateTypeClass {
    &Rough10_260.get_or_init(|| unsafe { __static_init_Rough10_260() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough10_260_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough10_260.get_or_init(|| unsafe { __static_init_Rough10_260() });
    &mut (*(cell as *const Rough10_260_SyncCell<TemplateTypeClass> as *mut Rough10_260_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rough11_261_SyncCell<T>(T);
impl<T> std::ops::Deref for Rough11_261_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rough11_261_SyncCell<T> {}
unsafe impl<T> Send for Rough11_261_SyncCell<T> {}

unsafe fn __static_init_Rough11_261() -> Rough11_261_SyncCell<TemplateTypeClass> {
    Rough11_261_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Rough11_261: std::sync::OnceLock<Rough11_261_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rough11_261_get() -> &'static TemplateTypeClass {
    &Rough11_261.get_or_init(|| unsafe { __static_init_Rough11_261() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rough11_261_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Rough11_261.get_or_init(|| unsafe { __static_init_Rough11_261() });
    &mut (*(cell as *const Rough11_261_SyncCell<TemplateTypeClass> as *mut Rough11_261_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RiverCliff01_262_SyncCell<T>(T);
impl<T> std::ops::Deref for RiverCliff01_262_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RiverCliff01_262_SyncCell<T> {}
unsafe impl<T> Send for RiverCliff01_262_SyncCell<T> {}

unsafe fn __static_init_RiverCliff01_262() -> RiverCliff01_262_SyncCell<TemplateTypeClass> {
    RiverCliff01_262_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static RiverCliff01_262: std::sync::OnceLock<RiverCliff01_262_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff01_262_get() -> &'static TemplateTypeClass {
    &RiverCliff01_262.get_or_init(|| unsafe { __static_init_RiverCliff01_262() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff01_262_get_mut() -> &'static mut TemplateTypeClass {
    let cell = RiverCliff01_262.get_or_init(|| unsafe { __static_init_RiverCliff01_262() });
    &mut (*(cell as *const RiverCliff01_262_SyncCell<TemplateTypeClass> as *mut RiverCliff01_262_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RiverCliff02_263_SyncCell<T>(T);
impl<T> std::ops::Deref for RiverCliff02_263_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RiverCliff02_263_SyncCell<T> {}
unsafe impl<T> Send for RiverCliff02_263_SyncCell<T> {}

unsafe fn __static_init_RiverCliff02_263() -> RiverCliff02_263_SyncCell<TemplateTypeClass> {
    RiverCliff02_263_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static RiverCliff02_263: std::sync::OnceLock<RiverCliff02_263_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff02_263_get() -> &'static TemplateTypeClass {
    &RiverCliff02_263.get_or_init(|| unsafe { __static_init_RiverCliff02_263() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff02_263_get_mut() -> &'static mut TemplateTypeClass {
    let cell = RiverCliff02_263.get_or_init(|| unsafe { __static_init_RiverCliff02_263() });
    &mut (*(cell as *const RiverCliff02_263_SyncCell<TemplateTypeClass> as *mut RiverCliff02_263_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RiverCliff03_264_SyncCell<T>(T);
impl<T> std::ops::Deref for RiverCliff03_264_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RiverCliff03_264_SyncCell<T> {}
unsafe impl<T> Send for RiverCliff03_264_SyncCell<T> {}

unsafe fn __static_init_RiverCliff03_264() -> RiverCliff03_264_SyncCell<TemplateTypeClass> {
    RiverCliff03_264_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static RiverCliff03_264: std::sync::OnceLock<RiverCliff03_264_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff03_264_get() -> &'static TemplateTypeClass {
    &RiverCliff03_264.get_or_init(|| unsafe { __static_init_RiverCliff03_264() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff03_264_get_mut() -> &'static mut TemplateTypeClass {
    let cell = RiverCliff03_264.get_or_init(|| unsafe { __static_init_RiverCliff03_264() });
    &mut (*(cell as *const RiverCliff03_264_SyncCell<TemplateTypeClass> as *mut RiverCliff03_264_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RiverCliff04_265_SyncCell<T>(T);
impl<T> std::ops::Deref for RiverCliff04_265_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RiverCliff04_265_SyncCell<T> {}
unsafe impl<T> Send for RiverCliff04_265_SyncCell<T> {}

unsafe fn __static_init_RiverCliff04_265() -> RiverCliff04_265_SyncCell<TemplateTypeClass> {
    RiverCliff04_265_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static RiverCliff04_265: std::sync::OnceLock<RiverCliff04_265_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff04_265_get() -> &'static TemplateTypeClass {
    &RiverCliff04_265.get_or_init(|| unsafe { __static_init_RiverCliff04_265() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RiverCliff04_265_get_mut() -> &'static mut TemplateTypeClass {
    let cell = RiverCliff04_265.get_or_init(|| unsafe { __static_init_RiverCliff04_265() });
    &mut (*(cell as *const RiverCliff04_265_SyncCell<TemplateTypeClass> as *mut RiverCliff04_265_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F01_266_SyncCell<T>(T);
impl<T> std::ops::Deref for F01_266_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F01_266_SyncCell<T> {}
unsafe impl<T> Send for F01_266_SyncCell<T> {}

unsafe fn __static_init_F01_266() -> F01_266_SyncCell<TemplateTypeClass> {
    F01_266_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F01_266: std::sync::OnceLock<F01_266_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F01_266_get() -> &'static TemplateTypeClass {
    &F01_266.get_or_init(|| unsafe { __static_init_F01_266() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F01_266_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F01_266.get_or_init(|| unsafe { __static_init_F01_266() });
    &mut (*(cell as *const F01_266_SyncCell<TemplateTypeClass> as *mut F01_266_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F02_267_SyncCell<T>(T);
impl<T> std::ops::Deref for F02_267_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F02_267_SyncCell<T> {}
unsafe impl<T> Send for F02_267_SyncCell<T> {}

unsafe fn __static_init_F02_267() -> F02_267_SyncCell<TemplateTypeClass> {
    F02_267_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F02_267: std::sync::OnceLock<F02_267_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F02_267_get() -> &'static TemplateTypeClass {
    &F02_267.get_or_init(|| unsafe { __static_init_F02_267() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F02_267_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F02_267.get_or_init(|| unsafe { __static_init_F02_267() });
    &mut (*(cell as *const F02_267_SyncCell<TemplateTypeClass> as *mut F02_267_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F03_268_SyncCell<T>(T);
impl<T> std::ops::Deref for F03_268_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F03_268_SyncCell<T> {}
unsafe impl<T> Send for F03_268_SyncCell<T> {}

unsafe fn __static_init_F03_268() -> F03_268_SyncCell<TemplateTypeClass> {
    F03_268_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F03_268: std::sync::OnceLock<F03_268_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F03_268_get() -> &'static TemplateTypeClass {
    &F03_268.get_or_init(|| unsafe { __static_init_F03_268() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F03_268_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F03_268.get_or_init(|| unsafe { __static_init_F03_268() });
    &mut (*(cell as *const F03_268_SyncCell<TemplateTypeClass> as *mut F03_268_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F04_269_SyncCell<T>(T);
impl<T> std::ops::Deref for F04_269_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F04_269_SyncCell<T> {}
unsafe impl<T> Send for F04_269_SyncCell<T> {}

unsafe fn __static_init_F04_269() -> F04_269_SyncCell<TemplateTypeClass> {
    F04_269_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F04_269: std::sync::OnceLock<F04_269_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F04_269_get() -> &'static TemplateTypeClass {
    &F04_269.get_or_init(|| unsafe { __static_init_F04_269() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F04_269_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F04_269.get_or_init(|| unsafe { __static_init_F04_269() });
    &mut (*(cell as *const F04_269_SyncCell<TemplateTypeClass> as *mut F04_269_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F05_270_SyncCell<T>(T);
impl<T> std::ops::Deref for F05_270_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F05_270_SyncCell<T> {}
unsafe impl<T> Send for F05_270_SyncCell<T> {}

unsafe fn __static_init_F05_270() -> F05_270_SyncCell<TemplateTypeClass> {
    F05_270_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F05_270: std::sync::OnceLock<F05_270_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F05_270_get() -> &'static TemplateTypeClass {
    &F05_270.get_or_init(|| unsafe { __static_init_F05_270() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F05_270_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F05_270.get_or_init(|| unsafe { __static_init_F05_270() });
    &mut (*(cell as *const F05_270_SyncCell<TemplateTypeClass> as *mut F05_270_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct F06_271_SyncCell<T>(T);
impl<T> std::ops::Deref for F06_271_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for F06_271_SyncCell<T> {}
unsafe impl<T> Send for F06_271_SyncCell<T> {}

unsafe fn __static_init_F06_271() -> F06_271_SyncCell<TemplateTypeClass> {
    F06_271_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static F06_271: std::sync::OnceLock<F06_271_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn F06_271_get() -> &'static TemplateTypeClass {
    &F06_271.get_or_init(|| unsafe { __static_init_F06_271() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn F06_271_get_mut() -> &'static mut TemplateTypeClass {
    let cell = F06_271.get_or_init(|| unsafe { __static_init_F06_271() });
    &mut (*(cell as *const F06_271_SyncCell<TemplateTypeClass> as *mut F06_271_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0001_272_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0001_272_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0001_272_SyncCell<T> {}
unsafe impl<T> Send for ARRO0001_272_SyncCell<T> {}

unsafe fn __static_init_ARRO0001_272() -> ARRO0001_272_SyncCell<TemplateTypeClass> {
    ARRO0001_272_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0001_272: std::sync::OnceLock<ARRO0001_272_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0001_272_get() -> &'static TemplateTypeClass {
    &ARRO0001_272.get_or_init(|| unsafe { __static_init_ARRO0001_272() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0001_272_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0001_272.get_or_init(|| unsafe { __static_init_ARRO0001_272() });
    &mut (*(cell as *const ARRO0001_272_SyncCell<TemplateTypeClass> as *mut ARRO0001_272_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0002_273_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0002_273_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0002_273_SyncCell<T> {}
unsafe impl<T> Send for ARRO0002_273_SyncCell<T> {}

unsafe fn __static_init_ARRO0002_273() -> ARRO0002_273_SyncCell<TemplateTypeClass> {
    ARRO0002_273_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0002_273: std::sync::OnceLock<ARRO0002_273_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0002_273_get() -> &'static TemplateTypeClass {
    &ARRO0002_273.get_or_init(|| unsafe { __static_init_ARRO0002_273() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0002_273_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0002_273.get_or_init(|| unsafe { __static_init_ARRO0002_273() });
    &mut (*(cell as *const ARRO0002_273_SyncCell<TemplateTypeClass> as *mut ARRO0002_273_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0003_274_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0003_274_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0003_274_SyncCell<T> {}
unsafe impl<T> Send for ARRO0003_274_SyncCell<T> {}

unsafe fn __static_init_ARRO0003_274() -> ARRO0003_274_SyncCell<TemplateTypeClass> {
    ARRO0003_274_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0003_274: std::sync::OnceLock<ARRO0003_274_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0003_274_get() -> &'static TemplateTypeClass {
    &ARRO0003_274.get_or_init(|| unsafe { __static_init_ARRO0003_274() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0003_274_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0003_274.get_or_init(|| unsafe { __static_init_ARRO0003_274() });
    &mut (*(cell as *const ARRO0003_274_SyncCell<TemplateTypeClass> as *mut ARRO0003_274_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0004_275_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0004_275_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0004_275_SyncCell<T> {}
unsafe impl<T> Send for ARRO0004_275_SyncCell<T> {}

unsafe fn __static_init_ARRO0004_275() -> ARRO0004_275_SyncCell<TemplateTypeClass> {
    ARRO0004_275_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0004_275: std::sync::OnceLock<ARRO0004_275_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0004_275_get() -> &'static TemplateTypeClass {
    &ARRO0004_275.get_or_init(|| unsafe { __static_init_ARRO0004_275() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0004_275_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0004_275.get_or_init(|| unsafe { __static_init_ARRO0004_275() });
    &mut (*(cell as *const ARRO0004_275_SyncCell<TemplateTypeClass> as *mut ARRO0004_275_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0005_276_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0005_276_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0005_276_SyncCell<T> {}
unsafe impl<T> Send for ARRO0005_276_SyncCell<T> {}

unsafe fn __static_init_ARRO0005_276() -> ARRO0005_276_SyncCell<TemplateTypeClass> {
    ARRO0005_276_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0005_276: std::sync::OnceLock<ARRO0005_276_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0005_276_get() -> &'static TemplateTypeClass {
    &ARRO0005_276.get_or_init(|| unsafe { __static_init_ARRO0005_276() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0005_276_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0005_276.get_or_init(|| unsafe { __static_init_ARRO0005_276() });
    &mut (*(cell as *const ARRO0005_276_SyncCell<TemplateTypeClass> as *mut ARRO0005_276_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0006_277_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0006_277_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0006_277_SyncCell<T> {}
unsafe impl<T> Send for ARRO0006_277_SyncCell<T> {}

unsafe fn __static_init_ARRO0006_277() -> ARRO0006_277_SyncCell<TemplateTypeClass> {
    ARRO0006_277_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0006_277: std::sync::OnceLock<ARRO0006_277_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0006_277_get() -> &'static TemplateTypeClass {
    &ARRO0006_277.get_or_init(|| unsafe { __static_init_ARRO0006_277() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0006_277_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0006_277.get_or_init(|| unsafe { __static_init_ARRO0006_277() });
    &mut (*(cell as *const ARRO0006_277_SyncCell<TemplateTypeClass> as *mut ARRO0006_277_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0007_278_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0007_278_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0007_278_SyncCell<T> {}
unsafe impl<T> Send for ARRO0007_278_SyncCell<T> {}

unsafe fn __static_init_ARRO0007_278() -> ARRO0007_278_SyncCell<TemplateTypeClass> {
    ARRO0007_278_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0007_278: std::sync::OnceLock<ARRO0007_278_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0007_278_get() -> &'static TemplateTypeClass {
    &ARRO0007_278.get_or_init(|| unsafe { __static_init_ARRO0007_278() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0007_278_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0007_278.get_or_init(|| unsafe { __static_init_ARRO0007_278() });
    &mut (*(cell as *const ARRO0007_278_SyncCell<TemplateTypeClass> as *mut ARRO0007_278_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0008_279_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0008_279_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0008_279_SyncCell<T> {}
unsafe impl<T> Send for ARRO0008_279_SyncCell<T> {}

unsafe fn __static_init_ARRO0008_279() -> ARRO0008_279_SyncCell<TemplateTypeClass> {
    ARRO0008_279_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0008_279: std::sync::OnceLock<ARRO0008_279_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0008_279_get() -> &'static TemplateTypeClass {
    &ARRO0008_279.get_or_init(|| unsafe { __static_init_ARRO0008_279() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0008_279_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0008_279.get_or_init(|| unsafe { __static_init_ARRO0008_279() });
    &mut (*(cell as *const ARRO0008_279_SyncCell<TemplateTypeClass> as *mut ARRO0008_279_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0009_280_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0009_280_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0009_280_SyncCell<T> {}
unsafe impl<T> Send for ARRO0009_280_SyncCell<T> {}

unsafe fn __static_init_ARRO0009_280() -> ARRO0009_280_SyncCell<TemplateTypeClass> {
    ARRO0009_280_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0009_280: std::sync::OnceLock<ARRO0009_280_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0009_280_get() -> &'static TemplateTypeClass {
    &ARRO0009_280.get_or_init(|| unsafe { __static_init_ARRO0009_280() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0009_280_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0009_280.get_or_init(|| unsafe { __static_init_ARRO0009_280() });
    &mut (*(cell as *const ARRO0009_280_SyncCell<TemplateTypeClass> as *mut ARRO0009_280_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0010_281_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0010_281_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0010_281_SyncCell<T> {}
unsafe impl<T> Send for ARRO0010_281_SyncCell<T> {}

unsafe fn __static_init_ARRO0010_281() -> ARRO0010_281_SyncCell<TemplateTypeClass> {
    ARRO0010_281_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0010_281: std::sync::OnceLock<ARRO0010_281_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0010_281_get() -> &'static TemplateTypeClass {
    &ARRO0010_281.get_or_init(|| unsafe { __static_init_ARRO0010_281() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0010_281_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0010_281.get_or_init(|| unsafe { __static_init_ARRO0010_281() });
    &mut (*(cell as *const ARRO0010_281_SyncCell<TemplateTypeClass> as *mut ARRO0010_281_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0011_282_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0011_282_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0011_282_SyncCell<T> {}
unsafe impl<T> Send for ARRO0011_282_SyncCell<T> {}

unsafe fn __static_init_ARRO0011_282() -> ARRO0011_282_SyncCell<TemplateTypeClass> {
    ARRO0011_282_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0011_282: std::sync::OnceLock<ARRO0011_282_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0011_282_get() -> &'static TemplateTypeClass {
    &ARRO0011_282.get_or_init(|| unsafe { __static_init_ARRO0011_282() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0011_282_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0011_282.get_or_init(|| unsafe { __static_init_ARRO0011_282() });
    &mut (*(cell as *const ARRO0011_282_SyncCell<TemplateTypeClass> as *mut ARRO0011_282_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0012_283_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0012_283_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0012_283_SyncCell<T> {}
unsafe impl<T> Send for ARRO0012_283_SyncCell<T> {}

unsafe fn __static_init_ARRO0012_283() -> ARRO0012_283_SyncCell<TemplateTypeClass> {
    ARRO0012_283_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0012".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0012_283: std::sync::OnceLock<ARRO0012_283_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0012_283_get() -> &'static TemplateTypeClass {
    &ARRO0012_283.get_or_init(|| unsafe { __static_init_ARRO0012_283() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0012_283_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0012_283.get_or_init(|| unsafe { __static_init_ARRO0012_283() });
    &mut (*(cell as *const ARRO0012_283_SyncCell<TemplateTypeClass> as *mut ARRO0012_283_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0013_284_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0013_284_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0013_284_SyncCell<T> {}
unsafe impl<T> Send for ARRO0013_284_SyncCell<T> {}

unsafe fn __static_init_ARRO0013_284() -> ARRO0013_284_SyncCell<TemplateTypeClass> {
    ARRO0013_284_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0013".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0013_284: std::sync::OnceLock<ARRO0013_284_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0013_284_get() -> &'static TemplateTypeClass {
    &ARRO0013_284.get_or_init(|| unsafe { __static_init_ARRO0013_284() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0013_284_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0013_284.get_or_init(|| unsafe { __static_init_ARRO0013_284() });
    &mut (*(cell as *const ARRO0013_284_SyncCell<TemplateTypeClass> as *mut ARRO0013_284_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0014_285_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0014_285_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0014_285_SyncCell<T> {}
unsafe impl<T> Send for ARRO0014_285_SyncCell<T> {}

unsafe fn __static_init_ARRO0014_285() -> ARRO0014_285_SyncCell<TemplateTypeClass> {
    ARRO0014_285_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0014".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0014_285: std::sync::OnceLock<ARRO0014_285_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0014_285_get() -> &'static TemplateTypeClass {
    &ARRO0014_285.get_or_init(|| unsafe { __static_init_ARRO0014_285() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0014_285_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0014_285.get_or_init(|| unsafe { __static_init_ARRO0014_285() });
    &mut (*(cell as *const ARRO0014_285_SyncCell<TemplateTypeClass> as *mut ARRO0014_285_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARRO0015_286_SyncCell<T>(T);
impl<T> std::ops::Deref for ARRO0015_286_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARRO0015_286_SyncCell<T> {}
unsafe impl<T> Send for ARRO0015_286_SyncCell<T> {}

unsafe fn __static_init_ARRO0015_286() -> ARRO0015_286_SyncCell<TemplateTypeClass> {
    ARRO0015_286_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ARRO0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"ARRO0015".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ARRO0015_286: std::sync::OnceLock<ARRO0015_286_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARRO0015_286_get() -> &'static TemplateTypeClass {
    &ARRO0015_286.get_or_init(|| unsafe { __static_init_ARRO0015_286() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARRO0015_286_get_mut() -> &'static mut TemplateTypeClass {
    let cell = ARRO0015_286.get_or_init(|| unsafe { __static_init_ARRO0015_286() });
    &mut (*(cell as *const ARRO0015_286_SyncCell<TemplateTypeClass> as *mut ARRO0015_286_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0001_287_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0001_287_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0001_287_SyncCell<T> {}
unsafe impl<T> Send for FLOR0001_287_SyncCell<T> {}

unsafe fn __static_init_FLOR0001_287() -> FLOR0001_287_SyncCell<TemplateTypeClass> {
    FLOR0001_287_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0001_287: std::sync::OnceLock<FLOR0001_287_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0001_287_get() -> &'static TemplateTypeClass {
    &FLOR0001_287.get_or_init(|| unsafe { __static_init_FLOR0001_287() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0001_287_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0001_287.get_or_init(|| unsafe { __static_init_FLOR0001_287() });
    &mut (*(cell as *const FLOR0001_287_SyncCell<TemplateTypeClass> as *mut FLOR0001_287_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0002_288_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0002_288_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0002_288_SyncCell<T> {}
unsafe impl<T> Send for FLOR0002_288_SyncCell<T> {}

unsafe fn __static_init_FLOR0002_288() -> FLOR0002_288_SyncCell<TemplateTypeClass> {
    FLOR0002_288_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0002_288: std::sync::OnceLock<FLOR0002_288_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0002_288_get() -> &'static TemplateTypeClass {
    &FLOR0002_288.get_or_init(|| unsafe { __static_init_FLOR0002_288() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0002_288_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0002_288.get_or_init(|| unsafe { __static_init_FLOR0002_288() });
    &mut (*(cell as *const FLOR0002_288_SyncCell<TemplateTypeClass> as *mut FLOR0002_288_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0003_289_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0003_289_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0003_289_SyncCell<T> {}
unsafe impl<T> Send for FLOR0003_289_SyncCell<T> {}

unsafe fn __static_init_FLOR0003_289() -> FLOR0003_289_SyncCell<TemplateTypeClass> {
    FLOR0003_289_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0003_289: std::sync::OnceLock<FLOR0003_289_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0003_289_get() -> &'static TemplateTypeClass {
    &FLOR0003_289.get_or_init(|| unsafe { __static_init_FLOR0003_289() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0003_289_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0003_289.get_or_init(|| unsafe { __static_init_FLOR0003_289() });
    &mut (*(cell as *const FLOR0003_289_SyncCell<TemplateTypeClass> as *mut FLOR0003_289_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0004_290_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0004_290_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0004_290_SyncCell<T> {}
unsafe impl<T> Send for FLOR0004_290_SyncCell<T> {}

unsafe fn __static_init_FLOR0004_290() -> FLOR0004_290_SyncCell<TemplateTypeClass> {
    FLOR0004_290_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0004_290: std::sync::OnceLock<FLOR0004_290_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0004_290_get() -> &'static TemplateTypeClass {
    &FLOR0004_290.get_or_init(|| unsafe { __static_init_FLOR0004_290() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0004_290_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0004_290.get_or_init(|| unsafe { __static_init_FLOR0004_290() });
    &mut (*(cell as *const FLOR0004_290_SyncCell<TemplateTypeClass> as *mut FLOR0004_290_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0005_291_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0005_291_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0005_291_SyncCell<T> {}
unsafe impl<T> Send for FLOR0005_291_SyncCell<T> {}

unsafe fn __static_init_FLOR0005_291() -> FLOR0005_291_SyncCell<TemplateTypeClass> {
    FLOR0005_291_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0005_291: std::sync::OnceLock<FLOR0005_291_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0005_291_get() -> &'static TemplateTypeClass {
    &FLOR0005_291.get_or_init(|| unsafe { __static_init_FLOR0005_291() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0005_291_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0005_291.get_or_init(|| unsafe { __static_init_FLOR0005_291() });
    &mut (*(cell as *const FLOR0005_291_SyncCell<TemplateTypeClass> as *mut FLOR0005_291_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0006_292_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0006_292_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0006_292_SyncCell<T> {}
unsafe impl<T> Send for FLOR0006_292_SyncCell<T> {}

unsafe fn __static_init_FLOR0006_292() -> FLOR0006_292_SyncCell<TemplateTypeClass> {
    FLOR0006_292_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0006_292: std::sync::OnceLock<FLOR0006_292_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0006_292_get() -> &'static TemplateTypeClass {
    &FLOR0006_292.get_or_init(|| unsafe { __static_init_FLOR0006_292() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0006_292_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0006_292.get_or_init(|| unsafe { __static_init_FLOR0006_292() });
    &mut (*(cell as *const FLOR0006_292_SyncCell<TemplateTypeClass> as *mut FLOR0006_292_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLOR0007_293_SyncCell<T>(T);
impl<T> std::ops::Deref for FLOR0007_293_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLOR0007_293_SyncCell<T> {}
unsafe impl<T> Send for FLOR0007_293_SyncCell<T> {}

unsafe fn __static_init_FLOR0007_293() -> FLOR0007_293_SyncCell<TemplateTypeClass> {
    FLOR0007_293_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FLOR0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"FLOR0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FLOR0007_293: std::sync::OnceLock<FLOR0007_293_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLOR0007_293_get() -> &'static TemplateTypeClass {
    &FLOR0007_293.get_or_init(|| unsafe { __static_init_FLOR0007_293() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLOR0007_293_get_mut() -> &'static mut TemplateTypeClass {
    let cell = FLOR0007_293.get_or_init(|| unsafe { __static_init_FLOR0007_293() });
    &mut (*(cell as *const FLOR0007_293_SyncCell<TemplateTypeClass> as *mut FLOR0007_293_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GFLR0001_294_SyncCell<T>(T);
impl<T> std::ops::Deref for GFLR0001_294_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GFLR0001_294_SyncCell<T> {}
unsafe impl<T> Send for GFLR0001_294_SyncCell<T> {}

unsafe fn __static_init_GFLR0001_294() -> GFLR0001_294_SyncCell<TemplateTypeClass> {
    GFLR0001_294_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GFLR0001_294: std::sync::OnceLock<GFLR0001_294_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GFLR0001_294_get() -> &'static TemplateTypeClass {
    &GFLR0001_294.get_or_init(|| unsafe { __static_init_GFLR0001_294() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GFLR0001_294_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GFLR0001_294.get_or_init(|| unsafe { __static_init_GFLR0001_294() });
    &mut (*(cell as *const GFLR0001_294_SyncCell<TemplateTypeClass> as *mut GFLR0001_294_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GFLR0002_295_SyncCell<T>(T);
impl<T> std::ops::Deref for GFLR0002_295_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GFLR0002_295_SyncCell<T> {}
unsafe impl<T> Send for GFLR0002_295_SyncCell<T> {}

unsafe fn __static_init_GFLR0002_295() -> GFLR0002_295_SyncCell<TemplateTypeClass> {
    GFLR0002_295_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GFLR0002_295: std::sync::OnceLock<GFLR0002_295_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GFLR0002_295_get() -> &'static TemplateTypeClass {
    &GFLR0002_295.get_or_init(|| unsafe { __static_init_GFLR0002_295() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GFLR0002_295_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GFLR0002_295.get_or_init(|| unsafe { __static_init_GFLR0002_295() });
    &mut (*(cell as *const GFLR0002_295_SyncCell<TemplateTypeClass> as *mut GFLR0002_295_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GFLR0003_296_SyncCell<T>(T);
impl<T> std::ops::Deref for GFLR0003_296_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GFLR0003_296_SyncCell<T> {}
unsafe impl<T> Send for GFLR0003_296_SyncCell<T> {}

unsafe fn __static_init_GFLR0003_296() -> GFLR0003_296_SyncCell<TemplateTypeClass> {
    GFLR0003_296_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GFLR0003_296: std::sync::OnceLock<GFLR0003_296_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GFLR0003_296_get() -> &'static TemplateTypeClass {
    &GFLR0003_296.get_or_init(|| unsafe { __static_init_GFLR0003_296() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GFLR0003_296_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GFLR0003_296.get_or_init(|| unsafe { __static_init_GFLR0003_296() });
    &mut (*(cell as *const GFLR0003_296_SyncCell<TemplateTypeClass> as *mut GFLR0003_296_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GFLR0004_297_SyncCell<T>(T);
impl<T> std::ops::Deref for GFLR0004_297_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GFLR0004_297_SyncCell<T> {}
unsafe impl<T> Send for GFLR0004_297_SyncCell<T> {}

unsafe fn __static_init_GFLR0004_297() -> GFLR0004_297_SyncCell<TemplateTypeClass> {
    GFLR0004_297_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GFLR0004_297: std::sync::OnceLock<GFLR0004_297_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GFLR0004_297_get() -> &'static TemplateTypeClass {
    &GFLR0004_297.get_or_init(|| unsafe { __static_init_GFLR0004_297() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GFLR0004_297_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GFLR0004_297.get_or_init(|| unsafe { __static_init_GFLR0004_297() });
    &mut (*(cell as *const GFLR0004_297_SyncCell<TemplateTypeClass> as *mut GFLR0004_297_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GFLR0005_298_SyncCell<T>(T);
impl<T> std::ops::Deref for GFLR0005_298_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GFLR0005_298_SyncCell<T> {}
unsafe impl<T> Send for GFLR0005_298_SyncCell<T> {}

unsafe fn __static_init_GFLR0005_298() -> GFLR0005_298_SyncCell<TemplateTypeClass> {
    GFLR0005_298_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GFLR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GFLR0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GFLR0005_298: std::sync::OnceLock<GFLR0005_298_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GFLR0005_298_get() -> &'static TemplateTypeClass {
    &GFLR0005_298.get_or_init(|| unsafe { __static_init_GFLR0005_298() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GFLR0005_298_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GFLR0005_298.get_or_init(|| unsafe { __static_init_GFLR0005_298() });
    &mut (*(cell as *const GFLR0005_298_SyncCell<TemplateTypeClass> as *mut GFLR0005_298_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0001_299_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0001_299_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0001_299_SyncCell<T> {}
unsafe impl<T> Send for GSTR0001_299_SyncCell<T> {}

unsafe fn __static_init_GSTR0001_299() -> GSTR0001_299_SyncCell<TemplateTypeClass> {
    GSTR0001_299_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0001_299: std::sync::OnceLock<GSTR0001_299_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0001_299_get() -> &'static TemplateTypeClass {
    &GSTR0001_299.get_or_init(|| unsafe { __static_init_GSTR0001_299() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0001_299_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0001_299.get_or_init(|| unsafe { __static_init_GSTR0001_299() });
    &mut (*(cell as *const GSTR0001_299_SyncCell<TemplateTypeClass> as *mut GSTR0001_299_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0002_300_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0002_300_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0002_300_SyncCell<T> {}
unsafe impl<T> Send for GSTR0002_300_SyncCell<T> {}

unsafe fn __static_init_GSTR0002_300() -> GSTR0002_300_SyncCell<TemplateTypeClass> {
    GSTR0002_300_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0002_300: std::sync::OnceLock<GSTR0002_300_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0002_300_get() -> &'static TemplateTypeClass {
    &GSTR0002_300.get_or_init(|| unsafe { __static_init_GSTR0002_300() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0002_300_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0002_300.get_or_init(|| unsafe { __static_init_GSTR0002_300() });
    &mut (*(cell as *const GSTR0002_300_SyncCell<TemplateTypeClass> as *mut GSTR0002_300_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0003_301_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0003_301_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0003_301_SyncCell<T> {}
unsafe impl<T> Send for GSTR0003_301_SyncCell<T> {}

unsafe fn __static_init_GSTR0003_301() -> GSTR0003_301_SyncCell<TemplateTypeClass> {
    GSTR0003_301_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0003_301: std::sync::OnceLock<GSTR0003_301_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0003_301_get() -> &'static TemplateTypeClass {
    &GSTR0003_301.get_or_init(|| unsafe { __static_init_GSTR0003_301() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0003_301_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0003_301.get_or_init(|| unsafe { __static_init_GSTR0003_301() });
    &mut (*(cell as *const GSTR0003_301_SyncCell<TemplateTypeClass> as *mut GSTR0003_301_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0004_302_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0004_302_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0004_302_SyncCell<T> {}
unsafe impl<T> Send for GSTR0004_302_SyncCell<T> {}

unsafe fn __static_init_GSTR0004_302() -> GSTR0004_302_SyncCell<TemplateTypeClass> {
    GSTR0004_302_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0004_302: std::sync::OnceLock<GSTR0004_302_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0004_302_get() -> &'static TemplateTypeClass {
    &GSTR0004_302.get_or_init(|| unsafe { __static_init_GSTR0004_302() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0004_302_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0004_302.get_or_init(|| unsafe { __static_init_GSTR0004_302() });
    &mut (*(cell as *const GSTR0004_302_SyncCell<TemplateTypeClass> as *mut GSTR0004_302_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0005_303_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0005_303_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0005_303_SyncCell<T> {}
unsafe impl<T> Send for GSTR0005_303_SyncCell<T> {}

unsafe fn __static_init_GSTR0005_303() -> GSTR0005_303_SyncCell<TemplateTypeClass> {
    GSTR0005_303_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0005_303: std::sync::OnceLock<GSTR0005_303_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0005_303_get() -> &'static TemplateTypeClass {
    &GSTR0005_303.get_or_init(|| unsafe { __static_init_GSTR0005_303() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0005_303_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0005_303.get_or_init(|| unsafe { __static_init_GSTR0005_303() });
    &mut (*(cell as *const GSTR0005_303_SyncCell<TemplateTypeClass> as *mut GSTR0005_303_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0006_304_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0006_304_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0006_304_SyncCell<T> {}
unsafe impl<T> Send for GSTR0006_304_SyncCell<T> {}

unsafe fn __static_init_GSTR0006_304() -> GSTR0006_304_SyncCell<TemplateTypeClass> {
    GSTR0006_304_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0006_304: std::sync::OnceLock<GSTR0006_304_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0006_304_get() -> &'static TemplateTypeClass {
    &GSTR0006_304.get_or_init(|| unsafe { __static_init_GSTR0006_304() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0006_304_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0006_304.get_or_init(|| unsafe { __static_init_GSTR0006_304() });
    &mut (*(cell as *const GSTR0006_304_SyncCell<TemplateTypeClass> as *mut GSTR0006_304_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0007_305_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0007_305_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0007_305_SyncCell<T> {}
unsafe impl<T> Send for GSTR0007_305_SyncCell<T> {}

unsafe fn __static_init_GSTR0007_305() -> GSTR0007_305_SyncCell<TemplateTypeClass> {
    GSTR0007_305_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0007_305: std::sync::OnceLock<GSTR0007_305_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0007_305_get() -> &'static TemplateTypeClass {
    &GSTR0007_305.get_or_init(|| unsafe { __static_init_GSTR0007_305() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0007_305_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0007_305.get_or_init(|| unsafe { __static_init_GSTR0007_305() });
    &mut (*(cell as *const GSTR0007_305_SyncCell<TemplateTypeClass> as *mut GSTR0007_305_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0008_306_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0008_306_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0008_306_SyncCell<T> {}
unsafe impl<T> Send for GSTR0008_306_SyncCell<T> {}

unsafe fn __static_init_GSTR0008_306() -> GSTR0008_306_SyncCell<TemplateTypeClass> {
    GSTR0008_306_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0008_306: std::sync::OnceLock<GSTR0008_306_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0008_306_get() -> &'static TemplateTypeClass {
    &GSTR0008_306.get_or_init(|| unsafe { __static_init_GSTR0008_306() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0008_306_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0008_306.get_or_init(|| unsafe { __static_init_GSTR0008_306() });
    &mut (*(cell as *const GSTR0008_306_SyncCell<TemplateTypeClass> as *mut GSTR0008_306_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0009_307_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0009_307_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0009_307_SyncCell<T> {}
unsafe impl<T> Send for GSTR0009_307_SyncCell<T> {}

unsafe fn __static_init_GSTR0009_307() -> GSTR0009_307_SyncCell<TemplateTypeClass> {
    GSTR0009_307_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0009_307: std::sync::OnceLock<GSTR0009_307_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0009_307_get() -> &'static TemplateTypeClass {
    &GSTR0009_307.get_or_init(|| unsafe { __static_init_GSTR0009_307() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0009_307_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0009_307.get_or_init(|| unsafe { __static_init_GSTR0009_307() });
    &mut (*(cell as *const GSTR0009_307_SyncCell<TemplateTypeClass> as *mut GSTR0009_307_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0010_308_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0010_308_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0010_308_SyncCell<T> {}
unsafe impl<T> Send for GSTR0010_308_SyncCell<T> {}

unsafe fn __static_init_GSTR0010_308() -> GSTR0010_308_SyncCell<TemplateTypeClass> {
    GSTR0010_308_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0010_308: std::sync::OnceLock<GSTR0010_308_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0010_308_get() -> &'static TemplateTypeClass {
    &GSTR0010_308.get_or_init(|| unsafe { __static_init_GSTR0010_308() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0010_308_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0010_308.get_or_init(|| unsafe { __static_init_GSTR0010_308() });
    &mut (*(cell as *const GSTR0010_308_SyncCell<TemplateTypeClass> as *mut GSTR0010_308_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GSTR0011_309_SyncCell<T>(T);
impl<T> std::ops::Deref for GSTR0011_309_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GSTR0011_309_SyncCell<T> {}
unsafe impl<T> Send for GSTR0011_309_SyncCell<T> {}

unsafe fn __static_init_GSTR0011_309() -> GSTR0011_309_SyncCell<TemplateTypeClass> {
    GSTR0011_309_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_GSTR0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"GSTR0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GSTR0011_309: std::sync::OnceLock<GSTR0011_309_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GSTR0011_309_get() -> &'static TemplateTypeClass {
    &GSTR0011_309.get_or_init(|| unsafe { __static_init_GSTR0011_309() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GSTR0011_309_get_mut() -> &'static mut TemplateTypeClass {
    let cell = GSTR0011_309.get_or_init(|| unsafe { __static_init_GSTR0011_309() });
    &mut (*(cell as *const GSTR0011_309_SyncCell<TemplateTypeClass> as *mut GSTR0011_309_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0001_310_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0001_310_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0001_310_SyncCell<T> {}
unsafe impl<T> Send for LWAL0001_310_SyncCell<T> {}

unsafe fn __static_init_LWAL0001_310() -> LWAL0001_310_SyncCell<TemplateTypeClass> {
    LWAL0001_310_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0001_310: std::sync::OnceLock<LWAL0001_310_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0001_310_get() -> &'static TemplateTypeClass {
    &LWAL0001_310.get_or_init(|| unsafe { __static_init_LWAL0001_310() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0001_310_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0001_310.get_or_init(|| unsafe { __static_init_LWAL0001_310() });
    &mut (*(cell as *const LWAL0001_310_SyncCell<TemplateTypeClass> as *mut LWAL0001_310_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0002_311_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0002_311_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0002_311_SyncCell<T> {}
unsafe impl<T> Send for LWAL0002_311_SyncCell<T> {}

unsafe fn __static_init_LWAL0002_311() -> LWAL0002_311_SyncCell<TemplateTypeClass> {
    LWAL0002_311_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0002_311: std::sync::OnceLock<LWAL0002_311_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0002_311_get() -> &'static TemplateTypeClass {
    &LWAL0002_311.get_or_init(|| unsafe { __static_init_LWAL0002_311() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0002_311_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0002_311.get_or_init(|| unsafe { __static_init_LWAL0002_311() });
    &mut (*(cell as *const LWAL0002_311_SyncCell<TemplateTypeClass> as *mut LWAL0002_311_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0003_312_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0003_312_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0003_312_SyncCell<T> {}
unsafe impl<T> Send for LWAL0003_312_SyncCell<T> {}

unsafe fn __static_init_LWAL0003_312() -> LWAL0003_312_SyncCell<TemplateTypeClass> {
    LWAL0003_312_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0003_312: std::sync::OnceLock<LWAL0003_312_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0003_312_get() -> &'static TemplateTypeClass {
    &LWAL0003_312.get_or_init(|| unsafe { __static_init_LWAL0003_312() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0003_312_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0003_312.get_or_init(|| unsafe { __static_init_LWAL0003_312() });
    &mut (*(cell as *const LWAL0003_312_SyncCell<TemplateTypeClass> as *mut LWAL0003_312_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0004_313_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0004_313_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0004_313_SyncCell<T> {}
unsafe impl<T> Send for LWAL0004_313_SyncCell<T> {}

unsafe fn __static_init_LWAL0004_313() -> LWAL0004_313_SyncCell<TemplateTypeClass> {
    LWAL0004_313_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0004_313: std::sync::OnceLock<LWAL0004_313_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0004_313_get() -> &'static TemplateTypeClass {
    &LWAL0004_313.get_or_init(|| unsafe { __static_init_LWAL0004_313() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0004_313_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0004_313.get_or_init(|| unsafe { __static_init_LWAL0004_313() });
    &mut (*(cell as *const LWAL0004_313_SyncCell<TemplateTypeClass> as *mut LWAL0004_313_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0005_314_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0005_314_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0005_314_SyncCell<T> {}
unsafe impl<T> Send for LWAL0005_314_SyncCell<T> {}

unsafe fn __static_init_LWAL0005_314() -> LWAL0005_314_SyncCell<TemplateTypeClass> {
    LWAL0005_314_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0005_314: std::sync::OnceLock<LWAL0005_314_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0005_314_get() -> &'static TemplateTypeClass {
    &LWAL0005_314.get_or_init(|| unsafe { __static_init_LWAL0005_314() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0005_314_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0005_314.get_or_init(|| unsafe { __static_init_LWAL0005_314() });
    &mut (*(cell as *const LWAL0005_314_SyncCell<TemplateTypeClass> as *mut LWAL0005_314_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0006_315_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0006_315_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0006_315_SyncCell<T> {}
unsafe impl<T> Send for LWAL0006_315_SyncCell<T> {}

unsafe fn __static_init_LWAL0006_315() -> LWAL0006_315_SyncCell<TemplateTypeClass> {
    LWAL0006_315_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0006_315: std::sync::OnceLock<LWAL0006_315_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0006_315_get() -> &'static TemplateTypeClass {
    &LWAL0006_315.get_or_init(|| unsafe { __static_init_LWAL0006_315() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0006_315_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0006_315.get_or_init(|| unsafe { __static_init_LWAL0006_315() });
    &mut (*(cell as *const LWAL0006_315_SyncCell<TemplateTypeClass> as *mut LWAL0006_315_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0007_316_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0007_316_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0007_316_SyncCell<T> {}
unsafe impl<T> Send for LWAL0007_316_SyncCell<T> {}

unsafe fn __static_init_LWAL0007_316() -> LWAL0007_316_SyncCell<TemplateTypeClass> {
    LWAL0007_316_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0007_316: std::sync::OnceLock<LWAL0007_316_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0007_316_get() -> &'static TemplateTypeClass {
    &LWAL0007_316.get_or_init(|| unsafe { __static_init_LWAL0007_316() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0007_316_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0007_316.get_or_init(|| unsafe { __static_init_LWAL0007_316() });
    &mut (*(cell as *const LWAL0007_316_SyncCell<TemplateTypeClass> as *mut LWAL0007_316_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0008_317_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0008_317_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0008_317_SyncCell<T> {}
unsafe impl<T> Send for LWAL0008_317_SyncCell<T> {}

unsafe fn __static_init_LWAL0008_317() -> LWAL0008_317_SyncCell<TemplateTypeClass> {
    LWAL0008_317_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0008_317: std::sync::OnceLock<LWAL0008_317_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0008_317_get() -> &'static TemplateTypeClass {
    &LWAL0008_317.get_or_init(|| unsafe { __static_init_LWAL0008_317() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0008_317_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0008_317.get_or_init(|| unsafe { __static_init_LWAL0008_317() });
    &mut (*(cell as *const LWAL0008_317_SyncCell<TemplateTypeClass> as *mut LWAL0008_317_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0009_318_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0009_318_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0009_318_SyncCell<T> {}
unsafe impl<T> Send for LWAL0009_318_SyncCell<T> {}

unsafe fn __static_init_LWAL0009_318() -> LWAL0009_318_SyncCell<TemplateTypeClass> {
    LWAL0009_318_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0009_318: std::sync::OnceLock<LWAL0009_318_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0009_318_get() -> &'static TemplateTypeClass {
    &LWAL0009_318.get_or_init(|| unsafe { __static_init_LWAL0009_318() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0009_318_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0009_318.get_or_init(|| unsafe { __static_init_LWAL0009_318() });
    &mut (*(cell as *const LWAL0009_318_SyncCell<TemplateTypeClass> as *mut LWAL0009_318_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0010_319_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0010_319_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0010_319_SyncCell<T> {}
unsafe impl<T> Send for LWAL0010_319_SyncCell<T> {}

unsafe fn __static_init_LWAL0010_319() -> LWAL0010_319_SyncCell<TemplateTypeClass> {
    LWAL0010_319_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0010_319: std::sync::OnceLock<LWAL0010_319_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0010_319_get() -> &'static TemplateTypeClass {
    &LWAL0010_319.get_or_init(|| unsafe { __static_init_LWAL0010_319() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0010_319_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0010_319.get_or_init(|| unsafe { __static_init_LWAL0010_319() });
    &mut (*(cell as *const LWAL0010_319_SyncCell<TemplateTypeClass> as *mut LWAL0010_319_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0011_320_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0011_320_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0011_320_SyncCell<T> {}
unsafe impl<T> Send for LWAL0011_320_SyncCell<T> {}

unsafe fn __static_init_LWAL0011_320() -> LWAL0011_320_SyncCell<TemplateTypeClass> {
    LWAL0011_320_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0011_320: std::sync::OnceLock<LWAL0011_320_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0011_320_get() -> &'static TemplateTypeClass {
    &LWAL0011_320.get_or_init(|| unsafe { __static_init_LWAL0011_320() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0011_320_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0011_320.get_or_init(|| unsafe { __static_init_LWAL0011_320() });
    &mut (*(cell as *const LWAL0011_320_SyncCell<TemplateTypeClass> as *mut LWAL0011_320_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0012_321_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0012_321_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0012_321_SyncCell<T> {}
unsafe impl<T> Send for LWAL0012_321_SyncCell<T> {}

unsafe fn __static_init_LWAL0012_321() -> LWAL0012_321_SyncCell<TemplateTypeClass> {
    LWAL0012_321_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0012".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0012_321: std::sync::OnceLock<LWAL0012_321_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0012_321_get() -> &'static TemplateTypeClass {
    &LWAL0012_321.get_or_init(|| unsafe { __static_init_LWAL0012_321() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0012_321_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0012_321.get_or_init(|| unsafe { __static_init_LWAL0012_321() });
    &mut (*(cell as *const LWAL0012_321_SyncCell<TemplateTypeClass> as *mut LWAL0012_321_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0013_322_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0013_322_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0013_322_SyncCell<T> {}
unsafe impl<T> Send for LWAL0013_322_SyncCell<T> {}

unsafe fn __static_init_LWAL0013_322() -> LWAL0013_322_SyncCell<TemplateTypeClass> {
    LWAL0013_322_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0013".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0013_322: std::sync::OnceLock<LWAL0013_322_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0013_322_get() -> &'static TemplateTypeClass {
    &LWAL0013_322.get_or_init(|| unsafe { __static_init_LWAL0013_322() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0013_322_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0013_322.get_or_init(|| unsafe { __static_init_LWAL0013_322() });
    &mut (*(cell as *const LWAL0013_322_SyncCell<TemplateTypeClass> as *mut LWAL0013_322_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0014_323_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0014_323_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0014_323_SyncCell<T> {}
unsafe impl<T> Send for LWAL0014_323_SyncCell<T> {}

unsafe fn __static_init_LWAL0014_323() -> LWAL0014_323_SyncCell<TemplateTypeClass> {
    LWAL0014_323_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0014".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0014_323: std::sync::OnceLock<LWAL0014_323_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0014_323_get() -> &'static TemplateTypeClass {
    &LWAL0014_323.get_or_init(|| unsafe { __static_init_LWAL0014_323() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0014_323_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0014_323.get_or_init(|| unsafe { __static_init_LWAL0014_323() });
    &mut (*(cell as *const LWAL0014_323_SyncCell<TemplateTypeClass> as *mut LWAL0014_323_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0015_324_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0015_324_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0015_324_SyncCell<T> {}
unsafe impl<T> Send for LWAL0015_324_SyncCell<T> {}

unsafe fn __static_init_LWAL0015_324() -> LWAL0015_324_SyncCell<TemplateTypeClass> {
    LWAL0015_324_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0015".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0015_324: std::sync::OnceLock<LWAL0015_324_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0015_324_get() -> &'static TemplateTypeClass {
    &LWAL0015_324.get_or_init(|| unsafe { __static_init_LWAL0015_324() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0015_324_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0015_324.get_or_init(|| unsafe { __static_init_LWAL0015_324() });
    &mut (*(cell as *const LWAL0015_324_SyncCell<TemplateTypeClass> as *mut LWAL0015_324_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0016_325_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0016_325_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0016_325_SyncCell<T> {}
unsafe impl<T> Send for LWAL0016_325_SyncCell<T> {}

unsafe fn __static_init_LWAL0016_325() -> LWAL0016_325_SyncCell<TemplateTypeClass> {
    LWAL0016_325_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0016".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0016_325: std::sync::OnceLock<LWAL0016_325_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0016_325_get() -> &'static TemplateTypeClass {
    &LWAL0016_325.get_or_init(|| unsafe { __static_init_LWAL0016_325() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0016_325_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0016_325.get_or_init(|| unsafe { __static_init_LWAL0016_325() });
    &mut (*(cell as *const LWAL0016_325_SyncCell<TemplateTypeClass> as *mut LWAL0016_325_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0017_326_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0017_326_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0017_326_SyncCell<T> {}
unsafe impl<T> Send for LWAL0017_326_SyncCell<T> {}

unsafe fn __static_init_LWAL0017_326() -> LWAL0017_326_SyncCell<TemplateTypeClass> {
    LWAL0017_326_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0017,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0017".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0017_326: std::sync::OnceLock<LWAL0017_326_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0017_326_get() -> &'static TemplateTypeClass {
    &LWAL0017_326.get_or_init(|| unsafe { __static_init_LWAL0017_326() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0017_326_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0017_326.get_or_init(|| unsafe { __static_init_LWAL0017_326() });
    &mut (*(cell as *const LWAL0017_326_SyncCell<TemplateTypeClass> as *mut LWAL0017_326_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0018_327_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0018_327_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0018_327_SyncCell<T> {}
unsafe impl<T> Send for LWAL0018_327_SyncCell<T> {}

unsafe fn __static_init_LWAL0018_327() -> LWAL0018_327_SyncCell<TemplateTypeClass> {
    LWAL0018_327_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0018,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0018".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0018_327: std::sync::OnceLock<LWAL0018_327_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0018_327_get() -> &'static TemplateTypeClass {
    &LWAL0018_327.get_or_init(|| unsafe { __static_init_LWAL0018_327() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0018_327_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0018_327.get_or_init(|| unsafe { __static_init_LWAL0018_327() });
    &mut (*(cell as *const LWAL0018_327_SyncCell<TemplateTypeClass> as *mut LWAL0018_327_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0019_328_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0019_328_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0019_328_SyncCell<T> {}
unsafe impl<T> Send for LWAL0019_328_SyncCell<T> {}

unsafe fn __static_init_LWAL0019_328() -> LWAL0019_328_SyncCell<TemplateTypeClass> {
    LWAL0019_328_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0019,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0019".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0019_328: std::sync::OnceLock<LWAL0019_328_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0019_328_get() -> &'static TemplateTypeClass {
    &LWAL0019_328.get_or_init(|| unsafe { __static_init_LWAL0019_328() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0019_328_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0019_328.get_or_init(|| unsafe { __static_init_LWAL0019_328() });
    &mut (*(cell as *const LWAL0019_328_SyncCell<TemplateTypeClass> as *mut LWAL0019_328_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0020_329_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0020_329_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0020_329_SyncCell<T> {}
unsafe impl<T> Send for LWAL0020_329_SyncCell<T> {}

unsafe fn __static_init_LWAL0020_329() -> LWAL0020_329_SyncCell<TemplateTypeClass> {
    LWAL0020_329_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0020,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0020".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0020_329: std::sync::OnceLock<LWAL0020_329_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0020_329_get() -> &'static TemplateTypeClass {
    &LWAL0020_329.get_or_init(|| unsafe { __static_init_LWAL0020_329() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0020_329_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0020_329.get_or_init(|| unsafe { __static_init_LWAL0020_329() });
    &mut (*(cell as *const LWAL0020_329_SyncCell<TemplateTypeClass> as *mut LWAL0020_329_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0021_330_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0021_330_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0021_330_SyncCell<T> {}
unsafe impl<T> Send for LWAL0021_330_SyncCell<T> {}

unsafe fn __static_init_LWAL0021_330() -> LWAL0021_330_SyncCell<TemplateTypeClass> {
    LWAL0021_330_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0021,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0021".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0021_330: std::sync::OnceLock<LWAL0021_330_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0021_330_get() -> &'static TemplateTypeClass {
    &LWAL0021_330.get_or_init(|| unsafe { __static_init_LWAL0021_330() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0021_330_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0021_330.get_or_init(|| unsafe { __static_init_LWAL0021_330() });
    &mut (*(cell as *const LWAL0021_330_SyncCell<TemplateTypeClass> as *mut LWAL0021_330_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0022_331_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0022_331_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0022_331_SyncCell<T> {}
unsafe impl<T> Send for LWAL0022_331_SyncCell<T> {}

unsafe fn __static_init_LWAL0022_331() -> LWAL0022_331_SyncCell<TemplateTypeClass> {
    LWAL0022_331_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0022,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0022".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0022_331: std::sync::OnceLock<LWAL0022_331_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0022_331_get() -> &'static TemplateTypeClass {
    &LWAL0022_331.get_or_init(|| unsafe { __static_init_LWAL0022_331() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0022_331_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0022_331.get_or_init(|| unsafe { __static_init_LWAL0022_331() });
    &mut (*(cell as *const LWAL0022_331_SyncCell<TemplateTypeClass> as *mut LWAL0022_331_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0023_332_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0023_332_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0023_332_SyncCell<T> {}
unsafe impl<T> Send for LWAL0023_332_SyncCell<T> {}

unsafe fn __static_init_LWAL0023_332() -> LWAL0023_332_SyncCell<TemplateTypeClass> {
    LWAL0023_332_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0023,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0023".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0023_332: std::sync::OnceLock<LWAL0023_332_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0023_332_get() -> &'static TemplateTypeClass {
    &LWAL0023_332.get_or_init(|| unsafe { __static_init_LWAL0023_332() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0023_332_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0023_332.get_or_init(|| unsafe { __static_init_LWAL0023_332() });
    &mut (*(cell as *const LWAL0023_332_SyncCell<TemplateTypeClass> as *mut LWAL0023_332_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0024_333_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0024_333_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0024_333_SyncCell<T> {}
unsafe impl<T> Send for LWAL0024_333_SyncCell<T> {}

unsafe fn __static_init_LWAL0024_333() -> LWAL0024_333_SyncCell<TemplateTypeClass> {
    LWAL0024_333_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0024,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0024".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0024_333: std::sync::OnceLock<LWAL0024_333_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0024_333_get() -> &'static TemplateTypeClass {
    &LWAL0024_333.get_or_init(|| unsafe { __static_init_LWAL0024_333() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0024_333_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0024_333.get_or_init(|| unsafe { __static_init_LWAL0024_333() });
    &mut (*(cell as *const LWAL0024_333_SyncCell<TemplateTypeClass> as *mut LWAL0024_333_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0025_334_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0025_334_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0025_334_SyncCell<T> {}
unsafe impl<T> Send for LWAL0025_334_SyncCell<T> {}

unsafe fn __static_init_LWAL0025_334() -> LWAL0025_334_SyncCell<TemplateTypeClass> {
    LWAL0025_334_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0025,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0025".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0025_334: std::sync::OnceLock<LWAL0025_334_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0025_334_get() -> &'static TemplateTypeClass {
    &LWAL0025_334.get_or_init(|| unsafe { __static_init_LWAL0025_334() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0025_334_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0025_334.get_or_init(|| unsafe { __static_init_LWAL0025_334() });
    &mut (*(cell as *const LWAL0025_334_SyncCell<TemplateTypeClass> as *mut LWAL0025_334_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0026_335_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0026_335_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0026_335_SyncCell<T> {}
unsafe impl<T> Send for LWAL0026_335_SyncCell<T> {}

unsafe fn __static_init_LWAL0026_335() -> LWAL0026_335_SyncCell<TemplateTypeClass> {
    LWAL0026_335_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0026,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0026".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0026_335: std::sync::OnceLock<LWAL0026_335_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0026_335_get() -> &'static TemplateTypeClass {
    &LWAL0026_335.get_or_init(|| unsafe { __static_init_LWAL0026_335() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0026_335_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0026_335.get_or_init(|| unsafe { __static_init_LWAL0026_335() });
    &mut (*(cell as *const LWAL0026_335_SyncCell<TemplateTypeClass> as *mut LWAL0026_335_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LWAL0027_336_SyncCell<T>(T);
impl<T> std::ops::Deref for LWAL0027_336_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LWAL0027_336_SyncCell<T> {}
unsafe impl<T> Send for LWAL0027_336_SyncCell<T> {}

unsafe fn __static_init_LWAL0027_336() -> LWAL0027_336_SyncCell<TemplateTypeClass> {
    LWAL0027_336_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_LWAL0027,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"LWAL0027".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LWAL0027_336: std::sync::OnceLock<LWAL0027_336_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LWAL0027_336_get() -> &'static TemplateTypeClass {
    &LWAL0027_336.get_or_init(|| unsafe { __static_init_LWAL0027_336() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LWAL0027_336_get_mut() -> &'static mut TemplateTypeClass {
    let cell = LWAL0027_336.get_or_init(|| unsafe { __static_init_LWAL0027_336() });
    &mut (*(cell as *const LWAL0027_336_SyncCell<TemplateTypeClass> as *mut LWAL0027_336_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0001_337_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0001_337_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0001_337_SyncCell<T> {}
unsafe impl<T> Send for STRP0001_337_SyncCell<T> {}

unsafe fn __static_init_STRP0001_337() -> STRP0001_337_SyncCell<TemplateTypeClass> {
    STRP0001_337_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0001_337: std::sync::OnceLock<STRP0001_337_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0001_337_get() -> &'static TemplateTypeClass {
    &STRP0001_337.get_or_init(|| unsafe { __static_init_STRP0001_337() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0001_337_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0001_337.get_or_init(|| unsafe { __static_init_STRP0001_337() });
    &mut (*(cell as *const STRP0001_337_SyncCell<TemplateTypeClass> as *mut STRP0001_337_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0002_338_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0002_338_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0002_338_SyncCell<T> {}
unsafe impl<T> Send for STRP0002_338_SyncCell<T> {}

unsafe fn __static_init_STRP0002_338() -> STRP0002_338_SyncCell<TemplateTypeClass> {
    STRP0002_338_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0002_338: std::sync::OnceLock<STRP0002_338_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0002_338_get() -> &'static TemplateTypeClass {
    &STRP0002_338.get_or_init(|| unsafe { __static_init_STRP0002_338() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0002_338_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0002_338.get_or_init(|| unsafe { __static_init_STRP0002_338() });
    &mut (*(cell as *const STRP0002_338_SyncCell<TemplateTypeClass> as *mut STRP0002_338_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0003_339_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0003_339_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0003_339_SyncCell<T> {}
unsafe impl<T> Send for STRP0003_339_SyncCell<T> {}

unsafe fn __static_init_STRP0003_339() -> STRP0003_339_SyncCell<TemplateTypeClass> {
    STRP0003_339_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0003_339: std::sync::OnceLock<STRP0003_339_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0003_339_get() -> &'static TemplateTypeClass {
    &STRP0003_339.get_or_init(|| unsafe { __static_init_STRP0003_339() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0003_339_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0003_339.get_or_init(|| unsafe { __static_init_STRP0003_339() });
    &mut (*(cell as *const STRP0003_339_SyncCell<TemplateTypeClass> as *mut STRP0003_339_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0004_340_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0004_340_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0004_340_SyncCell<T> {}
unsafe impl<T> Send for STRP0004_340_SyncCell<T> {}

unsafe fn __static_init_STRP0004_340() -> STRP0004_340_SyncCell<TemplateTypeClass> {
    STRP0004_340_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0004_340: std::sync::OnceLock<STRP0004_340_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0004_340_get() -> &'static TemplateTypeClass {
    &STRP0004_340.get_or_init(|| unsafe { __static_init_STRP0004_340() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0004_340_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0004_340.get_or_init(|| unsafe { __static_init_STRP0004_340() });
    &mut (*(cell as *const STRP0004_340_SyncCell<TemplateTypeClass> as *mut STRP0004_340_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0005_341_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0005_341_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0005_341_SyncCell<T> {}
unsafe impl<T> Send for STRP0005_341_SyncCell<T> {}

unsafe fn __static_init_STRP0005_341() -> STRP0005_341_SyncCell<TemplateTypeClass> {
    STRP0005_341_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0005_341: std::sync::OnceLock<STRP0005_341_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0005_341_get() -> &'static TemplateTypeClass {
    &STRP0005_341.get_or_init(|| unsafe { __static_init_STRP0005_341() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0005_341_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0005_341.get_or_init(|| unsafe { __static_init_STRP0005_341() });
    &mut (*(cell as *const STRP0005_341_SyncCell<TemplateTypeClass> as *mut STRP0005_341_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0006_342_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0006_342_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0006_342_SyncCell<T> {}
unsafe impl<T> Send for STRP0006_342_SyncCell<T> {}

unsafe fn __static_init_STRP0006_342() -> STRP0006_342_SyncCell<TemplateTypeClass> {
    STRP0006_342_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0006_342: std::sync::OnceLock<STRP0006_342_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0006_342_get() -> &'static TemplateTypeClass {
    &STRP0006_342.get_or_init(|| unsafe { __static_init_STRP0006_342() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0006_342_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0006_342.get_or_init(|| unsafe { __static_init_STRP0006_342() });
    &mut (*(cell as *const STRP0006_342_SyncCell<TemplateTypeClass> as *mut STRP0006_342_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0007_343_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0007_343_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0007_343_SyncCell<T> {}
unsafe impl<T> Send for STRP0007_343_SyncCell<T> {}

unsafe fn __static_init_STRP0007_343() -> STRP0007_343_SyncCell<TemplateTypeClass> {
    STRP0007_343_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0007_343: std::sync::OnceLock<STRP0007_343_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0007_343_get() -> &'static TemplateTypeClass {
    &STRP0007_343.get_or_init(|| unsafe { __static_init_STRP0007_343() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0007_343_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0007_343.get_or_init(|| unsafe { __static_init_STRP0007_343() });
    &mut (*(cell as *const STRP0007_343_SyncCell<TemplateTypeClass> as *mut STRP0007_343_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0008_344_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0008_344_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0008_344_SyncCell<T> {}
unsafe impl<T> Send for STRP0008_344_SyncCell<T> {}

unsafe fn __static_init_STRP0008_344() -> STRP0008_344_SyncCell<TemplateTypeClass> {
    STRP0008_344_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0008_344: std::sync::OnceLock<STRP0008_344_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0008_344_get() -> &'static TemplateTypeClass {
    &STRP0008_344.get_or_init(|| unsafe { __static_init_STRP0008_344() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0008_344_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0008_344.get_or_init(|| unsafe { __static_init_STRP0008_344() });
    &mut (*(cell as *const STRP0008_344_SyncCell<TemplateTypeClass> as *mut STRP0008_344_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0009_345_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0009_345_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0009_345_SyncCell<T> {}
unsafe impl<T> Send for STRP0009_345_SyncCell<T> {}

unsafe fn __static_init_STRP0009_345() -> STRP0009_345_SyncCell<TemplateTypeClass> {
    STRP0009_345_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0009_345: std::sync::OnceLock<STRP0009_345_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0009_345_get() -> &'static TemplateTypeClass {
    &STRP0009_345.get_or_init(|| unsafe { __static_init_STRP0009_345() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0009_345_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0009_345.get_or_init(|| unsafe { __static_init_STRP0009_345() });
    &mut (*(cell as *const STRP0009_345_SyncCell<TemplateTypeClass> as *mut STRP0009_345_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0010_346_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0010_346_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0010_346_SyncCell<T> {}
unsafe impl<T> Send for STRP0010_346_SyncCell<T> {}

unsafe fn __static_init_STRP0010_346() -> STRP0010_346_SyncCell<TemplateTypeClass> {
    STRP0010_346_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0010_346: std::sync::OnceLock<STRP0010_346_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0010_346_get() -> &'static TemplateTypeClass {
    &STRP0010_346.get_or_init(|| unsafe { __static_init_STRP0010_346() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0010_346_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0010_346.get_or_init(|| unsafe { __static_init_STRP0010_346() });
    &mut (*(cell as *const STRP0010_346_SyncCell<TemplateTypeClass> as *mut STRP0010_346_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRP0011_347_SyncCell<T>(T);
impl<T> std::ops::Deref for STRP0011_347_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRP0011_347_SyncCell<T> {}
unsafe impl<T> Send for STRP0011_347_SyncCell<T> {}

unsafe fn __static_init_STRP0011_347() -> STRP0011_347_SyncCell<TemplateTypeClass> {
    STRP0011_347_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_STRP0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"STRP0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static STRP0011_347: std::sync::OnceLock<STRP0011_347_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRP0011_347_get() -> &'static TemplateTypeClass {
    &STRP0011_347.get_or_init(|| unsafe { __static_init_STRP0011_347() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRP0011_347_get_mut() -> &'static mut TemplateTypeClass {
    let cell = STRP0011_347.get_or_init(|| unsafe { __static_init_STRP0011_347() });
    &mut (*(cell as *const STRP0011_347_SyncCell<TemplateTypeClass> as *mut STRP0011_347_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0001_348_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0001_348_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0001_348_SyncCell<T> {}
unsafe impl<T> Send for WALL0001_348_SyncCell<T> {}

unsafe fn __static_init_WALL0001_348() -> WALL0001_348_SyncCell<TemplateTypeClass> {
    WALL0001_348_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0001_348: std::sync::OnceLock<WALL0001_348_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0001_348_get() -> &'static TemplateTypeClass {
    &WALL0001_348.get_or_init(|| unsafe { __static_init_WALL0001_348() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0001_348_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0001_348.get_or_init(|| unsafe { __static_init_WALL0001_348() });
    &mut (*(cell as *const WALL0001_348_SyncCell<TemplateTypeClass> as *mut WALL0001_348_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0002_349_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0002_349_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0002_349_SyncCell<T> {}
unsafe impl<T> Send for WALL0002_349_SyncCell<T> {}

unsafe fn __static_init_WALL0002_349() -> WALL0002_349_SyncCell<TemplateTypeClass> {
    WALL0002_349_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0002_349: std::sync::OnceLock<WALL0002_349_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0002_349_get() -> &'static TemplateTypeClass {
    &WALL0002_349.get_or_init(|| unsafe { __static_init_WALL0002_349() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0002_349_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0002_349.get_or_init(|| unsafe { __static_init_WALL0002_349() });
    &mut (*(cell as *const WALL0002_349_SyncCell<TemplateTypeClass> as *mut WALL0002_349_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0003_350_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0003_350_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0003_350_SyncCell<T> {}
unsafe impl<T> Send for WALL0003_350_SyncCell<T> {}

unsafe fn __static_init_WALL0003_350() -> WALL0003_350_SyncCell<TemplateTypeClass> {
    WALL0003_350_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0003_350: std::sync::OnceLock<WALL0003_350_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0003_350_get() -> &'static TemplateTypeClass {
    &WALL0003_350.get_or_init(|| unsafe { __static_init_WALL0003_350() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0003_350_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0003_350.get_or_init(|| unsafe { __static_init_WALL0003_350() });
    &mut (*(cell as *const WALL0003_350_SyncCell<TemplateTypeClass> as *mut WALL0003_350_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0004_351_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0004_351_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0004_351_SyncCell<T> {}
unsafe impl<T> Send for WALL0004_351_SyncCell<T> {}

unsafe fn __static_init_WALL0004_351() -> WALL0004_351_SyncCell<TemplateTypeClass> {
    WALL0004_351_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0004_351: std::sync::OnceLock<WALL0004_351_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0004_351_get() -> &'static TemplateTypeClass {
    &WALL0004_351.get_or_init(|| unsafe { __static_init_WALL0004_351() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0004_351_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0004_351.get_or_init(|| unsafe { __static_init_WALL0004_351() });
    &mut (*(cell as *const WALL0004_351_SyncCell<TemplateTypeClass> as *mut WALL0004_351_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0005_352_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0005_352_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0005_352_SyncCell<T> {}
unsafe impl<T> Send for WALL0005_352_SyncCell<T> {}

unsafe fn __static_init_WALL0005_352() -> WALL0005_352_SyncCell<TemplateTypeClass> {
    WALL0005_352_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0005_352: std::sync::OnceLock<WALL0005_352_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0005_352_get() -> &'static TemplateTypeClass {
    &WALL0005_352.get_or_init(|| unsafe { __static_init_WALL0005_352() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0005_352_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0005_352.get_or_init(|| unsafe { __static_init_WALL0005_352() });
    &mut (*(cell as *const WALL0005_352_SyncCell<TemplateTypeClass> as *mut WALL0005_352_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0006_353_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0006_353_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0006_353_SyncCell<T> {}
unsafe impl<T> Send for WALL0006_353_SyncCell<T> {}

unsafe fn __static_init_WALL0006_353() -> WALL0006_353_SyncCell<TemplateTypeClass> {
    WALL0006_353_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0006_353: std::sync::OnceLock<WALL0006_353_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0006_353_get() -> &'static TemplateTypeClass {
    &WALL0006_353.get_or_init(|| unsafe { __static_init_WALL0006_353() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0006_353_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0006_353.get_or_init(|| unsafe { __static_init_WALL0006_353() });
    &mut (*(cell as *const WALL0006_353_SyncCell<TemplateTypeClass> as *mut WALL0006_353_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0007_354_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0007_354_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0007_354_SyncCell<T> {}
unsafe impl<T> Send for WALL0007_354_SyncCell<T> {}

unsafe fn __static_init_WALL0007_354() -> WALL0007_354_SyncCell<TemplateTypeClass> {
    WALL0007_354_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0007_354: std::sync::OnceLock<WALL0007_354_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0007_354_get() -> &'static TemplateTypeClass {
    &WALL0007_354.get_or_init(|| unsafe { __static_init_WALL0007_354() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0007_354_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0007_354.get_or_init(|| unsafe { __static_init_WALL0007_354() });
    &mut (*(cell as *const WALL0007_354_SyncCell<TemplateTypeClass> as *mut WALL0007_354_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0008_355_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0008_355_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0008_355_SyncCell<T> {}
unsafe impl<T> Send for WALL0008_355_SyncCell<T> {}

unsafe fn __static_init_WALL0008_355() -> WALL0008_355_SyncCell<TemplateTypeClass> {
    WALL0008_355_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0008_355: std::sync::OnceLock<WALL0008_355_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0008_355_get() -> &'static TemplateTypeClass {
    &WALL0008_355.get_or_init(|| unsafe { __static_init_WALL0008_355() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0008_355_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0008_355.get_or_init(|| unsafe { __static_init_WALL0008_355() });
    &mut (*(cell as *const WALL0008_355_SyncCell<TemplateTypeClass> as *mut WALL0008_355_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0009_356_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0009_356_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0009_356_SyncCell<T> {}
unsafe impl<T> Send for WALL0009_356_SyncCell<T> {}

unsafe fn __static_init_WALL0009_356() -> WALL0009_356_SyncCell<TemplateTypeClass> {
    WALL0009_356_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0009_356: std::sync::OnceLock<WALL0009_356_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0009_356_get() -> &'static TemplateTypeClass {
    &WALL0009_356.get_or_init(|| unsafe { __static_init_WALL0009_356() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0009_356_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0009_356.get_or_init(|| unsafe { __static_init_WALL0009_356() });
    &mut (*(cell as *const WALL0009_356_SyncCell<TemplateTypeClass> as *mut WALL0009_356_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0010_357_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0010_357_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0010_357_SyncCell<T> {}
unsafe impl<T> Send for WALL0010_357_SyncCell<T> {}

unsafe fn __static_init_WALL0010_357() -> WALL0010_357_SyncCell<TemplateTypeClass> {
    WALL0010_357_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0010_357: std::sync::OnceLock<WALL0010_357_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0010_357_get() -> &'static TemplateTypeClass {
    &WALL0010_357.get_or_init(|| unsafe { __static_init_WALL0010_357() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0010_357_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0010_357.get_or_init(|| unsafe { __static_init_WALL0010_357() });
    &mut (*(cell as *const WALL0010_357_SyncCell<TemplateTypeClass> as *mut WALL0010_357_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0011_358_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0011_358_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0011_358_SyncCell<T> {}
unsafe impl<T> Send for WALL0011_358_SyncCell<T> {}

unsafe fn __static_init_WALL0011_358() -> WALL0011_358_SyncCell<TemplateTypeClass> {
    WALL0011_358_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0011_358: std::sync::OnceLock<WALL0011_358_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0011_358_get() -> &'static TemplateTypeClass {
    &WALL0011_358.get_or_init(|| unsafe { __static_init_WALL0011_358() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0011_358_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0011_358.get_or_init(|| unsafe { __static_init_WALL0011_358() });
    &mut (*(cell as *const WALL0011_358_SyncCell<TemplateTypeClass> as *mut WALL0011_358_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0012_359_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0012_359_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0012_359_SyncCell<T> {}
unsafe impl<T> Send for WALL0012_359_SyncCell<T> {}

unsafe fn __static_init_WALL0012_359() -> WALL0012_359_SyncCell<TemplateTypeClass> {
    WALL0012_359_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0012".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0012_359: std::sync::OnceLock<WALL0012_359_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0012_359_get() -> &'static TemplateTypeClass {
    &WALL0012_359.get_or_init(|| unsafe { __static_init_WALL0012_359() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0012_359_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0012_359.get_or_init(|| unsafe { __static_init_WALL0012_359() });
    &mut (*(cell as *const WALL0012_359_SyncCell<TemplateTypeClass> as *mut WALL0012_359_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0013_360_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0013_360_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0013_360_SyncCell<T> {}
unsafe impl<T> Send for WALL0013_360_SyncCell<T> {}

unsafe fn __static_init_WALL0013_360() -> WALL0013_360_SyncCell<TemplateTypeClass> {
    WALL0013_360_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0013".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0013_360: std::sync::OnceLock<WALL0013_360_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0013_360_get() -> &'static TemplateTypeClass {
    &WALL0013_360.get_or_init(|| unsafe { __static_init_WALL0013_360() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0013_360_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0013_360.get_or_init(|| unsafe { __static_init_WALL0013_360() });
    &mut (*(cell as *const WALL0013_360_SyncCell<TemplateTypeClass> as *mut WALL0013_360_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0014_361_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0014_361_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0014_361_SyncCell<T> {}
unsafe impl<T> Send for WALL0014_361_SyncCell<T> {}

unsafe fn __static_init_WALL0014_361() -> WALL0014_361_SyncCell<TemplateTypeClass> {
    WALL0014_361_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0014".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0014_361: std::sync::OnceLock<WALL0014_361_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0014_361_get() -> &'static TemplateTypeClass {
    &WALL0014_361.get_or_init(|| unsafe { __static_init_WALL0014_361() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0014_361_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0014_361.get_or_init(|| unsafe { __static_init_WALL0014_361() });
    &mut (*(cell as *const WALL0014_361_SyncCell<TemplateTypeClass> as *mut WALL0014_361_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0015_362_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0015_362_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0015_362_SyncCell<T> {}
unsafe impl<T> Send for WALL0015_362_SyncCell<T> {}

unsafe fn __static_init_WALL0015_362() -> WALL0015_362_SyncCell<TemplateTypeClass> {
    WALL0015_362_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0015".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0015_362: std::sync::OnceLock<WALL0015_362_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0015_362_get() -> &'static TemplateTypeClass {
    &WALL0015_362.get_or_init(|| unsafe { __static_init_WALL0015_362() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0015_362_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0015_362.get_or_init(|| unsafe { __static_init_WALL0015_362() });
    &mut (*(cell as *const WALL0015_362_SyncCell<TemplateTypeClass> as *mut WALL0015_362_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0016_363_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0016_363_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0016_363_SyncCell<T> {}
unsafe impl<T> Send for WALL0016_363_SyncCell<T> {}

unsafe fn __static_init_WALL0016_363() -> WALL0016_363_SyncCell<TemplateTypeClass> {
    WALL0016_363_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0016".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0016_363: std::sync::OnceLock<WALL0016_363_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0016_363_get() -> &'static TemplateTypeClass {
    &WALL0016_363.get_or_init(|| unsafe { __static_init_WALL0016_363() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0016_363_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0016_363.get_or_init(|| unsafe { __static_init_WALL0016_363() });
    &mut (*(cell as *const WALL0016_363_SyncCell<TemplateTypeClass> as *mut WALL0016_363_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0017_364_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0017_364_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0017_364_SyncCell<T> {}
unsafe impl<T> Send for WALL0017_364_SyncCell<T> {}

unsafe fn __static_init_WALL0017_364() -> WALL0017_364_SyncCell<TemplateTypeClass> {
    WALL0017_364_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0017,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0017".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0017_364: std::sync::OnceLock<WALL0017_364_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0017_364_get() -> &'static TemplateTypeClass {
    &WALL0017_364.get_or_init(|| unsafe { __static_init_WALL0017_364() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0017_364_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0017_364.get_or_init(|| unsafe { __static_init_WALL0017_364() });
    &mut (*(cell as *const WALL0017_364_SyncCell<TemplateTypeClass> as *mut WALL0017_364_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0018_365_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0018_365_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0018_365_SyncCell<T> {}
unsafe impl<T> Send for WALL0018_365_SyncCell<T> {}

unsafe fn __static_init_WALL0018_365() -> WALL0018_365_SyncCell<TemplateTypeClass> {
    WALL0018_365_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0018,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0018".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0018_365: std::sync::OnceLock<WALL0018_365_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0018_365_get() -> &'static TemplateTypeClass {
    &WALL0018_365.get_or_init(|| unsafe { __static_init_WALL0018_365() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0018_365_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0018_365.get_or_init(|| unsafe { __static_init_WALL0018_365() });
    &mut (*(cell as *const WALL0018_365_SyncCell<TemplateTypeClass> as *mut WALL0018_365_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0019_366_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0019_366_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0019_366_SyncCell<T> {}
unsafe impl<T> Send for WALL0019_366_SyncCell<T> {}

unsafe fn __static_init_WALL0019_366() -> WALL0019_366_SyncCell<TemplateTypeClass> {
    WALL0019_366_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0019,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0019".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0019_366: std::sync::OnceLock<WALL0019_366_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0019_366_get() -> &'static TemplateTypeClass {
    &WALL0019_366.get_or_init(|| unsafe { __static_init_WALL0019_366() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0019_366_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0019_366.get_or_init(|| unsafe { __static_init_WALL0019_366() });
    &mut (*(cell as *const WALL0019_366_SyncCell<TemplateTypeClass> as *mut WALL0019_366_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0020_367_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0020_367_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0020_367_SyncCell<T> {}
unsafe impl<T> Send for WALL0020_367_SyncCell<T> {}

unsafe fn __static_init_WALL0020_367() -> WALL0020_367_SyncCell<TemplateTypeClass> {
    WALL0020_367_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0020,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0020".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0020_367: std::sync::OnceLock<WALL0020_367_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0020_367_get() -> &'static TemplateTypeClass {
    &WALL0020_367.get_or_init(|| unsafe { __static_init_WALL0020_367() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0020_367_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0020_367.get_or_init(|| unsafe { __static_init_WALL0020_367() });
    &mut (*(cell as *const WALL0020_367_SyncCell<TemplateTypeClass> as *mut WALL0020_367_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0021_368_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0021_368_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0021_368_SyncCell<T> {}
unsafe impl<T> Send for WALL0021_368_SyncCell<T> {}

unsafe fn __static_init_WALL0021_368() -> WALL0021_368_SyncCell<TemplateTypeClass> {
    WALL0021_368_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0021,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0021".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0021_368: std::sync::OnceLock<WALL0021_368_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0021_368_get() -> &'static TemplateTypeClass {
    &WALL0021_368.get_or_init(|| unsafe { __static_init_WALL0021_368() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0021_368_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0021_368.get_or_init(|| unsafe { __static_init_WALL0021_368() });
    &mut (*(cell as *const WALL0021_368_SyncCell<TemplateTypeClass> as *mut WALL0021_368_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0022_369_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0022_369_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0022_369_SyncCell<T> {}
unsafe impl<T> Send for WALL0022_369_SyncCell<T> {}

unsafe fn __static_init_WALL0022_369() -> WALL0022_369_SyncCell<TemplateTypeClass> {
    WALL0022_369_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0022,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0022".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0022_369: std::sync::OnceLock<WALL0022_369_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0022_369_get() -> &'static TemplateTypeClass {
    &WALL0022_369.get_or_init(|| unsafe { __static_init_WALL0022_369() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0022_369_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0022_369.get_or_init(|| unsafe { __static_init_WALL0022_369() });
    &mut (*(cell as *const WALL0022_369_SyncCell<TemplateTypeClass> as *mut WALL0022_369_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0023_370_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0023_370_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0023_370_SyncCell<T> {}
unsafe impl<T> Send for WALL0023_370_SyncCell<T> {}

unsafe fn __static_init_WALL0023_370() -> WALL0023_370_SyncCell<TemplateTypeClass> {
    WALL0023_370_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0023,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0023".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0023_370: std::sync::OnceLock<WALL0023_370_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0023_370_get() -> &'static TemplateTypeClass {
    &WALL0023_370.get_or_init(|| unsafe { __static_init_WALL0023_370() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0023_370_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0023_370.get_or_init(|| unsafe { __static_init_WALL0023_370() });
    &mut (*(cell as *const WALL0023_370_SyncCell<TemplateTypeClass> as *mut WALL0023_370_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0024_371_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0024_371_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0024_371_SyncCell<T> {}
unsafe impl<T> Send for WALL0024_371_SyncCell<T> {}

unsafe fn __static_init_WALL0024_371() -> WALL0024_371_SyncCell<TemplateTypeClass> {
    WALL0024_371_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0024,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0024".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0024_371: std::sync::OnceLock<WALL0024_371_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0024_371_get() -> &'static TemplateTypeClass {
    &WALL0024_371.get_or_init(|| unsafe { __static_init_WALL0024_371() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0024_371_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0024_371.get_or_init(|| unsafe { __static_init_WALL0024_371() });
    &mut (*(cell as *const WALL0024_371_SyncCell<TemplateTypeClass> as *mut WALL0024_371_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0025_372_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0025_372_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0025_372_SyncCell<T> {}
unsafe impl<T> Send for WALL0025_372_SyncCell<T> {}

unsafe fn __static_init_WALL0025_372() -> WALL0025_372_SyncCell<TemplateTypeClass> {
    WALL0025_372_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0025,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0025".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0025_372: std::sync::OnceLock<WALL0025_372_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0025_372_get() -> &'static TemplateTypeClass {
    &WALL0025_372.get_or_init(|| unsafe { __static_init_WALL0025_372() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0025_372_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0025_372.get_or_init(|| unsafe { __static_init_WALL0025_372() });
    &mut (*(cell as *const WALL0025_372_SyncCell<TemplateTypeClass> as *mut WALL0025_372_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0026_373_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0026_373_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0026_373_SyncCell<T> {}
unsafe impl<T> Send for WALL0026_373_SyncCell<T> {}

unsafe fn __static_init_WALL0026_373() -> WALL0026_373_SyncCell<TemplateTypeClass> {
    WALL0026_373_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0026,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0026".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0026_373: std::sync::OnceLock<WALL0026_373_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0026_373_get() -> &'static TemplateTypeClass {
    &WALL0026_373.get_or_init(|| unsafe { __static_init_WALL0026_373() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0026_373_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0026_373.get_or_init(|| unsafe { __static_init_WALL0026_373() });
    &mut (*(cell as *const WALL0026_373_SyncCell<TemplateTypeClass> as *mut WALL0026_373_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0027_374_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0027_374_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0027_374_SyncCell<T> {}
unsafe impl<T> Send for WALL0027_374_SyncCell<T> {}

unsafe fn __static_init_WALL0027_374() -> WALL0027_374_SyncCell<TemplateTypeClass> {
    WALL0027_374_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0027,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0027".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0027_374: std::sync::OnceLock<WALL0027_374_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0027_374_get() -> &'static TemplateTypeClass {
    &WALL0027_374.get_or_init(|| unsafe { __static_init_WALL0027_374() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0027_374_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0027_374.get_or_init(|| unsafe { __static_init_WALL0027_374() });
    &mut (*(cell as *const WALL0027_374_SyncCell<TemplateTypeClass> as *mut WALL0027_374_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0028_375_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0028_375_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0028_375_SyncCell<T> {}
unsafe impl<T> Send for WALL0028_375_SyncCell<T> {}

unsafe fn __static_init_WALL0028_375() -> WALL0028_375_SyncCell<TemplateTypeClass> {
    WALL0028_375_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0028,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0028".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0028_375: std::sync::OnceLock<WALL0028_375_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0028_375_get() -> &'static TemplateTypeClass {
    &WALL0028_375.get_or_init(|| unsafe { __static_init_WALL0028_375() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0028_375_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0028_375.get_or_init(|| unsafe { __static_init_WALL0028_375() });
    &mut (*(cell as *const WALL0028_375_SyncCell<TemplateTypeClass> as *mut WALL0028_375_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0029_376_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0029_376_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0029_376_SyncCell<T> {}
unsafe impl<T> Send for WALL0029_376_SyncCell<T> {}

unsafe fn __static_init_WALL0029_376() -> WALL0029_376_SyncCell<TemplateTypeClass> {
    WALL0029_376_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0029,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0029".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0029_376: std::sync::OnceLock<WALL0029_376_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0029_376_get() -> &'static TemplateTypeClass {
    &WALL0029_376.get_or_init(|| unsafe { __static_init_WALL0029_376() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0029_376_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0029_376.get_or_init(|| unsafe { __static_init_WALL0029_376() });
    &mut (*(cell as *const WALL0029_376_SyncCell<TemplateTypeClass> as *mut WALL0029_376_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0030_377_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0030_377_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0030_377_SyncCell<T> {}
unsafe impl<T> Send for WALL0030_377_SyncCell<T> {}

unsafe fn __static_init_WALL0030_377() -> WALL0030_377_SyncCell<TemplateTypeClass> {
    WALL0030_377_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0030,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0030".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0030_377: std::sync::OnceLock<WALL0030_377_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0030_377_get() -> &'static TemplateTypeClass {
    &WALL0030_377.get_or_init(|| unsafe { __static_init_WALL0030_377() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0030_377_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0030_377.get_or_init(|| unsafe { __static_init_WALL0030_377() });
    &mut (*(cell as *const WALL0030_377_SyncCell<TemplateTypeClass> as *mut WALL0030_377_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0031_378_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0031_378_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0031_378_SyncCell<T> {}
unsafe impl<T> Send for WALL0031_378_SyncCell<T> {}

unsafe fn __static_init_WALL0031_378() -> WALL0031_378_SyncCell<TemplateTypeClass> {
    WALL0031_378_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0031,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0031".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0031_378: std::sync::OnceLock<WALL0031_378_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0031_378_get() -> &'static TemplateTypeClass {
    &WALL0031_378.get_or_init(|| unsafe { __static_init_WALL0031_378() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0031_378_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0031_378.get_or_init(|| unsafe { __static_init_WALL0031_378() });
    &mut (*(cell as *const WALL0031_378_SyncCell<TemplateTypeClass> as *mut WALL0031_378_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0032_379_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0032_379_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0032_379_SyncCell<T> {}
unsafe impl<T> Send for WALL0032_379_SyncCell<T> {}

unsafe fn __static_init_WALL0032_379() -> WALL0032_379_SyncCell<TemplateTypeClass> {
    WALL0032_379_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0032,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0032".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0032_379: std::sync::OnceLock<WALL0032_379_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0032_379_get() -> &'static TemplateTypeClass {
    &WALL0032_379.get_or_init(|| unsafe { __static_init_WALL0032_379() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0032_379_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0032_379.get_or_init(|| unsafe { __static_init_WALL0032_379() });
    &mut (*(cell as *const WALL0032_379_SyncCell<TemplateTypeClass> as *mut WALL0032_379_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0033_380_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0033_380_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0033_380_SyncCell<T> {}
unsafe impl<T> Send for WALL0033_380_SyncCell<T> {}

unsafe fn __static_init_WALL0033_380() -> WALL0033_380_SyncCell<TemplateTypeClass> {
    WALL0033_380_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0033,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0033".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0033_380: std::sync::OnceLock<WALL0033_380_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0033_380_get() -> &'static TemplateTypeClass {
    &WALL0033_380.get_or_init(|| unsafe { __static_init_WALL0033_380() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0033_380_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0033_380.get_or_init(|| unsafe { __static_init_WALL0033_380() });
    &mut (*(cell as *const WALL0033_380_SyncCell<TemplateTypeClass> as *mut WALL0033_380_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0034_381_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0034_381_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0034_381_SyncCell<T> {}
unsafe impl<T> Send for WALL0034_381_SyncCell<T> {}

unsafe fn __static_init_WALL0034_381() -> WALL0034_381_SyncCell<TemplateTypeClass> {
    WALL0034_381_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0034,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0034".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0034_381: std::sync::OnceLock<WALL0034_381_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0034_381_get() -> &'static TemplateTypeClass {
    &WALL0034_381.get_or_init(|| unsafe { __static_init_WALL0034_381() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0034_381_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0034_381.get_or_init(|| unsafe { __static_init_WALL0034_381() });
    &mut (*(cell as *const WALL0034_381_SyncCell<TemplateTypeClass> as *mut WALL0034_381_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0035_382_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0035_382_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0035_382_SyncCell<T> {}
unsafe impl<T> Send for WALL0035_382_SyncCell<T> {}

unsafe fn __static_init_WALL0035_382() -> WALL0035_382_SyncCell<TemplateTypeClass> {
    WALL0035_382_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0035,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0035".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0035_382: std::sync::OnceLock<WALL0035_382_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0035_382_get() -> &'static TemplateTypeClass {
    &WALL0035_382.get_or_init(|| unsafe { __static_init_WALL0035_382() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0035_382_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0035_382.get_or_init(|| unsafe { __static_init_WALL0035_382() });
    &mut (*(cell as *const WALL0035_382_SyncCell<TemplateTypeClass> as *mut WALL0035_382_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0036_383_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0036_383_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0036_383_SyncCell<T> {}
unsafe impl<T> Send for WALL0036_383_SyncCell<T> {}

unsafe fn __static_init_WALL0036_383() -> WALL0036_383_SyncCell<TemplateTypeClass> {
    WALL0036_383_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0036,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0036".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0036_383: std::sync::OnceLock<WALL0036_383_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0036_383_get() -> &'static TemplateTypeClass {
    &WALL0036_383.get_or_init(|| unsafe { __static_init_WALL0036_383() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0036_383_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0036_383.get_or_init(|| unsafe { __static_init_WALL0036_383() });
    &mut (*(cell as *const WALL0036_383_SyncCell<TemplateTypeClass> as *mut WALL0036_383_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0037_384_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0037_384_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0037_384_SyncCell<T> {}
unsafe impl<T> Send for WALL0037_384_SyncCell<T> {}

unsafe fn __static_init_WALL0037_384() -> WALL0037_384_SyncCell<TemplateTypeClass> {
    WALL0037_384_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0037,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0037".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0037_384: std::sync::OnceLock<WALL0037_384_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0037_384_get() -> &'static TemplateTypeClass {
    &WALL0037_384.get_or_init(|| unsafe { __static_init_WALL0037_384() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0037_384_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0037_384.get_or_init(|| unsafe { __static_init_WALL0037_384() });
    &mut (*(cell as *const WALL0037_384_SyncCell<TemplateTypeClass> as *mut WALL0037_384_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0038_385_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0038_385_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0038_385_SyncCell<T> {}
unsafe impl<T> Send for WALL0038_385_SyncCell<T> {}

unsafe fn __static_init_WALL0038_385() -> WALL0038_385_SyncCell<TemplateTypeClass> {
    WALL0038_385_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0038,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0038".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0038_385: std::sync::OnceLock<WALL0038_385_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0038_385_get() -> &'static TemplateTypeClass {
    &WALL0038_385.get_or_init(|| unsafe { __static_init_WALL0038_385() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0038_385_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0038_385.get_or_init(|| unsafe { __static_init_WALL0038_385() });
    &mut (*(cell as *const WALL0038_385_SyncCell<TemplateTypeClass> as *mut WALL0038_385_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0039_386_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0039_386_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0039_386_SyncCell<T> {}
unsafe impl<T> Send for WALL0039_386_SyncCell<T> {}

unsafe fn __static_init_WALL0039_386() -> WALL0039_386_SyncCell<TemplateTypeClass> {
    WALL0039_386_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0039,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0039".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0039_386: std::sync::OnceLock<WALL0039_386_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0039_386_get() -> &'static TemplateTypeClass {
    &WALL0039_386.get_or_init(|| unsafe { __static_init_WALL0039_386() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0039_386_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0039_386.get_or_init(|| unsafe { __static_init_WALL0039_386() });
    &mut (*(cell as *const WALL0039_386_SyncCell<TemplateTypeClass> as *mut WALL0039_386_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0040_387_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0040_387_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0040_387_SyncCell<T> {}
unsafe impl<T> Send for WALL0040_387_SyncCell<T> {}

unsafe fn __static_init_WALL0040_387() -> WALL0040_387_SyncCell<TemplateTypeClass> {
    WALL0040_387_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0040,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0040".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0040_387: std::sync::OnceLock<WALL0040_387_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0040_387_get() -> &'static TemplateTypeClass {
    &WALL0040_387.get_or_init(|| unsafe { __static_init_WALL0040_387() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0040_387_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0040_387.get_or_init(|| unsafe { __static_init_WALL0040_387() });
    &mut (*(cell as *const WALL0040_387_SyncCell<TemplateTypeClass> as *mut WALL0040_387_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0041_388_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0041_388_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0041_388_SyncCell<T> {}
unsafe impl<T> Send for WALL0041_388_SyncCell<T> {}

unsafe fn __static_init_WALL0041_388() -> WALL0041_388_SyncCell<TemplateTypeClass> {
    WALL0041_388_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0041,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0041".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0041_388: std::sync::OnceLock<WALL0041_388_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0041_388_get() -> &'static TemplateTypeClass {
    &WALL0041_388.get_or_init(|| unsafe { __static_init_WALL0041_388() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0041_388_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0041_388.get_or_init(|| unsafe { __static_init_WALL0041_388() });
    &mut (*(cell as *const WALL0041_388_SyncCell<TemplateTypeClass> as *mut WALL0041_388_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0042_389_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0042_389_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0042_389_SyncCell<T> {}
unsafe impl<T> Send for WALL0042_389_SyncCell<T> {}

unsafe fn __static_init_WALL0042_389() -> WALL0042_389_SyncCell<TemplateTypeClass> {
    WALL0042_389_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0042,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0042".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0042_389: std::sync::OnceLock<WALL0042_389_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0042_389_get() -> &'static TemplateTypeClass {
    &WALL0042_389.get_or_init(|| unsafe { __static_init_WALL0042_389() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0042_389_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0042_389.get_or_init(|| unsafe { __static_init_WALL0042_389() });
    &mut (*(cell as *const WALL0042_389_SyncCell<TemplateTypeClass> as *mut WALL0042_389_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0043_390_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0043_390_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0043_390_SyncCell<T> {}
unsafe impl<T> Send for WALL0043_390_SyncCell<T> {}

unsafe fn __static_init_WALL0043_390() -> WALL0043_390_SyncCell<TemplateTypeClass> {
    WALL0043_390_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0043,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0043".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0043_390: std::sync::OnceLock<WALL0043_390_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0043_390_get() -> &'static TemplateTypeClass {
    &WALL0043_390.get_or_init(|| unsafe { __static_init_WALL0043_390() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0043_390_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0043_390.get_or_init(|| unsafe { __static_init_WALL0043_390() });
    &mut (*(cell as *const WALL0043_390_SyncCell<TemplateTypeClass> as *mut WALL0043_390_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0044_391_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0044_391_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0044_391_SyncCell<T> {}
unsafe impl<T> Send for WALL0044_391_SyncCell<T> {}

unsafe fn __static_init_WALL0044_391() -> WALL0044_391_SyncCell<TemplateTypeClass> {
    WALL0044_391_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0044,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0044".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0044_391: std::sync::OnceLock<WALL0044_391_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0044_391_get() -> &'static TemplateTypeClass {
    &WALL0044_391.get_or_init(|| unsafe { __static_init_WALL0044_391() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0044_391_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0044_391.get_or_init(|| unsafe { __static_init_WALL0044_391() });
    &mut (*(cell as *const WALL0044_391_SyncCell<TemplateTypeClass> as *mut WALL0044_391_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0045_392_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0045_392_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0045_392_SyncCell<T> {}
unsafe impl<T> Send for WALL0045_392_SyncCell<T> {}

unsafe fn __static_init_WALL0045_392() -> WALL0045_392_SyncCell<TemplateTypeClass> {
    WALL0045_392_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0045,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0045".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0045_392: std::sync::OnceLock<WALL0045_392_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0045_392_get() -> &'static TemplateTypeClass {
    &WALL0045_392.get_or_init(|| unsafe { __static_init_WALL0045_392() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0045_392_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0045_392.get_or_init(|| unsafe { __static_init_WALL0045_392() });
    &mut (*(cell as *const WALL0045_392_SyncCell<TemplateTypeClass> as *mut WALL0045_392_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0046_393_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0046_393_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0046_393_SyncCell<T> {}
unsafe impl<T> Send for WALL0046_393_SyncCell<T> {}

unsafe fn __static_init_WALL0046_393() -> WALL0046_393_SyncCell<TemplateTypeClass> {
    WALL0046_393_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0046,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0046".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0046_393: std::sync::OnceLock<WALL0046_393_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0046_393_get() -> &'static TemplateTypeClass {
    &WALL0046_393.get_or_init(|| unsafe { __static_init_WALL0046_393() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0046_393_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0046_393.get_or_init(|| unsafe { __static_init_WALL0046_393() });
    &mut (*(cell as *const WALL0046_393_SyncCell<TemplateTypeClass> as *mut WALL0046_393_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0047_394_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0047_394_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0047_394_SyncCell<T> {}
unsafe impl<T> Send for WALL0047_394_SyncCell<T> {}

unsafe fn __static_init_WALL0047_394() -> WALL0047_394_SyncCell<TemplateTypeClass> {
    WALL0047_394_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0047,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0047".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0047_394: std::sync::OnceLock<WALL0047_394_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0047_394_get() -> &'static TemplateTypeClass {
    &WALL0047_394.get_or_init(|| unsafe { __static_init_WALL0047_394() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0047_394_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0047_394.get_or_init(|| unsafe { __static_init_WALL0047_394() });
    &mut (*(cell as *const WALL0047_394_SyncCell<TemplateTypeClass> as *mut WALL0047_394_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0048_395_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0048_395_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0048_395_SyncCell<T> {}
unsafe impl<T> Send for WALL0048_395_SyncCell<T> {}

unsafe fn __static_init_WALL0048_395() -> WALL0048_395_SyncCell<TemplateTypeClass> {
    WALL0048_395_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0048,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0048".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0048_395: std::sync::OnceLock<WALL0048_395_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0048_395_get() -> &'static TemplateTypeClass {
    &WALL0048_395.get_or_init(|| unsafe { __static_init_WALL0048_395() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0048_395_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0048_395.get_or_init(|| unsafe { __static_init_WALL0048_395() });
    &mut (*(cell as *const WALL0048_395_SyncCell<TemplateTypeClass> as *mut WALL0048_395_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WALL0049_396_SyncCell<T>(T);
impl<T> std::ops::Deref for WALL0049_396_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WALL0049_396_SyncCell<T> {}
unsafe impl<T> Send for WALL0049_396_SyncCell<T> {}

unsafe fn __static_init_WALL0049_396() -> WALL0049_396_SyncCell<TemplateTypeClass> {
    WALL0049_396_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WALL0049,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"WALL0049".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WALL0049_396: std::sync::OnceLock<WALL0049_396_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WALL0049_396_get() -> &'static TemplateTypeClass {
    &WALL0049_396.get_or_init(|| unsafe { __static_init_WALL0049_396() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WALL0049_396_get_mut() -> &'static mut TemplateTypeClass {
    let cell = WALL0049_396.get_or_init(|| unsafe { __static_init_WALL0049_396() });
    &mut (*(cell as *const WALL0049_396_SyncCell<TemplateTypeClass> as *mut WALL0049_396_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0001_397_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0001_397_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0001_397_SyncCell<T> {}
unsafe impl<T> Send for Xtra0001_397_SyncCell<T> {}

unsafe fn __static_init_Xtra0001_397() -> Xtra0001_397_SyncCell<TemplateTypeClass> {
    Xtra0001_397_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0001,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0001".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0001_397: std::sync::OnceLock<Xtra0001_397_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0001_397_get() -> &'static TemplateTypeClass {
    &Xtra0001_397.get_or_init(|| unsafe { __static_init_Xtra0001_397() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0001_397_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0001_397.get_or_init(|| unsafe { __static_init_Xtra0001_397() });
    &mut (*(cell as *const Xtra0001_397_SyncCell<TemplateTypeClass> as *mut Xtra0001_397_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0002_398_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0002_398_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0002_398_SyncCell<T> {}
unsafe impl<T> Send for Xtra0002_398_SyncCell<T> {}

unsafe fn __static_init_Xtra0002_398() -> Xtra0002_398_SyncCell<TemplateTypeClass> {
    Xtra0002_398_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0002,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0002".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0002_398: std::sync::OnceLock<Xtra0002_398_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0002_398_get() -> &'static TemplateTypeClass {
    &Xtra0002_398.get_or_init(|| unsafe { __static_init_Xtra0002_398() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0002_398_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0002_398.get_or_init(|| unsafe { __static_init_Xtra0002_398() });
    &mut (*(cell as *const Xtra0002_398_SyncCell<TemplateTypeClass> as *mut Xtra0002_398_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0003_399_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0003_399_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0003_399_SyncCell<T> {}
unsafe impl<T> Send for Xtra0003_399_SyncCell<T> {}

unsafe fn __static_init_Xtra0003_399() -> Xtra0003_399_SyncCell<TemplateTypeClass> {
    Xtra0003_399_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0003,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0003".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0003_399: std::sync::OnceLock<Xtra0003_399_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0003_399_get() -> &'static TemplateTypeClass {
    &Xtra0003_399.get_or_init(|| unsafe { __static_init_Xtra0003_399() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0003_399_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0003_399.get_or_init(|| unsafe { __static_init_Xtra0003_399() });
    &mut (*(cell as *const Xtra0003_399_SyncCell<TemplateTypeClass> as *mut Xtra0003_399_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0004_400_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0004_400_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0004_400_SyncCell<T> {}
unsafe impl<T> Send for Xtra0004_400_SyncCell<T> {}

unsafe fn __static_init_Xtra0004_400() -> Xtra0004_400_SyncCell<TemplateTypeClass> {
    Xtra0004_400_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0004,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0004".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0004_400: std::sync::OnceLock<Xtra0004_400_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0004_400_get() -> &'static TemplateTypeClass {
    &Xtra0004_400.get_or_init(|| unsafe { __static_init_Xtra0004_400() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0004_400_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0004_400.get_or_init(|| unsafe { __static_init_Xtra0004_400() });
    &mut (*(cell as *const Xtra0004_400_SyncCell<TemplateTypeClass> as *mut Xtra0004_400_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0005_401_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0005_401_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0005_401_SyncCell<T> {}
unsafe impl<T> Send for Xtra0005_401_SyncCell<T> {}

unsafe fn __static_init_Xtra0005_401() -> Xtra0005_401_SyncCell<TemplateTypeClass> {
    Xtra0005_401_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0005,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0005".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0005_401: std::sync::OnceLock<Xtra0005_401_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0005_401_get() -> &'static TemplateTypeClass {
    &Xtra0005_401.get_or_init(|| unsafe { __static_init_Xtra0005_401() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0005_401_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0005_401.get_or_init(|| unsafe { __static_init_Xtra0005_401() });
    &mut (*(cell as *const Xtra0005_401_SyncCell<TemplateTypeClass> as *mut Xtra0005_401_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0006_402_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0006_402_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0006_402_SyncCell<T> {}
unsafe impl<T> Send for Xtra0006_402_SyncCell<T> {}

unsafe fn __static_init_Xtra0006_402() -> Xtra0006_402_SyncCell<TemplateTypeClass> {
    Xtra0006_402_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0006,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0006".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0006_402: std::sync::OnceLock<Xtra0006_402_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0006_402_get() -> &'static TemplateTypeClass {
    &Xtra0006_402.get_or_init(|| unsafe { __static_init_Xtra0006_402() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0006_402_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0006_402.get_or_init(|| unsafe { __static_init_Xtra0006_402() });
    &mut (*(cell as *const Xtra0006_402_SyncCell<TemplateTypeClass> as *mut Xtra0006_402_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0007_403_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0007_403_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0007_403_SyncCell<T> {}
unsafe impl<T> Send for Xtra0007_403_SyncCell<T> {}

unsafe fn __static_init_Xtra0007_403() -> Xtra0007_403_SyncCell<TemplateTypeClass> {
    Xtra0007_403_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0007,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0007".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0007_403: std::sync::OnceLock<Xtra0007_403_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0007_403_get() -> &'static TemplateTypeClass {
    &Xtra0007_403.get_or_init(|| unsafe { __static_init_Xtra0007_403() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0007_403_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0007_403.get_or_init(|| unsafe { __static_init_Xtra0007_403() });
    &mut (*(cell as *const Xtra0007_403_SyncCell<TemplateTypeClass> as *mut Xtra0007_403_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0008_404_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0008_404_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0008_404_SyncCell<T> {}
unsafe impl<T> Send for Xtra0008_404_SyncCell<T> {}

unsafe fn __static_init_Xtra0008_404() -> Xtra0008_404_SyncCell<TemplateTypeClass> {
    Xtra0008_404_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0008,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0008".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0008_404: std::sync::OnceLock<Xtra0008_404_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0008_404_get() -> &'static TemplateTypeClass {
    &Xtra0008_404.get_or_init(|| unsafe { __static_init_Xtra0008_404() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0008_404_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0008_404.get_or_init(|| unsafe { __static_init_Xtra0008_404() });
    &mut (*(cell as *const Xtra0008_404_SyncCell<TemplateTypeClass> as *mut Xtra0008_404_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0009_405_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0009_405_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0009_405_SyncCell<T> {}
unsafe impl<T> Send for Xtra0009_405_SyncCell<T> {}

unsafe fn __static_init_Xtra0009_405() -> Xtra0009_405_SyncCell<TemplateTypeClass> {
    Xtra0009_405_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0009,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0009".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0009_405: std::sync::OnceLock<Xtra0009_405_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0009_405_get() -> &'static TemplateTypeClass {
    &Xtra0009_405.get_or_init(|| unsafe { __static_init_Xtra0009_405() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0009_405_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0009_405.get_or_init(|| unsafe { __static_init_Xtra0009_405() });
    &mut (*(cell as *const Xtra0009_405_SyncCell<TemplateTypeClass> as *mut Xtra0009_405_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0010_406_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0010_406_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0010_406_SyncCell<T> {}
unsafe impl<T> Send for Xtra0010_406_SyncCell<T> {}

unsafe fn __static_init_Xtra0010_406() -> Xtra0010_406_SyncCell<TemplateTypeClass> {
    Xtra0010_406_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0010,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0010".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0010_406: std::sync::OnceLock<Xtra0010_406_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0010_406_get() -> &'static TemplateTypeClass {
    &Xtra0010_406.get_or_init(|| unsafe { __static_init_Xtra0010_406() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0010_406_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0010_406.get_or_init(|| unsafe { __static_init_Xtra0010_406() });
    &mut (*(cell as *const Xtra0010_406_SyncCell<TemplateTypeClass> as *mut Xtra0010_406_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0011_407_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0011_407_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0011_407_SyncCell<T> {}
unsafe impl<T> Send for Xtra0011_407_SyncCell<T> {}

unsafe fn __static_init_Xtra0011_407() -> Xtra0011_407_SyncCell<TemplateTypeClass> {
    Xtra0011_407_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0011,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0011".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0011_407: std::sync::OnceLock<Xtra0011_407_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0011_407_get() -> &'static TemplateTypeClass {
    &Xtra0011_407.get_or_init(|| unsafe { __static_init_Xtra0011_407() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0011_407_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0011_407.get_or_init(|| unsafe { __static_init_Xtra0011_407() });
    &mut (*(cell as *const Xtra0011_407_SyncCell<TemplateTypeClass> as *mut Xtra0011_407_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0012_408_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0012_408_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0012_408_SyncCell<T> {}
unsafe impl<T> Send for Xtra0012_408_SyncCell<T> {}

unsafe fn __static_init_Xtra0012_408() -> Xtra0012_408_SyncCell<TemplateTypeClass> {
    Xtra0012_408_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0012,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0012".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0012_408: std::sync::OnceLock<Xtra0012_408_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0012_408_get() -> &'static TemplateTypeClass {
    &Xtra0012_408.get_or_init(|| unsafe { __static_init_Xtra0012_408() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0012_408_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0012_408.get_or_init(|| unsafe { __static_init_Xtra0012_408() });
    &mut (*(cell as *const Xtra0012_408_SyncCell<TemplateTypeClass> as *mut Xtra0012_408_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0013_409_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0013_409_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0013_409_SyncCell<T> {}
unsafe impl<T> Send for Xtra0013_409_SyncCell<T> {}

unsafe fn __static_init_Xtra0013_409() -> Xtra0013_409_SyncCell<TemplateTypeClass> {
    Xtra0013_409_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0013,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0013".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0013_409: std::sync::OnceLock<Xtra0013_409_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0013_409_get() -> &'static TemplateTypeClass {
    &Xtra0013_409.get_or_init(|| unsafe { __static_init_Xtra0013_409() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0013_409_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0013_409.get_or_init(|| unsafe { __static_init_Xtra0013_409() });
    &mut (*(cell as *const Xtra0013_409_SyncCell<TemplateTypeClass> as *mut Xtra0013_409_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0014_410_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0014_410_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0014_410_SyncCell<T> {}
unsafe impl<T> Send for Xtra0014_410_SyncCell<T> {}

unsafe fn __static_init_Xtra0014_410() -> Xtra0014_410_SyncCell<TemplateTypeClass> {
    Xtra0014_410_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0014,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0014".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0014_410: std::sync::OnceLock<Xtra0014_410_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0014_410_get() -> &'static TemplateTypeClass {
    &Xtra0014_410.get_or_init(|| unsafe { __static_init_Xtra0014_410() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0014_410_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0014_410.get_or_init(|| unsafe { __static_init_Xtra0014_410() });
    &mut (*(cell as *const Xtra0014_410_SyncCell<TemplateTypeClass> as *mut Xtra0014_410_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0015_411_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0015_411_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0015_411_SyncCell<T> {}
unsafe impl<T> Send for Xtra0015_411_SyncCell<T> {}

unsafe fn __static_init_Xtra0015_411() -> Xtra0015_411_SyncCell<TemplateTypeClass> {
    Xtra0015_411_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0015,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0015".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0015_411: std::sync::OnceLock<Xtra0015_411_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0015_411_get() -> &'static TemplateTypeClass {
    &Xtra0015_411.get_or_init(|| unsafe { __static_init_Xtra0015_411() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0015_411_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0015_411.get_or_init(|| unsafe { __static_init_Xtra0015_411() });
    &mut (*(cell as *const Xtra0015_411_SyncCell<TemplateTypeClass> as *mut Xtra0015_411_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Xtra0016_412_SyncCell<T>(T);
impl<T> std::ops::Deref for Xtra0016_412_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Xtra0016_412_SyncCell<T> {}
unsafe impl<T> Send for Xtra0016_412_SyncCell<T> {}

unsafe fn __static_init_Xtra0016_412() -> Xtra0016_412_SyncCell<TemplateTypeClass> {
    Xtra0016_412_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_XTRA0016,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                c"XTRA0016".as_ptr(),
                464,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Xtra0016_412: std::sync::OnceLock<Xtra0016_412_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Xtra0016_412_get() -> &'static TemplateTypeClass {
    &Xtra0016_412.get_or_init(|| unsafe { __static_init_Xtra0016_412() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Xtra0016_412_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Xtra0016_412.get_or_init(|| unsafe { __static_init_Xtra0016_412() });
    &mut (*(cell as *const Xtra0016_412_SyncCell<TemplateTypeClass> as *mut Xtra0016_412_SyncCell<TemplateTypeClass>)).0
}

pub unsafe fn _Watcom_Ugh_Hack_413() {
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road37_50_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road38_51_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road39_52_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road40_53_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road41_54_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road42_55_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road43_56_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough01_251_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough02_252_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough03_253_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough04_254_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough05_255_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough06_256_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough07_257_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough08_258_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough09_259_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough10_260_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Rough11_261_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road44_57_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Road45_58_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River14_183_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *River15_184_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *RiverCliff01_262_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *RiverCliff02_263_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *RiverCliff03_264_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *RiverCliff04_265_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1a_200_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1b_201_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1c_202_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2a_204_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2b_205_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2c_206_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3a_207_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3b_208_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3c_209_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3d_210_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3e_211_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge3f_212_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F01_266_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F02_267_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F03_268_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F04_269_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F05_270_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *F06_271_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0001_272_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0002_273_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0003_274_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0004_275_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0005_276_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0006_277_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0007_278_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0008_279_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0009_280_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0010_281_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0011_282_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0012_283_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0013_284_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0014_285_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *ARRO0015_286_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0001_287_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0002_288_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0003_289_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0004_290_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0005_291_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0006_292_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *FLOR0007_293_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GFLR0001_294_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GFLR0002_295_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GFLR0003_296_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GFLR0004_297_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GFLR0005_298_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0001_299_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0002_300_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0003_301_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0004_302_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0005_303_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0006_304_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0007_305_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0008_306_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0009_307_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0010_308_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *GSTR0011_309_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0001_310_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0002_311_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0003_312_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0004_313_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0005_314_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0006_315_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0007_316_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0008_317_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0009_318_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0010_319_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0011_320_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0012_321_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0013_322_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0014_323_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0015_324_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0016_325_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0017_326_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0018_327_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0019_328_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0020_329_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0021_330_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0022_331_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0023_332_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0024_333_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0025_334_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0026_335_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *LWAL0027_336_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0001_337_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0002_338_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0003_339_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0004_340_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0005_341_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0006_342_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0007_343_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0008_344_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0009_345_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0010_346_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *STRP0011_347_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0001_348_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0002_349_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0003_350_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0004_351_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0005_352_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0006_353_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0007_354_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0008_355_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0009_356_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0010_357_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0011_358_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0012_359_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0013_360_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0014_361_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0015_362_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0016_363_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0017_364_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0018_365_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0019_366_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0020_367_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0021_368_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0022_369_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0023_370_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0024_371_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0025_372_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0026_373_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0027_374_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0028_375_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0029_376_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0030_377_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0031_378_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0032_379_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0033_380_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0034_381_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0035_382_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0036_383_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0037_384_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0038_385_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0039_386_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0040_387_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0041_388_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0042_389_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0043_390_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0044_391_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0045_392_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0046_393_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0047_394_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0048_395_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *WALL0049_396_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1h_193_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2h_197_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1ax_199_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2ax_203_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge1x_191_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Bridge2x_195_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0001_397_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0002_398_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0003_399_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0004_400_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0005_401_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0006_402_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0007_403_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0008_404_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0009_405_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0010_406_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0011_407_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0012_408_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0013_409_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0014_410_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0015_411_get_mut();
            let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *Xtra0016_412_get_mut();
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _land_414_SyncCell<T>(T);
impl<T> std::ops::Deref for _land_414_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _land_414_SyncCell<T> {}
unsafe impl<T> Send for _land_414_SyncCell<T> {}

unsafe fn __static_init__land_414() -> _land_414_SyncCell<[LandType; 16]> {
    _land_414_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static _land_414: std::sync::OnceLock<_land_414_SyncCell<[LandType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _land_414_get() -> &'static [LandType; 16] {
    &_land_414.get_or_init(|| unsafe { __static_init__land_414() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _land_414_get_mut() -> &'static mut [LandType; 16] {
    let cell = _land_414.get_or_init(|| unsafe { __static_init__land_414() });
    &mut (*(cell as *const _land_414_SyncCell<[LandType; 16]> as *mut _land_414_SyncCell<[LandType; 16]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _occupy_416_SyncCell<T>(T);
impl<T> std::ops::Deref for _occupy_416_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _occupy_416_SyncCell<T> {}
unsafe impl<T> Send for _occupy_416_SyncCell<T> {}

unsafe fn __static_init__occupy_416() -> _occupy_416_SyncCell<[i16; 109]> {
    _occupy_416_SyncCell(unsafe {  [0_i16; 109] 
    })
}

/// The static, initialised exactly once.
pub static _occupy_416: std::sync::OnceLock<_occupy_416_SyncCell<[i16; 109]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _occupy_416_get() -> &'static [i16; 109] {
    &_occupy_416.get_or_init(|| unsafe { __static_init__occupy_416() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _occupy_416_get_mut() -> &'static mut [i16; 109] {
    let cell = _occupy_416.get_or_init(|| unsafe { __static_init__occupy_416() });
    &mut (*(cell as *const _occupy_416_SyncCell<[i16; 109]> as *mut _occupy_416_SyncCell<[i16; 109]>)).0
}

impl TemplateClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(pos);
        if ((*CdataCreateCalls_7_get_mut()) < (64)) {
            (*CdataCreateType_8_get_mut())
                [(*CdataCreateCalls_7_get_mut()) as usize] =
                (type_ as i32);
            (*CdataCreateCell_9_get_mut())
                [(*CdataCreateCalls_7_get_mut()) as usize] =
                (pos as i32);
        }
        (*CdataCreateCalls_7_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_0_SyncCell<T> {}
unsafe impl<T> Send for Theaters_0_SyncCell<T> {}

unsafe fn __static_init_Theaters_0() -> Theaters_0_SyncCell<[TheaterDataType; 3]> {
    Theaters_0_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_0: std::sync::OnceLock<Theaters_0_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get() -> &'static [TheaterDataType; 3] {
    &Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() });
    &mut (*(cell as *const Theaters_0_SyncCell<[TheaterDataType; 3]> as *mut Theaters_0_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDATA_MAP_417_SyncCell<T>(T);
impl<T> std::ops::Deref for CDATA_MAP_417_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDATA_MAP_417_SyncCell<T> {}
unsafe impl<T> Send for CDATA_MAP_417_SyncCell<T> {}

unsafe fn __static_init_CDATA_MAP_417() -> CDATA_MAP_417_SyncCell<[u8; 104]> {
    CDATA_MAP_417_SyncCell(unsafe {  [0_u8; 104] 
    })
}

/// The static, initialised exactly once.
pub static CDATA_MAP_417: std::sync::OnceLock<CDATA_MAP_417_SyncCell<[u8; 104]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDATA_MAP_417_get() -> &'static [u8; 104] {
    &CDATA_MAP_417.get_or_init(|| unsafe { __static_init_CDATA_MAP_417() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDATA_MAP_417_get_mut() -> &'static mut [u8; 104] {
    let cell = CDATA_MAP_417.get_or_init(|| unsafe { __static_init_CDATA_MAP_417() });
    &mut (*(cell as *const CDATA_MAP_417_SyncCell<[u8; 104]> as *mut CDATA_MAP_417_SyncCell<[u8; 104]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDATA_CONTROL_418_SyncCell<T>(T);
impl<T> std::ops::Deref for CDATA_CONTROL_418_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDATA_CONTROL_418_SyncCell<T> {}
unsafe impl<T> Send for CDATA_CONTROL_418_SyncCell<T> {}

unsafe fn __static_init_CDATA_CONTROL_418() -> CDATA_CONTROL_418_SyncCell<[u8; 16]> {
    CDATA_CONTROL_418_SyncCell(unsafe {  [0_u8; 16] 
    })
}

/// The static, initialised exactly once.
pub static CDATA_CONTROL_418: std::sync::OnceLock<CDATA_CONTROL_418_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDATA_CONTROL_418_get() -> &'static [u8; 16] {
    &CDATA_CONTROL_418.get_or_init(|| unsafe { __static_init_CDATA_CONTROL_418() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDATA_CONTROL_418_get_mut() -> &'static mut [u8; 16] {
    let cell = CDATA_CONTROL_418.get_or_init(|| unsafe { __static_init_CDATA_CONTROL_418() });
    &mut (*(cell as *const CDATA_CONTROL_418_SyncCell<[u8; 16]> as *mut CDATA_CONTROL_418_SyncCell<[u8; 16]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypes_11_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypes_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypes_11_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypes_11_SyncCell<T> {}

unsafe fn __static_init_TemplateTypes_11() -> TemplateTypes_11_SyncCell<TemplateHeap> {
    TemplateTypes_11_SyncCell(unsafe { 
        {
            let mut __v: TemplateHeap = std::mem::zeroed();
            for __slot in 0..__v.FreeFlag.len() {
                __v.FreeFlag[__slot] = true;
            }
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTypes_11: std::sync::OnceLock<TemplateTypes_11_SyncCell<TemplateHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_11_get() -> &'static TemplateHeap {
    &TemplateTypes_11.get_or_init(|| unsafe { __static_init_TemplateTypes_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_11_get_mut() -> &'static mut TemplateHeap {
    let cell = TemplateTypes_11.get_or_init(|| unsafe { __static_init_TemplateTypes_11() });
    &mut (*(cell as *const TemplateTypes_11_SyncCell<TemplateHeap> as *mut TemplateTypes_11_SyncCell<TemplateHeap>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataCreateCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataCreateCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataCreateCalls_7_SyncCell<T> {}
unsafe impl<T> Send for CdataCreateCalls_7_SyncCell<T> {}

unsafe fn __static_init_CdataCreateCalls_7() -> CdataCreateCalls_7_SyncCell<i32> {
    CdataCreateCalls_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CdataCreateCalls_7: std::sync::OnceLock<CdataCreateCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateCalls_7_get() -> &'static i32 {
    &CdataCreateCalls_7.get_or_init(|| unsafe { __static_init_CdataCreateCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateCalls_7_get_mut() -> &'static mut i32 {
    let cell = CdataCreateCalls_7.get_or_init(|| unsafe { __static_init_CdataCreateCalls_7() });
    &mut (*(cell as *const CdataCreateCalls_7_SyncCell<i32> as *mut CdataCreateCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataCreateType_8_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataCreateType_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataCreateType_8_SyncCell<T> {}
unsafe impl<T> Send for CdataCreateType_8_SyncCell<T> {}

unsafe fn __static_init_CdataCreateType_8() -> CdataCreateType_8_SyncCell<[i32; 64]> {
    CdataCreateType_8_SyncCell(unsafe {  [0_i32; 64] 
    })
}

/// The static, initialised exactly once.
pub static CdataCreateType_8: std::sync::OnceLock<CdataCreateType_8_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateType_8_get() -> &'static [i32; 64] {
    &CdataCreateType_8.get_or_init(|| unsafe { __static_init_CdataCreateType_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateType_8_get_mut() -> &'static mut [i32; 64] {
    let cell = CdataCreateType_8.get_or_init(|| unsafe { __static_init_CdataCreateType_8() });
    &mut (*(cell as *const CdataCreateType_8_SyncCell<[i32; 64]> as *mut CdataCreateType_8_SyncCell<[i32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataCreateCell_9_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataCreateCell_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataCreateCell_9_SyncCell<T> {}
unsafe impl<T> Send for CdataCreateCell_9_SyncCell<T> {}

unsafe fn __static_init_CdataCreateCell_9() -> CdataCreateCell_9_SyncCell<[i32; 64]> {
    CdataCreateCell_9_SyncCell(unsafe {  [0_i32; 64] 
    })
}

/// The static, initialised exactly once.
pub static CdataCreateCell_9: std::sync::OnceLock<CdataCreateCell_9_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateCell_9_get() -> &'static [i32; 64] {
    &CdataCreateCell_9.get_or_init(|| unsafe { __static_init_CdataCreateCell_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataCreateCell_9_get_mut() -> &'static mut [i32; 64] {
    let cell = CdataCreateCell_9.get_or_init(|| unsafe { __static_init_CdataCreateCell_9() });
    &mut (*(cell as *const CdataCreateCell_9_SyncCell<[i32; 64]> as *mut CdataCreateCell_9_SyncCell<[i32; 64]>)).0
}
pub unsafe fn stricmp_415(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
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
#[derive(Clone, Copy, Default)]
pub struct Rect;
#[derive(Clone, Copy, Default)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    let _ = Empty_12_get();
    let _ = Clear_13_get();
    let _ = Road01_14_get();
    let _ = Road02_15_get();
    let _ = Road03_16_get();
    let _ = Road04_17_get();
    let _ = Road05_18_get();
    let _ = Road06_19_get();
    let _ = Road07_20_get();
    let _ = Road08_21_get();
    let _ = Road09_22_get();
    let _ = Road10_23_get();
    let _ = Road11_24_get();
    let _ = Road12_25_get();
    let _ = Road13_26_get();
    let _ = Road14_27_get();
    let _ = Road15_28_get();
    let _ = Road16_29_get();
    let _ = Road17_30_get();
    let _ = Road18_31_get();
    let _ = Road19_32_get();
    let _ = Road20_33_get();
    let _ = Road21_34_get();
    let _ = Road22_35_get();
    let _ = Road23_36_get();
    let _ = Road24_37_get();
    let _ = Road25_38_get();
    let _ = Road26_39_get();
    let _ = Road27_40_get();
    let _ = Road28_41_get();
    let _ = Road29_42_get();
    let _ = Road30_43_get();
    let _ = Road31_44_get();
    let _ = Road32_45_get();
    let _ = Road33_46_get();
    let _ = Road34_47_get();
    let _ = Road35_48_get();
    let _ = Road36_49_get();
    let _ = Road37_50_get();
    let _ = Road38_51_get();
    let _ = Road39_52_get();
    let _ = Road40_53_get();
    let _ = Road41_54_get();
    let _ = Road42_55_get();
    let _ = Road43_56_get();
    let _ = Road44_57_get();
    let _ = Road45_58_get();
    let _ = Water_59_get();
    let _ = Water2_60_get();
    let _ = Shore01_61_get();
    let _ = Shore02_62_get();
    let _ = Shore03_63_get();
    let _ = Shore04_64_get();
    let _ = Shore05_65_get();
    let _ = Shore06_66_get();
    let _ = Shore07_67_get();
    let _ = Shore08_68_get();
    let _ = Shore09_69_get();
    let _ = Shore10_70_get();
    let _ = Shore11_71_get();
    let _ = Shore12_72_get();
    let _ = Shore13_73_get();
    let _ = Shore14_74_get();
    let _ = Shore15_75_get();
    let _ = Shore16_76_get();
    let _ = Shore17_77_get();
    let _ = Shore18_78_get();
    let _ = Shore19_79_get();
    let _ = Shore20_80_get();
    let _ = Shore21_81_get();
    let _ = Shore22_82_get();
    let _ = Shore23_83_get();
    let _ = Shore24_84_get();
    let _ = Shore25_85_get();
    let _ = Shore26_86_get();
    let _ = Shore27_87_get();
    let _ = Shore28_88_get();
    let _ = Shore29_89_get();
    let _ = Shore30_90_get();
    let _ = Shore31_91_get();
    let _ = Shore32_92_get();
    let _ = Shore33_93_get();
    let _ = Shore34_94_get();
    let _ = Shore35_95_get();
    let _ = Shore36_96_get();
    let _ = Shore37_97_get();
    let _ = Shore38_98_get();
    let _ = Shore39_99_get();
    let _ = Shore40_100_get();
    let _ = Shore41_101_get();
    let _ = Shore42_102_get();
    let _ = Shore43_103_get();
    let _ = Shore44_104_get();
    let _ = Shore45_105_get();
    let _ = Shore46_106_get();
    let _ = Shore47_107_get();
    let _ = Shore48_108_get();
    let _ = Shore49_109_get();
    let _ = Shore50_110_get();
    let _ = Shore51_111_get();
    let _ = Shore52_112_get();
    let _ = Shore53_113_get();
    let _ = Shore54_114_get();
    let _ = Shore55_115_get();
    let _ = Shore56_116_get();
    let _ = Boulder1_117_get();
    let _ = Boulder2_118_get();
    let _ = Boulder3_119_get();
    let _ = Boulder4_120_get();
    let _ = Boulder5_121_get();
    let _ = Boulder6_122_get();
    let _ = Slope01_123_get();
    let _ = Slope02_124_get();
    let _ = Slope03_125_get();
    let _ = Slope04_126_get();
    let _ = Slope05_127_get();
    let _ = Slope06_128_get();
    let _ = Slope07_129_get();
    let _ = Slope08_130_get();
    let _ = Slope09_131_get();
    let _ = Slope10_132_get();
    let _ = Slope11_133_get();
    let _ = Slope12_134_get();
    let _ = Slope13_135_get();
    let _ = Slope14_136_get();
    let _ = Slope15_137_get();
    let _ = Slope16_138_get();
    let _ = Slope17_139_get();
    let _ = Slope18_140_get();
    let _ = Slope19_141_get();
    let _ = Slope20_142_get();
    let _ = Slope21_143_get();
    let _ = Slope22_144_get();
    let _ = Slope23_145_get();
    let _ = Slope24_146_get();
    let _ = Slope25_147_get();
    let _ = Slope26_148_get();
    let _ = Slope27_149_get();
    let _ = Slope28_150_get();
    let _ = Slope29_151_get();
    let _ = Slope30_152_get();
    let _ = Slope31_153_get();
    let _ = Slope32_154_get();
    let _ = Slope33_155_get();
    let _ = Slope34_156_get();
    let _ = Slope35_157_get();
    let _ = Slope36_158_get();
    let _ = Slope37_159_get();
    let _ = Slope38_160_get();
    let _ = Patch01_161_get();
    let _ = Patch02_162_get();
    let _ = Patch03_163_get();
    let _ = Patch04_164_get();
    let _ = Patch07_165_get();
    let _ = Patch08_166_get();
    let _ = Patch13_167_get();
    let _ = Patch14_168_get();
    let _ = Patch15_169_get();
    let _ = River01_170_get();
    let _ = River02_171_get();
    let _ = River03_172_get();
    let _ = River04_173_get();
    let _ = River05_174_get();
    let _ = River06_175_get();
    let _ = River07_176_get();
    let _ = River08_177_get();
    let _ = River09_178_get();
    let _ = River10_179_get();
    let _ = River11_180_get();
    let _ = River12_181_get();
    let _ = River13_182_get();
    let _ = River14_183_get();
    let _ = River15_184_get();
    let _ = Ford1_185_get();
    let _ = Ford2_186_get();
    let _ = Falls1_187_get();
    let _ = Falls1a_188_get();
    let _ = Falls2_189_get();
    let _ = Falls2a_190_get();
    let _ = Bridge1x_191_get();
    let _ = Bridge1_192_get();
    let _ = Bridge1h_193_get();
    let _ = Bridge1d_194_get();
    let _ = Bridge2x_195_get();
    let _ = Bridge2_196_get();
    let _ = Bridge2h_197_get();
    let _ = Bridge2d_198_get();
    let _ = Bridge1ax_199_get();
    let _ = Bridge1a_200_get();
    let _ = Bridge1b_201_get();
    let _ = Bridge1c_202_get();
    let _ = Bridge2ax_203_get();
    let _ = Bridge2a_204_get();
    let _ = Bridge2b_205_get();
    let _ = Bridge2c_206_get();
    let _ = Bridge3a_207_get();
    let _ = Bridge3b_208_get();
    let _ = Bridge3c_209_get();
    let _ = Bridge3d_210_get();
    let _ = Bridge3e_211_get();
    let _ = Bridge3f_212_get();
    let _ = ShoreCliff01_213_get();
    let _ = ShoreCliff02_214_get();
    let _ = ShoreCliff03_215_get();
    let _ = ShoreCliff04_216_get();
    let _ = ShoreCliff05_217_get();
    let _ = ShoreCliff06_218_get();
    let _ = ShoreCliff07_219_get();
    let _ = ShoreCliff08_220_get();
    let _ = ShoreCliff09_221_get();
    let _ = ShoreCliff10_222_get();
    let _ = ShoreCliff11_223_get();
    let _ = ShoreCliff12_224_get();
    let _ = ShoreCliff13_225_get();
    let _ = ShoreCliff14_226_get();
    let _ = ShoreCliff15_227_get();
    let _ = ShoreCliff16_228_get();
    let _ = ShoreCliff17_229_get();
    let _ = ShoreCliff18_230_get();
    let _ = ShoreCliff19_231_get();
    let _ = ShoreCliff20_232_get();
    let _ = ShoreCliff21_233_get();
    let _ = ShoreCliff22_234_get();
    let _ = ShoreCliff23_235_get();
    let _ = ShoreCliff24_236_get();
    let _ = ShoreCliff25_237_get();
    let _ = ShoreCliff26_238_get();
    let _ = ShoreCliff27_239_get();
    let _ = ShoreCliff28_240_get();
    let _ = ShoreCliff29_241_get();
    let _ = ShoreCliff30_242_get();
    let _ = ShoreCliff31_243_get();
    let _ = ShoreCliff32_244_get();
    let _ = ShoreCliff33_245_get();
    let _ = ShoreCliff34_246_get();
    let _ = ShoreCliff35_247_get();
    let _ = ShoreCliff36_248_get();
    let _ = ShoreCliff37_249_get();
    let _ = ShoreCliff38_250_get();
    let _ = Rough01_251_get();
    let _ = Rough02_252_get();
    let _ = Rough03_253_get();
    let _ = Rough04_254_get();
    let _ = Rough05_255_get();
    let _ = Rough06_256_get();
    let _ = Rough07_257_get();
    let _ = Rough08_258_get();
    let _ = Rough09_259_get();
    let _ = Rough10_260_get();
    let _ = Rough11_261_get();
    let _ = RiverCliff01_262_get();
    let _ = RiverCliff02_263_get();
    let _ = RiverCliff03_264_get();
    let _ = RiverCliff04_265_get();
    let _ = F01_266_get();
    let _ = F02_267_get();
    let _ = F03_268_get();
    let _ = F04_269_get();
    let _ = F05_270_get();
    let _ = F06_271_get();
    let _ = ARRO0001_272_get();
    let _ = ARRO0002_273_get();
    let _ = ARRO0003_274_get();
    let _ = ARRO0004_275_get();
    let _ = ARRO0005_276_get();
    let _ = ARRO0006_277_get();
    let _ = ARRO0007_278_get();
    let _ = ARRO0008_279_get();
    let _ = ARRO0009_280_get();
    let _ = ARRO0010_281_get();
    let _ = ARRO0011_282_get();
    let _ = ARRO0012_283_get();
    let _ = ARRO0013_284_get();
    let _ = ARRO0014_285_get();
    let _ = ARRO0015_286_get();
    let _ = FLOR0001_287_get();
    let _ = FLOR0002_288_get();
    let _ = FLOR0003_289_get();
    let _ = FLOR0004_290_get();
    let _ = FLOR0005_291_get();
    let _ = FLOR0006_292_get();
    let _ = FLOR0007_293_get();
    let _ = GFLR0001_294_get();
    let _ = GFLR0002_295_get();
    let _ = GFLR0003_296_get();
    let _ = GFLR0004_297_get();
    let _ = GFLR0005_298_get();
    let _ = GSTR0001_299_get();
    let _ = GSTR0002_300_get();
    let _ = GSTR0003_301_get();
    let _ = GSTR0004_302_get();
    let _ = GSTR0005_303_get();
    let _ = GSTR0006_304_get();
    let _ = GSTR0007_305_get();
    let _ = GSTR0008_306_get();
    let _ = GSTR0009_307_get();
    let _ = GSTR0010_308_get();
    let _ = GSTR0011_309_get();
    let _ = LWAL0001_310_get();
    let _ = LWAL0002_311_get();
    let _ = LWAL0003_312_get();
    let _ = LWAL0004_313_get();
    let _ = LWAL0005_314_get();
    let _ = LWAL0006_315_get();
    let _ = LWAL0007_316_get();
    let _ = LWAL0008_317_get();
    let _ = LWAL0009_318_get();
    let _ = LWAL0010_319_get();
    let _ = LWAL0011_320_get();
    let _ = LWAL0012_321_get();
    let _ = LWAL0013_322_get();
    let _ = LWAL0014_323_get();
    let _ = LWAL0015_324_get();
    let _ = LWAL0016_325_get();
    let _ = LWAL0017_326_get();
    let _ = LWAL0018_327_get();
    let _ = LWAL0019_328_get();
    let _ = LWAL0020_329_get();
    let _ = LWAL0021_330_get();
    let _ = LWAL0022_331_get();
    let _ = LWAL0023_332_get();
    let _ = LWAL0024_333_get();
    let _ = LWAL0025_334_get();
    let _ = LWAL0026_335_get();
    let _ = LWAL0027_336_get();
    let _ = STRP0001_337_get();
    let _ = STRP0002_338_get();
    let _ = STRP0003_339_get();
    let _ = STRP0004_340_get();
    let _ = STRP0005_341_get();
    let _ = STRP0006_342_get();
    let _ = STRP0007_343_get();
    let _ = STRP0008_344_get();
    let _ = STRP0009_345_get();
    let _ = STRP0010_346_get();
    let _ = STRP0011_347_get();
    let _ = WALL0001_348_get();
    let _ = WALL0002_349_get();
    let _ = WALL0003_350_get();
    let _ = WALL0004_351_get();
    let _ = WALL0005_352_get();
    let _ = WALL0006_353_get();
    let _ = WALL0007_354_get();
    let _ = WALL0008_355_get();
    let _ = WALL0009_356_get();
    let _ = WALL0010_357_get();
    let _ = WALL0011_358_get();
    let _ = WALL0012_359_get();
    let _ = WALL0013_360_get();
    let _ = WALL0014_361_get();
    let _ = WALL0015_362_get();
    let _ = WALL0016_363_get();
    let _ = WALL0017_364_get();
    let _ = WALL0018_365_get();
    let _ = WALL0019_366_get();
    let _ = WALL0020_367_get();
    let _ = WALL0021_368_get();
    let _ = WALL0022_369_get();
    let _ = WALL0023_370_get();
    let _ = WALL0024_371_get();
    let _ = WALL0025_372_get();
    let _ = WALL0026_373_get();
    let _ = WALL0027_374_get();
    let _ = WALL0028_375_get();
    let _ = WALL0029_376_get();
    let _ = WALL0030_377_get();
    let _ = WALL0031_378_get();
    let _ = WALL0032_379_get();
    let _ = WALL0033_380_get();
    let _ = WALL0034_381_get();
    let _ = WALL0035_382_get();
    let _ = WALL0036_383_get();
    let _ = WALL0037_384_get();
    let _ = WALL0038_385_get();
    let _ = WALL0039_386_get();
    let _ = WALL0040_387_get();
    let _ = WALL0041_388_get();
    let _ = WALL0042_389_get();
    let _ = WALL0043_390_get();
    let _ = WALL0044_391_get();
    let _ = WALL0045_392_get();
    let _ = WALL0046_393_get();
    let _ = WALL0047_394_get();
    let _ = WALL0048_395_get();
    let _ = WALL0049_396_get();
    let _ = Xtra0001_397_get();
    let _ = Xtra0002_398_get();
    let _ = Xtra0003_399_get();
    let _ = Xtra0004_400_get();
    let _ = Xtra0005_401_get();
    let _ = Xtra0006_402_get();
    let _ = Xtra0007_403_get();
    let _ = Xtra0008_404_get();
    let _ = Xtra0009_405_get();
    let _ = Xtra0010_406_get();
    let _ = Xtra0011_407_get();
    let _ = Xtra0012_408_get();
    let _ = Xtra0013_409_get();
    let _ = Xtra0014_410_get();
    let _ = Xtra0015_411_get();
    let _ = Xtra0016_412_get();
    let _ = Theaters_0_get();
    let _ = CDATA_MAP_417_get();
    let _ = CDATA_CONTROL_418_get();
    let _ = TemplateTypes_11_get();
    let _ = CdataCreateCalls_7_get();
    let _ = CdataCreateType_8_get();
    let _ = CdataCreateCell_9_get();
}
