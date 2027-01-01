//! MARC-8 -> Unicode mapping table. GENERATED - DO NOT EDIT.
//!
//! Regenerate with scripts/gen_marc8_table.py. Source data: the
//! Library of Congress MARC-8 code tables (US government work,
//! public domain), as vendored by pymarc (BSD-2-Clause) in
//! pymarc/marc8_mapping.py, sha256 fda2ffacd0c612a8....
//!
//! The EACC set (charset 0x31, Chinese/Japanese/Korean) is not
//! included: the decoder shows EACC content as replacement
//! characters with a visible notice.

/// One mapped byte: the MARC-8 byte, its Unicode character, and
/// whether it is a combining mark (applies to the FOLLOWING base
/// character, per MARC-8).
pub struct Mapping {
    pub byte: u8,
    pub ch: char,
    pub combining: bool,
}

/// The single-byte charset with MARC-8 designation id, if MARC Lister
/// knows it. 0x31 (EACC) is known but not mapped (see the module docs).
pub fn charset(id: u8) -> Option<&'static [Mapping]> {
    match id {
        0x42 => Some(&C42), // Basic Latin (ASCII)
        0x45 => Some(&C45), // Extended Latin (ANSEL)
        0x32 => Some(&C32), // Basic Hebrew
        0x33 => Some(&C33), // Basic Arabic
        0x34 => Some(&C34), // Extended Arabic
        0x4E => Some(&C4E), // Basic Cyrillic
        0x51 => Some(&C51), // Extended Cyrillic
        0x53 => Some(&C53), // Basic Greek
        0x62 => Some(&C62), // Subscripts
        0x67 => Some(&C67), // Greek Symbols
        0x70 => Some(&C70), // Superscripts
        _ => None,
    }
}

/// Basic Latin (ASCII) (designation 0x42).
static C42: &[Mapping] = &[
    Mapping {
        byte: 0x20,
        ch: '\u{20}',
        combining: false,
    },
    Mapping {
        byte: 0x21,
        ch: '\u{21}',
        combining: false,
    },
    Mapping {
        byte: 0x22,
        ch: '\u{22}',
        combining: false,
    },
    Mapping {
        byte: 0x23,
        ch: '\u{23}',
        combining: false,
    },
    Mapping {
        byte: 0x24,
        ch: '\u{24}',
        combining: false,
    },
    Mapping {
        byte: 0x25,
        ch: '\u{25}',
        combining: false,
    },
    Mapping {
        byte: 0x26,
        ch: '\u{26}',
        combining: false,
    },
    Mapping {
        byte: 0x27,
        ch: '\u{27}',
        combining: false,
    },
    Mapping {
        byte: 0x28,
        ch: '\u{28}',
        combining: false,
    },
    Mapping {
        byte: 0x29,
        ch: '\u{29}',
        combining: false,
    },
    Mapping {
        byte: 0x2A,
        ch: '\u{2A}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{2B}',
        combining: false,
    },
    Mapping {
        byte: 0x2C,
        ch: '\u{2C}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{2D}',
        combining: false,
    },
    Mapping {
        byte: 0x2E,
        ch: '\u{2E}',
        combining: false,
    },
    Mapping {
        byte: 0x2F,
        ch: '\u{2F}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{30}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{31}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{32}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{33}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{34}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{35}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{36}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{37}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{38}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{39}',
        combining: false,
    },
    Mapping {
        byte: 0x3A,
        ch: '\u{3A}',
        combining: false,
    },
    Mapping {
        byte: 0x3B,
        ch: '\u{3B}',
        combining: false,
    },
    Mapping {
        byte: 0x3C,
        ch: '\u{3C}',
        combining: false,
    },
    Mapping {
        byte: 0x3D,
        ch: '\u{3D}',
        combining: false,
    },
    Mapping {
        byte: 0x3E,
        ch: '\u{3E}',
        combining: false,
    },
    Mapping {
        byte: 0x3F,
        ch: '\u{3F}',
        combining: false,
    },
    Mapping {
        byte: 0x40,
        ch: '\u{40}',
        combining: false,
    },
    Mapping {
        byte: 0x41,
        ch: '\u{41}',
        combining: false,
    },
    Mapping {
        byte: 0x42,
        ch: '\u{42}',
        combining: false,
    },
    Mapping {
        byte: 0x43,
        ch: '\u{43}',
        combining: false,
    },
    Mapping {
        byte: 0x44,
        ch: '\u{44}',
        combining: false,
    },
    Mapping {
        byte: 0x45,
        ch: '\u{45}',
        combining: false,
    },
    Mapping {
        byte: 0x46,
        ch: '\u{46}',
        combining: false,
    },
    Mapping {
        byte: 0x47,
        ch: '\u{47}',
        combining: false,
    },
    Mapping {
        byte: 0x48,
        ch: '\u{48}',
        combining: false,
    },
    Mapping {
        byte: 0x49,
        ch: '\u{49}',
        combining: false,
    },
    Mapping {
        byte: 0x4A,
        ch: '\u{4A}',
        combining: false,
    },
    Mapping {
        byte: 0x4B,
        ch: '\u{4B}',
        combining: false,
    },
    Mapping {
        byte: 0x4C,
        ch: '\u{4C}',
        combining: false,
    },
    Mapping {
        byte: 0x4D,
        ch: '\u{4D}',
        combining: false,
    },
    Mapping {
        byte: 0x4E,
        ch: '\u{4E}',
        combining: false,
    },
    Mapping {
        byte: 0x4F,
        ch: '\u{4F}',
        combining: false,
    },
    Mapping {
        byte: 0x50,
        ch: '\u{50}',
        combining: false,
    },
    Mapping {
        byte: 0x51,
        ch: '\u{51}',
        combining: false,
    },
    Mapping {
        byte: 0x52,
        ch: '\u{52}',
        combining: false,
    },
    Mapping {
        byte: 0x53,
        ch: '\u{53}',
        combining: false,
    },
    Mapping {
        byte: 0x54,
        ch: '\u{54}',
        combining: false,
    },
    Mapping {
        byte: 0x55,
        ch: '\u{55}',
        combining: false,
    },
    Mapping {
        byte: 0x56,
        ch: '\u{56}',
        combining: false,
    },
    Mapping {
        byte: 0x57,
        ch: '\u{57}',
        combining: false,
    },
    Mapping {
        byte: 0x58,
        ch: '\u{58}',
        combining: false,
    },
    Mapping {
        byte: 0x59,
        ch: '\u{59}',
        combining: false,
    },
    Mapping {
        byte: 0x5A,
        ch: '\u{5A}',
        combining: false,
    },
    Mapping {
        byte: 0x5B,
        ch: '\u{5B}',
        combining: false,
    },
    Mapping {
        byte: 0x5C,
        ch: '\u{5C}',
        combining: false,
    },
    Mapping {
        byte: 0x5D,
        ch: '\u{5D}',
        combining: false,
    },
    Mapping {
        byte: 0x5E,
        ch: '\u{5E}',
        combining: false,
    },
    Mapping {
        byte: 0x5F,
        ch: '\u{5F}',
        combining: false,
    },
    Mapping {
        byte: 0x60,
        ch: '\u{60}',
        combining: false,
    },
    Mapping {
        byte: 0x61,
        ch: '\u{61}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{62}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{63}',
        combining: false,
    },
    Mapping {
        byte: 0x64,
        ch: '\u{64}',
        combining: false,
    },
    Mapping {
        byte: 0x65,
        ch: '\u{65}',
        combining: false,
    },
    Mapping {
        byte: 0x66,
        ch: '\u{66}',
        combining: false,
    },
    Mapping {
        byte: 0x67,
        ch: '\u{67}',
        combining: false,
    },
    Mapping {
        byte: 0x68,
        ch: '\u{68}',
        combining: false,
    },
    Mapping {
        byte: 0x69,
        ch: '\u{69}',
        combining: false,
    },
    Mapping {
        byte: 0x6A,
        ch: '\u{6A}',
        combining: false,
    },
    Mapping {
        byte: 0x6B,
        ch: '\u{6B}',
        combining: false,
    },
    Mapping {
        byte: 0x6C,
        ch: '\u{6C}',
        combining: false,
    },
    Mapping {
        byte: 0x6D,
        ch: '\u{6D}',
        combining: false,
    },
    Mapping {
        byte: 0x6E,
        ch: '\u{6E}',
        combining: false,
    },
    Mapping {
        byte: 0x6F,
        ch: '\u{6F}',
        combining: false,
    },
    Mapping {
        byte: 0x70,
        ch: '\u{70}',
        combining: false,
    },
    Mapping {
        byte: 0x71,
        ch: '\u{71}',
        combining: false,
    },
    Mapping {
        byte: 0x72,
        ch: '\u{72}',
        combining: false,
    },
    Mapping {
        byte: 0x73,
        ch: '\u{73}',
        combining: false,
    },
    Mapping {
        byte: 0x74,
        ch: '\u{74}',
        combining: false,
    },
    Mapping {
        byte: 0x75,
        ch: '\u{75}',
        combining: false,
    },
    Mapping {
        byte: 0x76,
        ch: '\u{76}',
        combining: false,
    },
    Mapping {
        byte: 0x77,
        ch: '\u{77}',
        combining: false,
    },
    Mapping {
        byte: 0x78,
        ch: '\u{78}',
        combining: false,
    },
    Mapping {
        byte: 0x79,
        ch: '\u{79}',
        combining: false,
    },
    Mapping {
        byte: 0x7A,
        ch: '\u{7A}',
        combining: false,
    },
    Mapping {
        byte: 0x7B,
        ch: '\u{7B}',
        combining: false,
    },
    Mapping {
        byte: 0x7C,
        ch: '\u{7C}',
        combining: false,
    },
    Mapping {
        byte: 0x7D,
        ch: '\u{7D}',
        combining: false,
    },
    Mapping {
        byte: 0x7E,
        ch: '\u{7E}',
        combining: false,
    },
];

/// Extended Latin (ANSEL) (designation 0x45).
static C45: &[Mapping] = &[
    Mapping {
        byte: 0x88,
        ch: '\u{98}',
        combining: false,
    },
    Mapping {
        byte: 0x89,
        ch: '\u{9C}',
        combining: false,
    },
    Mapping {
        byte: 0x8D,
        ch: '\u{200D}',
        combining: false,
    },
    Mapping {
        byte: 0x8E,
        ch: '\u{200C}',
        combining: false,
    },
    Mapping {
        byte: 0xA1,
        ch: '\u{141}',
        combining: false,
    },
    Mapping {
        byte: 0xA2,
        ch: '\u{D8}',
        combining: false,
    },
    Mapping {
        byte: 0xA3,
        ch: '\u{110}',
        combining: false,
    },
    Mapping {
        byte: 0xA5,
        ch: '\u{C6}',
        combining: false,
    },
    Mapping {
        byte: 0xA6,
        ch: '\u{152}',
        combining: false,
    },
    Mapping {
        byte: 0xA7,
        ch: '\u{2B9}',
        combining: false,
    },
    Mapping {
        byte: 0xA8,
        ch: '\u{B7}',
        combining: false,
    },
    Mapping {
        byte: 0xA9,
        ch: '\u{266D}',
        combining: false,
    },
    Mapping {
        byte: 0xAA,
        ch: '\u{AE}',
        combining: false,
    },
    Mapping {
        byte: 0xAB,
        ch: '\u{B1}',
        combining: false,
    },
    Mapping {
        byte: 0xAC,
        ch: '\u{1A0}',
        combining: false,
    },
    Mapping {
        byte: 0xAD,
        ch: '\u{1AF}',
        combining: false,
    },
    Mapping {
        byte: 0xAE,
        ch: '\u{2BC}',
        combining: false,
    },
    Mapping {
        byte: 0xB0,
        ch: '\u{2BB}',
        combining: false,
    },
    Mapping {
        byte: 0xB1,
        ch: '\u{142}',
        combining: false,
    },
    Mapping {
        byte: 0xB2,
        ch: '\u{F8}',
        combining: false,
    },
    Mapping {
        byte: 0xB3,
        ch: '\u{111}',
        combining: false,
    },
    Mapping {
        byte: 0xB4,
        ch: '\u{FE}',
        combining: false,
    },
    Mapping {
        byte: 0xB5,
        ch: '\u{E6}',
        combining: false,
    },
    Mapping {
        byte: 0xB6,
        ch: '\u{153}',
        combining: false,
    },
    Mapping {
        byte: 0xB7,
        ch: '\u{2BA}',
        combining: false,
    },
    Mapping {
        byte: 0xB8,
        ch: '\u{131}',
        combining: false,
    },
    Mapping {
        byte: 0xB9,
        ch: '\u{A3}',
        combining: false,
    },
    Mapping {
        byte: 0xBA,
        ch: '\u{F0}',
        combining: false,
    },
    Mapping {
        byte: 0xBC,
        ch: '\u{1A1}',
        combining: false,
    },
    Mapping {
        byte: 0xBD,
        ch: '\u{1B0}',
        combining: false,
    },
    Mapping {
        byte: 0xC0,
        ch: '\u{B0}',
        combining: false,
    },
    Mapping {
        byte: 0xC1,
        ch: '\u{2113}',
        combining: false,
    },
    Mapping {
        byte: 0xC2,
        ch: '\u{2117}',
        combining: false,
    },
    Mapping {
        byte: 0xC3,
        ch: '\u{A9}',
        combining: false,
    },
    Mapping {
        byte: 0xC4,
        ch: '\u{266F}',
        combining: false,
    },
    Mapping {
        byte: 0xC5,
        ch: '\u{BF}',
        combining: false,
    },
    Mapping {
        byte: 0xC6,
        ch: '\u{A1}',
        combining: false,
    },
    Mapping {
        byte: 0xC7,
        ch: '\u{DF}',
        combining: false,
    },
    Mapping {
        byte: 0xC8,
        ch: '\u{20AC}',
        combining: false,
    },
    Mapping {
        byte: 0xE0,
        ch: '\u{309}',
        combining: true,
    },
    Mapping {
        byte: 0xE1,
        ch: '\u{300}',
        combining: true,
    },
    Mapping {
        byte: 0xE2,
        ch: '\u{301}',
        combining: true,
    },
    Mapping {
        byte: 0xE3,
        ch: '\u{302}',
        combining: true,
    },
    Mapping {
        byte: 0xE4,
        ch: '\u{303}',
        combining: true,
    },
    Mapping {
        byte: 0xE5,
        ch: '\u{304}',
        combining: true,
    },
    Mapping {
        byte: 0xE6,
        ch: '\u{306}',
        combining: true,
    },
    Mapping {
        byte: 0xE7,
        ch: '\u{307}',
        combining: true,
    },
    Mapping {
        byte: 0xE8,
        ch: '\u{308}',
        combining: true,
    },
    Mapping {
        byte: 0xE9,
        ch: '\u{30C}',
        combining: true,
    },
    Mapping {
        byte: 0xEA,
        ch: '\u{30A}',
        combining: true,
    },
    Mapping {
        byte: 0xEB,
        ch: '\u{FE20}',
        combining: true,
    },
    Mapping {
        byte: 0xEC,
        ch: '\u{FE21}',
        combining: true,
    },
    Mapping {
        byte: 0xED,
        ch: '\u{315}',
        combining: true,
    },
    Mapping {
        byte: 0xEE,
        ch: '\u{30B}',
        combining: true,
    },
    Mapping {
        byte: 0xEF,
        ch: '\u{310}',
        combining: true,
    },
    Mapping {
        byte: 0xF0,
        ch: '\u{327}',
        combining: true,
    },
    Mapping {
        byte: 0xF1,
        ch: '\u{328}',
        combining: true,
    },
    Mapping {
        byte: 0xF2,
        ch: '\u{323}',
        combining: true,
    },
    Mapping {
        byte: 0xF3,
        ch: '\u{324}',
        combining: true,
    },
    Mapping {
        byte: 0xF4,
        ch: '\u{325}',
        combining: true,
    },
    Mapping {
        byte: 0xF5,
        ch: '\u{333}',
        combining: true,
    },
    Mapping {
        byte: 0xF6,
        ch: '\u{332}',
        combining: true,
    },
    Mapping {
        byte: 0xF7,
        ch: '\u{326}',
        combining: true,
    },
    Mapping {
        byte: 0xF8,
        ch: '\u{31C}',
        combining: true,
    },
    Mapping {
        byte: 0xF9,
        ch: '\u{32E}',
        combining: true,
    },
    Mapping {
        byte: 0xFA,
        ch: '\u{FE22}',
        combining: true,
    },
    Mapping {
        byte: 0xFB,
        ch: '\u{FE23}',
        combining: true,
    },
    Mapping {
        byte: 0xFE,
        ch: '\u{313}',
        combining: true,
    },
];

/// Basic Hebrew (designation 0x32).
static C32: &[Mapping] = &[
    Mapping {
        byte: 0x21,
        ch: '\u{21}',
        combining: false,
    },
    Mapping {
        byte: 0x22,
        ch: '\u{5F4}',
        combining: false,
    },
    Mapping {
        byte: 0x23,
        ch: '\u{23}',
        combining: false,
    },
    Mapping {
        byte: 0x24,
        ch: '\u{24}',
        combining: false,
    },
    Mapping {
        byte: 0x25,
        ch: '\u{25}',
        combining: false,
    },
    Mapping {
        byte: 0x26,
        ch: '\u{26}',
        combining: false,
    },
    Mapping {
        byte: 0x27,
        ch: '\u{5F3}',
        combining: false,
    },
    Mapping {
        byte: 0x28,
        ch: '\u{28}',
        combining: false,
    },
    Mapping {
        byte: 0x29,
        ch: '\u{29}',
        combining: false,
    },
    Mapping {
        byte: 0x2A,
        ch: '\u{2A}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{2B}',
        combining: false,
    },
    Mapping {
        byte: 0x2C,
        ch: '\u{2C}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{5BE}',
        combining: false,
    },
    Mapping {
        byte: 0x2E,
        ch: '\u{2E}',
        combining: false,
    },
    Mapping {
        byte: 0x2F,
        ch: '\u{2F}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{30}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{31}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{32}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{33}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{34}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{35}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{36}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{37}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{38}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{39}',
        combining: false,
    },
    Mapping {
        byte: 0x3A,
        ch: '\u{3A}',
        combining: false,
    },
    Mapping {
        byte: 0x3B,
        ch: '\u{3B}',
        combining: false,
    },
    Mapping {
        byte: 0x3C,
        ch: '\u{3C}',
        combining: false,
    },
    Mapping {
        byte: 0x3D,
        ch: '\u{3D}',
        combining: false,
    },
    Mapping {
        byte: 0x3E,
        ch: '\u{3E}',
        combining: false,
    },
    Mapping {
        byte: 0x3F,
        ch: '\u{3F}',
        combining: false,
    },
    Mapping {
        byte: 0x40,
        ch: '\u{5B7}',
        combining: true,
    },
    Mapping {
        byte: 0x41,
        ch: '\u{5B8}',
        combining: true,
    },
    Mapping {
        byte: 0x42,
        ch: '\u{5B6}',
        combining: true,
    },
    Mapping {
        byte: 0x43,
        ch: '\u{5B5}',
        combining: true,
    },
    Mapping {
        byte: 0x44,
        ch: '\u{5B4}',
        combining: true,
    },
    Mapping {
        byte: 0x45,
        ch: '\u{5B9}',
        combining: true,
    },
    Mapping {
        byte: 0x46,
        ch: '\u{5BB}',
        combining: true,
    },
    Mapping {
        byte: 0x47,
        ch: '\u{5B0}',
        combining: true,
    },
    Mapping {
        byte: 0x48,
        ch: '\u{5B2}',
        combining: true,
    },
    Mapping {
        byte: 0x49,
        ch: '\u{5B3}',
        combining: true,
    },
    Mapping {
        byte: 0x4A,
        ch: '\u{5B1}',
        combining: true,
    },
    Mapping {
        byte: 0x4B,
        ch: '\u{5BC}',
        combining: true,
    },
    Mapping {
        byte: 0x4C,
        ch: '\u{5BF}',
        combining: true,
    },
    Mapping {
        byte: 0x4D,
        ch: '\u{5C1}',
        combining: true,
    },
    Mapping {
        byte: 0x4E,
        ch: '\u{FB1E}',
        combining: true,
    },
    Mapping {
        byte: 0x5B,
        ch: '\u{5B}',
        combining: false,
    },
    Mapping {
        byte: 0x5D,
        ch: '\u{5D}',
        combining: false,
    },
    Mapping {
        byte: 0x60,
        ch: '\u{5D0}',
        combining: false,
    },
    Mapping {
        byte: 0x61,
        ch: '\u{5D1}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{5D2}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{5D3}',
        combining: false,
    },
    Mapping {
        byte: 0x64,
        ch: '\u{5D4}',
        combining: false,
    },
    Mapping {
        byte: 0x65,
        ch: '\u{5D5}',
        combining: false,
    },
    Mapping {
        byte: 0x66,
        ch: '\u{5D6}',
        combining: false,
    },
    Mapping {
        byte: 0x67,
        ch: '\u{5D7}',
        combining: false,
    },
    Mapping {
        byte: 0x68,
        ch: '\u{5D8}',
        combining: false,
    },
    Mapping {
        byte: 0x69,
        ch: '\u{5D9}',
        combining: false,
    },
    Mapping {
        byte: 0x6A,
        ch: '\u{5DA}',
        combining: false,
    },
    Mapping {
        byte: 0x6B,
        ch: '\u{5DB}',
        combining: false,
    },
    Mapping {
        byte: 0x6C,
        ch: '\u{5DC}',
        combining: false,
    },
    Mapping {
        byte: 0x6D,
        ch: '\u{5DD}',
        combining: false,
    },
    Mapping {
        byte: 0x6E,
        ch: '\u{5DE}',
        combining: false,
    },
    Mapping {
        byte: 0x6F,
        ch: '\u{5DF}',
        combining: false,
    },
    Mapping {
        byte: 0x70,
        ch: '\u{5E0}',
        combining: false,
    },
    Mapping {
        byte: 0x71,
        ch: '\u{5E1}',
        combining: false,
    },
    Mapping {
        byte: 0x72,
        ch: '\u{5E2}',
        combining: false,
    },
    Mapping {
        byte: 0x73,
        ch: '\u{5E3}',
        combining: false,
    },
    Mapping {
        byte: 0x74,
        ch: '\u{5E4}',
        combining: false,
    },
    Mapping {
        byte: 0x75,
        ch: '\u{5E5}',
        combining: false,
    },
    Mapping {
        byte: 0x76,
        ch: '\u{5E6}',
        combining: false,
    },
    Mapping {
        byte: 0x77,
        ch: '\u{5E7}',
        combining: false,
    },
    Mapping {
        byte: 0x78,
        ch: '\u{5E8}',
        combining: false,
    },
    Mapping {
        byte: 0x79,
        ch: '\u{5E9}',
        combining: false,
    },
    Mapping {
        byte: 0x7A,
        ch: '\u{5EA}',
        combining: false,
    },
    Mapping {
        byte: 0x7B,
        ch: '\u{5F0}',
        combining: false,
    },
    Mapping {
        byte: 0x7C,
        ch: '\u{5F1}',
        combining: false,
    },
    Mapping {
        byte: 0x7D,
        ch: '\u{5F2}',
        combining: false,
    },
];

/// Basic Arabic (designation 0x33).
static C33: &[Mapping] = &[
    Mapping {
        byte: 0x21,
        ch: '\u{21}',
        combining: false,
    },
    Mapping {
        byte: 0x22,
        ch: '\u{22}',
        combining: false,
    },
    Mapping {
        byte: 0x23,
        ch: '\u{23}',
        combining: false,
    },
    Mapping {
        byte: 0x24,
        ch: '\u{24}',
        combining: false,
    },
    Mapping {
        byte: 0x25,
        ch: '\u{66A}',
        combining: false,
    },
    Mapping {
        byte: 0x26,
        ch: '\u{26}',
        combining: false,
    },
    Mapping {
        byte: 0x27,
        ch: '\u{27}',
        combining: false,
    },
    Mapping {
        byte: 0x28,
        ch: '\u{28}',
        combining: false,
    },
    Mapping {
        byte: 0x29,
        ch: '\u{29}',
        combining: false,
    },
    Mapping {
        byte: 0x2A,
        ch: '\u{66D}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{2B}',
        combining: false,
    },
    Mapping {
        byte: 0x2C,
        ch: '\u{60C}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{2D}',
        combining: false,
    },
    Mapping {
        byte: 0x2E,
        ch: '\u{2E}',
        combining: false,
    },
    Mapping {
        byte: 0x2F,
        ch: '\u{2F}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{660}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{661}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{662}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{663}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{664}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{665}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{666}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{667}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{668}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{669}',
        combining: false,
    },
    Mapping {
        byte: 0x3A,
        ch: '\u{3A}',
        combining: false,
    },
    Mapping {
        byte: 0x3B,
        ch: '\u{61B}',
        combining: false,
    },
    Mapping {
        byte: 0x3C,
        ch: '\u{3C}',
        combining: false,
    },
    Mapping {
        byte: 0x3D,
        ch: '\u{3D}',
        combining: false,
    },
    Mapping {
        byte: 0x3E,
        ch: '\u{3E}',
        combining: false,
    },
    Mapping {
        byte: 0x3F,
        ch: '\u{61F}',
        combining: false,
    },
    Mapping {
        byte: 0x41,
        ch: '\u{621}',
        combining: false,
    },
    Mapping {
        byte: 0x42,
        ch: '\u{622}',
        combining: false,
    },
    Mapping {
        byte: 0x43,
        ch: '\u{623}',
        combining: false,
    },
    Mapping {
        byte: 0x44,
        ch: '\u{624}',
        combining: false,
    },
    Mapping {
        byte: 0x45,
        ch: '\u{625}',
        combining: false,
    },
    Mapping {
        byte: 0x46,
        ch: '\u{626}',
        combining: false,
    },
    Mapping {
        byte: 0x47,
        ch: '\u{627}',
        combining: false,
    },
    Mapping {
        byte: 0x48,
        ch: '\u{628}',
        combining: false,
    },
    Mapping {
        byte: 0x49,
        ch: '\u{629}',
        combining: false,
    },
    Mapping {
        byte: 0x4A,
        ch: '\u{62A}',
        combining: false,
    },
    Mapping {
        byte: 0x4B,
        ch: '\u{62B}',
        combining: false,
    },
    Mapping {
        byte: 0x4C,
        ch: '\u{62C}',
        combining: false,
    },
    Mapping {
        byte: 0x4D,
        ch: '\u{62D}',
        combining: false,
    },
    Mapping {
        byte: 0x4E,
        ch: '\u{62E}',
        combining: false,
    },
    Mapping {
        byte: 0x4F,
        ch: '\u{62F}',
        combining: false,
    },
    Mapping {
        byte: 0x50,
        ch: '\u{630}',
        combining: false,
    },
    Mapping {
        byte: 0x51,
        ch: '\u{631}',
        combining: false,
    },
    Mapping {
        byte: 0x52,
        ch: '\u{632}',
        combining: false,
    },
    Mapping {
        byte: 0x53,
        ch: '\u{633}',
        combining: false,
    },
    Mapping {
        byte: 0x54,
        ch: '\u{634}',
        combining: false,
    },
    Mapping {
        byte: 0x55,
        ch: '\u{635}',
        combining: false,
    },
    Mapping {
        byte: 0x56,
        ch: '\u{636}',
        combining: false,
    },
    Mapping {
        byte: 0x57,
        ch: '\u{637}',
        combining: false,
    },
    Mapping {
        byte: 0x58,
        ch: '\u{638}',
        combining: false,
    },
    Mapping {
        byte: 0x59,
        ch: '\u{639}',
        combining: false,
    },
    Mapping {
        byte: 0x5A,
        ch: '\u{63A}',
        combining: false,
    },
    Mapping {
        byte: 0x5B,
        ch: '\u{5B}',
        combining: false,
    },
    Mapping {
        byte: 0x5D,
        ch: '\u{5D}',
        combining: false,
    },
    Mapping {
        byte: 0x60,
        ch: '\u{640}',
        combining: false,
    },
    Mapping {
        byte: 0x61,
        ch: '\u{641}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{642}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{643}',
        combining: false,
    },
    Mapping {
        byte: 0x64,
        ch: '\u{644}',
        combining: false,
    },
    Mapping {
        byte: 0x65,
        ch: '\u{645}',
        combining: false,
    },
    Mapping {
        byte: 0x66,
        ch: '\u{646}',
        combining: false,
    },
    Mapping {
        byte: 0x67,
        ch: '\u{647}',
        combining: false,
    },
    Mapping {
        byte: 0x68,
        ch: '\u{648}',
        combining: false,
    },
    Mapping {
        byte: 0x69,
        ch: '\u{649}',
        combining: false,
    },
    Mapping {
        byte: 0x6A,
        ch: '\u{64A}',
        combining: false,
    },
    Mapping {
        byte: 0x6B,
        ch: '\u{64B}',
        combining: true,
    },
    Mapping {
        byte: 0x6C,
        ch: '\u{64C}',
        combining: true,
    },
    Mapping {
        byte: 0x6D,
        ch: '\u{64D}',
        combining: true,
    },
    Mapping {
        byte: 0x6E,
        ch: '\u{64E}',
        combining: true,
    },
    Mapping {
        byte: 0x6F,
        ch: '\u{64F}',
        combining: true,
    },
    Mapping {
        byte: 0x70,
        ch: '\u{650}',
        combining: true,
    },
    Mapping {
        byte: 0x71,
        ch: '\u{651}',
        combining: true,
    },
    Mapping {
        byte: 0x72,
        ch: '\u{652}',
        combining: true,
    },
    Mapping {
        byte: 0x73,
        ch: '\u{671}',
        combining: false,
    },
    Mapping {
        byte: 0x74,
        ch: '\u{670}',
        combining: false,
    },
    Mapping {
        byte: 0x78,
        ch: '\u{66C}',
        combining: false,
    },
    Mapping {
        byte: 0x79,
        ch: '\u{201D}',
        combining: false,
    },
    Mapping {
        byte: 0x7A,
        ch: '\u{201C}',
        combining: false,
    },
];

/// Extended Arabic (designation 0x34).
static C34: &[Mapping] = &[
    Mapping {
        byte: 0xA1,
        ch: '\u{6FD}',
        combining: false,
    },
    Mapping {
        byte: 0xA2,
        ch: '\u{672}',
        combining: false,
    },
    Mapping {
        byte: 0xA3,
        ch: '\u{673}',
        combining: false,
    },
    Mapping {
        byte: 0xA4,
        ch: '\u{679}',
        combining: false,
    },
    Mapping {
        byte: 0xA5,
        ch: '\u{67A}',
        combining: false,
    },
    Mapping {
        byte: 0xA6,
        ch: '\u{67B}',
        combining: false,
    },
    Mapping {
        byte: 0xA7,
        ch: '\u{67C}',
        combining: false,
    },
    Mapping {
        byte: 0xA8,
        ch: '\u{67D}',
        combining: false,
    },
    Mapping {
        byte: 0xA9,
        ch: '\u{67E}',
        combining: false,
    },
    Mapping {
        byte: 0xAA,
        ch: '\u{67F}',
        combining: false,
    },
    Mapping {
        byte: 0xAB,
        ch: '\u{680}',
        combining: false,
    },
    Mapping {
        byte: 0xAC,
        ch: '\u{681}',
        combining: false,
    },
    Mapping {
        byte: 0xAD,
        ch: '\u{682}',
        combining: false,
    },
    Mapping {
        byte: 0xAE,
        ch: '\u{683}',
        combining: false,
    },
    Mapping {
        byte: 0xAF,
        ch: '\u{684}',
        combining: false,
    },
    Mapping {
        byte: 0xB0,
        ch: '\u{685}',
        combining: false,
    },
    Mapping {
        byte: 0xB1,
        ch: '\u{686}',
        combining: false,
    },
    Mapping {
        byte: 0xB2,
        ch: '\u{6BF}',
        combining: false,
    },
    Mapping {
        byte: 0xB3,
        ch: '\u{687}',
        combining: false,
    },
    Mapping {
        byte: 0xB4,
        ch: '\u{688}',
        combining: false,
    },
    Mapping {
        byte: 0xB5,
        ch: '\u{689}',
        combining: false,
    },
    Mapping {
        byte: 0xB6,
        ch: '\u{68A}',
        combining: false,
    },
    Mapping {
        byte: 0xB7,
        ch: '\u{68B}',
        combining: false,
    },
    Mapping {
        byte: 0xB8,
        ch: '\u{68C}',
        combining: false,
    },
    Mapping {
        byte: 0xB9,
        ch: '\u{68D}',
        combining: false,
    },
    Mapping {
        byte: 0xBA,
        ch: '\u{68E}',
        combining: false,
    },
    Mapping {
        byte: 0xBB,
        ch: '\u{68F}',
        combining: false,
    },
    Mapping {
        byte: 0xBC,
        ch: '\u{690}',
        combining: false,
    },
    Mapping {
        byte: 0xBD,
        ch: '\u{691}',
        combining: false,
    },
    Mapping {
        byte: 0xBE,
        ch: '\u{692}',
        combining: false,
    },
    Mapping {
        byte: 0xBF,
        ch: '\u{693}',
        combining: false,
    },
    Mapping {
        byte: 0xC0,
        ch: '\u{694}',
        combining: false,
    },
    Mapping {
        byte: 0xC1,
        ch: '\u{695}',
        combining: false,
    },
    Mapping {
        byte: 0xC2,
        ch: '\u{696}',
        combining: false,
    },
    Mapping {
        byte: 0xC3,
        ch: '\u{697}',
        combining: false,
    },
    Mapping {
        byte: 0xC4,
        ch: '\u{698}',
        combining: false,
    },
    Mapping {
        byte: 0xC5,
        ch: '\u{699}',
        combining: false,
    },
    Mapping {
        byte: 0xC6,
        ch: '\u{69A}',
        combining: false,
    },
    Mapping {
        byte: 0xC7,
        ch: '\u{69B}',
        combining: false,
    },
    Mapping {
        byte: 0xC8,
        ch: '\u{69C}',
        combining: false,
    },
    Mapping {
        byte: 0xC9,
        ch: '\u{6FA}',
        combining: false,
    },
    Mapping {
        byte: 0xCA,
        ch: '\u{69D}',
        combining: false,
    },
    Mapping {
        byte: 0xCB,
        ch: '\u{69E}',
        combining: false,
    },
    Mapping {
        byte: 0xCC,
        ch: '\u{6FB}',
        combining: false,
    },
    Mapping {
        byte: 0xCD,
        ch: '\u{69F}',
        combining: false,
    },
    Mapping {
        byte: 0xCE,
        ch: '\u{6A0}',
        combining: false,
    },
    Mapping {
        byte: 0xCF,
        ch: '\u{6FC}',
        combining: false,
    },
    Mapping {
        byte: 0xD0,
        ch: '\u{6A1}',
        combining: false,
    },
    Mapping {
        byte: 0xD1,
        ch: '\u{6A2}',
        combining: false,
    },
    Mapping {
        byte: 0xD2,
        ch: '\u{6A3}',
        combining: false,
    },
    Mapping {
        byte: 0xD3,
        ch: '\u{6A4}',
        combining: false,
    },
    Mapping {
        byte: 0xD4,
        ch: '\u{6A5}',
        combining: false,
    },
    Mapping {
        byte: 0xD5,
        ch: '\u{6A6}',
        combining: false,
    },
    Mapping {
        byte: 0xD6,
        ch: '\u{6A7}',
        combining: false,
    },
    Mapping {
        byte: 0xD7,
        ch: '\u{6A8}',
        combining: false,
    },
    Mapping {
        byte: 0xD8,
        ch: '\u{6A9}',
        combining: false,
    },
    Mapping {
        byte: 0xD9,
        ch: '\u{6AA}',
        combining: false,
    },
    Mapping {
        byte: 0xDA,
        ch: '\u{6AB}',
        combining: false,
    },
    Mapping {
        byte: 0xDB,
        ch: '\u{6AC}',
        combining: false,
    },
    Mapping {
        byte: 0xDC,
        ch: '\u{6AD}',
        combining: false,
    },
    Mapping {
        byte: 0xDD,
        ch: '\u{6AE}',
        combining: false,
    },
    Mapping {
        byte: 0xDE,
        ch: '\u{6AF}',
        combining: false,
    },
    Mapping {
        byte: 0xDF,
        ch: '\u{6B0}',
        combining: false,
    },
    Mapping {
        byte: 0xE0,
        ch: '\u{6B1}',
        combining: false,
    },
    Mapping {
        byte: 0xE1,
        ch: '\u{6B2}',
        combining: false,
    },
    Mapping {
        byte: 0xE2,
        ch: '\u{6B3}',
        combining: false,
    },
    Mapping {
        byte: 0xE3,
        ch: '\u{6B4}',
        combining: false,
    },
    Mapping {
        byte: 0xE4,
        ch: '\u{6B5}',
        combining: false,
    },
    Mapping {
        byte: 0xE5,
        ch: '\u{6B6}',
        combining: false,
    },
    Mapping {
        byte: 0xE6,
        ch: '\u{6B7}',
        combining: false,
    },
    Mapping {
        byte: 0xE7,
        ch: '\u{6B8}',
        combining: false,
    },
    Mapping {
        byte: 0xE8,
        ch: '\u{6BA}',
        combining: false,
    },
    Mapping {
        byte: 0xE9,
        ch: '\u{6BB}',
        combining: false,
    },
    Mapping {
        byte: 0xEA,
        ch: '\u{6BC}',
        combining: false,
    },
    Mapping {
        byte: 0xEB,
        ch: '\u{6BD}',
        combining: false,
    },
    Mapping {
        byte: 0xEC,
        ch: '\u{6B9}',
        combining: false,
    },
    Mapping {
        byte: 0xED,
        ch: '\u{6BE}',
        combining: false,
    },
    Mapping {
        byte: 0xEE,
        ch: '\u{6C0}',
        combining: false,
    },
    Mapping {
        byte: 0xEF,
        ch: '\u{6C4}',
        combining: false,
    },
    Mapping {
        byte: 0xF0,
        ch: '\u{6C5}',
        combining: false,
    },
    Mapping {
        byte: 0xF1,
        ch: '\u{6C6}',
        combining: false,
    },
    Mapping {
        byte: 0xF2,
        ch: '\u{6CA}',
        combining: false,
    },
    Mapping {
        byte: 0xF3,
        ch: '\u{6CB}',
        combining: false,
    },
    Mapping {
        byte: 0xF4,
        ch: '\u{6CD}',
        combining: false,
    },
    Mapping {
        byte: 0xF5,
        ch: '\u{6CE}',
        combining: false,
    },
    Mapping {
        byte: 0xF6,
        ch: '\u{6D0}',
        combining: false,
    },
    Mapping {
        byte: 0xF7,
        ch: '\u{6D2}',
        combining: false,
    },
    Mapping {
        byte: 0xF8,
        ch: '\u{6D3}',
        combining: false,
    },
    Mapping {
        byte: 0xFD,
        ch: '\u{306}',
        combining: true,
    },
    Mapping {
        byte: 0xFE,
        ch: '\u{30C}',
        combining: true,
    },
];

/// Basic Cyrillic (designation 0x4E).
static C4E: &[Mapping] = &[
    Mapping {
        byte: 0x21,
        ch: '\u{21}',
        combining: false,
    },
    Mapping {
        byte: 0x22,
        ch: '\u{22}',
        combining: false,
    },
    Mapping {
        byte: 0x23,
        ch: '\u{23}',
        combining: false,
    },
    Mapping {
        byte: 0x24,
        ch: '\u{24}',
        combining: false,
    },
    Mapping {
        byte: 0x25,
        ch: '\u{25}',
        combining: false,
    },
    Mapping {
        byte: 0x26,
        ch: '\u{26}',
        combining: false,
    },
    Mapping {
        byte: 0x27,
        ch: '\u{27}',
        combining: false,
    },
    Mapping {
        byte: 0x28,
        ch: '\u{28}',
        combining: false,
    },
    Mapping {
        byte: 0x29,
        ch: '\u{29}',
        combining: false,
    },
    Mapping {
        byte: 0x2A,
        ch: '\u{2A}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{2B}',
        combining: false,
    },
    Mapping {
        byte: 0x2C,
        ch: '\u{2C}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{2D}',
        combining: false,
    },
    Mapping {
        byte: 0x2E,
        ch: '\u{2E}',
        combining: false,
    },
    Mapping {
        byte: 0x2F,
        ch: '\u{2F}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{30}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{31}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{32}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{33}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{34}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{35}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{36}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{37}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{38}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{39}',
        combining: false,
    },
    Mapping {
        byte: 0x3A,
        ch: '\u{3A}',
        combining: false,
    },
    Mapping {
        byte: 0x3B,
        ch: '\u{3B}',
        combining: false,
    },
    Mapping {
        byte: 0x3C,
        ch: '\u{3C}',
        combining: false,
    },
    Mapping {
        byte: 0x3D,
        ch: '\u{3D}',
        combining: false,
    },
    Mapping {
        byte: 0x3E,
        ch: '\u{3E}',
        combining: false,
    },
    Mapping {
        byte: 0x3F,
        ch: '\u{3F}',
        combining: false,
    },
    Mapping {
        byte: 0x40,
        ch: '\u{44E}',
        combining: false,
    },
    Mapping {
        byte: 0x41,
        ch: '\u{430}',
        combining: false,
    },
    Mapping {
        byte: 0x42,
        ch: '\u{431}',
        combining: false,
    },
    Mapping {
        byte: 0x43,
        ch: '\u{446}',
        combining: false,
    },
    Mapping {
        byte: 0x44,
        ch: '\u{434}',
        combining: false,
    },
    Mapping {
        byte: 0x45,
        ch: '\u{435}',
        combining: false,
    },
    Mapping {
        byte: 0x46,
        ch: '\u{444}',
        combining: false,
    },
    Mapping {
        byte: 0x47,
        ch: '\u{433}',
        combining: false,
    },
    Mapping {
        byte: 0x48,
        ch: '\u{445}',
        combining: false,
    },
    Mapping {
        byte: 0x49,
        ch: '\u{438}',
        combining: false,
    },
    Mapping {
        byte: 0x4A,
        ch: '\u{439}',
        combining: false,
    },
    Mapping {
        byte: 0x4B,
        ch: '\u{43A}',
        combining: false,
    },
    Mapping {
        byte: 0x4C,
        ch: '\u{43B}',
        combining: false,
    },
    Mapping {
        byte: 0x4D,
        ch: '\u{43C}',
        combining: false,
    },
    Mapping {
        byte: 0x4E,
        ch: '\u{43D}',
        combining: false,
    },
    Mapping {
        byte: 0x4F,
        ch: '\u{43E}',
        combining: false,
    },
    Mapping {
        byte: 0x50,
        ch: '\u{43F}',
        combining: false,
    },
    Mapping {
        byte: 0x51,
        ch: '\u{44F}',
        combining: false,
    },
    Mapping {
        byte: 0x52,
        ch: '\u{440}',
        combining: false,
    },
    Mapping {
        byte: 0x53,
        ch: '\u{441}',
        combining: false,
    },
    Mapping {
        byte: 0x54,
        ch: '\u{442}',
        combining: false,
    },
    Mapping {
        byte: 0x55,
        ch: '\u{443}',
        combining: false,
    },
    Mapping {
        byte: 0x56,
        ch: '\u{436}',
        combining: false,
    },
    Mapping {
        byte: 0x57,
        ch: '\u{432}',
        combining: false,
    },
    Mapping {
        byte: 0x58,
        ch: '\u{44C}',
        combining: false,
    },
    Mapping {
        byte: 0x59,
        ch: '\u{44B}',
        combining: false,
    },
    Mapping {
        byte: 0x5A,
        ch: '\u{437}',
        combining: false,
    },
    Mapping {
        byte: 0x5B,
        ch: '\u{448}',
        combining: false,
    },
    Mapping {
        byte: 0x5C,
        ch: '\u{44D}',
        combining: false,
    },
    Mapping {
        byte: 0x5D,
        ch: '\u{449}',
        combining: false,
    },
    Mapping {
        byte: 0x5E,
        ch: '\u{447}',
        combining: false,
    },
    Mapping {
        byte: 0x5F,
        ch: '\u{44A}',
        combining: false,
    },
    Mapping {
        byte: 0x60,
        ch: '\u{42E}',
        combining: false,
    },
    Mapping {
        byte: 0x61,
        ch: '\u{410}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{411}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{426}',
        combining: false,
    },
    Mapping {
        byte: 0x64,
        ch: '\u{414}',
        combining: false,
    },
    Mapping {
        byte: 0x65,
        ch: '\u{415}',
        combining: false,
    },
    Mapping {
        byte: 0x66,
        ch: '\u{424}',
        combining: false,
    },
    Mapping {
        byte: 0x67,
        ch: '\u{413}',
        combining: false,
    },
    Mapping {
        byte: 0x68,
        ch: '\u{425}',
        combining: false,
    },
    Mapping {
        byte: 0x69,
        ch: '\u{418}',
        combining: false,
    },
    Mapping {
        byte: 0x6A,
        ch: '\u{419}',
        combining: false,
    },
    Mapping {
        byte: 0x6B,
        ch: '\u{41A}',
        combining: false,
    },
    Mapping {
        byte: 0x6C,
        ch: '\u{41B}',
        combining: false,
    },
    Mapping {
        byte: 0x6D,
        ch: '\u{41C}',
        combining: false,
    },
    Mapping {
        byte: 0x6E,
        ch: '\u{41D}',
        combining: false,
    },
    Mapping {
        byte: 0x6F,
        ch: '\u{41E}',
        combining: false,
    },
    Mapping {
        byte: 0x70,
        ch: '\u{41F}',
        combining: false,
    },
    Mapping {
        byte: 0x71,
        ch: '\u{42F}',
        combining: false,
    },
    Mapping {
        byte: 0x72,
        ch: '\u{420}',
        combining: false,
    },
    Mapping {
        byte: 0x73,
        ch: '\u{421}',
        combining: false,
    },
    Mapping {
        byte: 0x74,
        ch: '\u{422}',
        combining: false,
    },
    Mapping {
        byte: 0x75,
        ch: '\u{423}',
        combining: false,
    },
    Mapping {
        byte: 0x76,
        ch: '\u{416}',
        combining: false,
    },
    Mapping {
        byte: 0x77,
        ch: '\u{412}',
        combining: false,
    },
    Mapping {
        byte: 0x78,
        ch: '\u{42C}',
        combining: false,
    },
    Mapping {
        byte: 0x79,
        ch: '\u{42B}',
        combining: false,
    },
    Mapping {
        byte: 0x7A,
        ch: '\u{417}',
        combining: false,
    },
    Mapping {
        byte: 0x7B,
        ch: '\u{428}',
        combining: false,
    },
    Mapping {
        byte: 0x7C,
        ch: '\u{42D}',
        combining: false,
    },
    Mapping {
        byte: 0x7D,
        ch: '\u{429}',
        combining: false,
    },
    Mapping {
        byte: 0x7E,
        ch: '\u{427}',
        combining: false,
    },
];

/// Extended Cyrillic (designation 0x51).
static C51: &[Mapping] = &[
    Mapping {
        byte: 0xC1,
        ch: '\u{452}',
        combining: false,
    },
    Mapping {
        byte: 0xC2,
        ch: '\u{453}',
        combining: false,
    },
    Mapping {
        byte: 0xC3,
        ch: '\u{454}',
        combining: false,
    },
    Mapping {
        byte: 0xC4,
        ch: '\u{451}',
        combining: false,
    },
    Mapping {
        byte: 0xC5,
        ch: '\u{455}',
        combining: false,
    },
    Mapping {
        byte: 0xC6,
        ch: '\u{456}',
        combining: false,
    },
    Mapping {
        byte: 0xC7,
        ch: '\u{457}',
        combining: false,
    },
    Mapping {
        byte: 0xC8,
        ch: '\u{458}',
        combining: false,
    },
    Mapping {
        byte: 0xC9,
        ch: '\u{459}',
        combining: false,
    },
    Mapping {
        byte: 0xCA,
        ch: '\u{45A}',
        combining: false,
    },
    Mapping {
        byte: 0xCB,
        ch: '\u{45B}',
        combining: false,
    },
    Mapping {
        byte: 0xCC,
        ch: '\u{45C}',
        combining: false,
    },
    Mapping {
        byte: 0xCE,
        ch: '\u{45F}',
        combining: false,
    },
    Mapping {
        byte: 0xD0,
        ch: '\u{463}',
        combining: false,
    },
    Mapping {
        byte: 0xD1,
        ch: '\u{473}',
        combining: false,
    },
    Mapping {
        byte: 0xD2,
        ch: '\u{475}',
        combining: false,
    },
    Mapping {
        byte: 0xD3,
        ch: '\u{46B}',
        combining: false,
    },
    Mapping {
        byte: 0xDB,
        ch: '\u{5B}',
        combining: false,
    },
    Mapping {
        byte: 0xDD,
        ch: '\u{5D}',
        combining: false,
    },
    Mapping {
        byte: 0xDF,
        ch: '\u{5F}',
        combining: false,
    },
    Mapping {
        byte: 0xE1,
        ch: '\u{402}',
        combining: false,
    },
    Mapping {
        byte: 0xE2,
        ch: '\u{403}',
        combining: false,
    },
    Mapping {
        byte: 0xE3,
        ch: '\u{404}',
        combining: false,
    },
    Mapping {
        byte: 0xE4,
        ch: '\u{401}',
        combining: false,
    },
    Mapping {
        byte: 0xE5,
        ch: '\u{405}',
        combining: false,
    },
    Mapping {
        byte: 0xE6,
        ch: '\u{406}',
        combining: false,
    },
    Mapping {
        byte: 0xE7,
        ch: '\u{407}',
        combining: false,
    },
    Mapping {
        byte: 0xE8,
        ch: '\u{408}',
        combining: false,
    },
    Mapping {
        byte: 0xE9,
        ch: '\u{409}',
        combining: false,
    },
    Mapping {
        byte: 0xEA,
        ch: '\u{40A}',
        combining: false,
    },
    Mapping {
        byte: 0xEB,
        ch: '\u{40B}',
        combining: false,
    },
    Mapping {
        byte: 0xEC,
        ch: '\u{40C}',
        combining: false,
    },
    Mapping {
        byte: 0xEE,
        ch: '\u{40F}',
        combining: false,
    },
    Mapping {
        byte: 0xEF,
        ch: '\u{42A}',
        combining: false,
    },
    Mapping {
        byte: 0xF0,
        ch: '\u{462}',
        combining: false,
    },
    Mapping {
        byte: 0xF1,
        ch: '\u{472}',
        combining: false,
    },
    Mapping {
        byte: 0xF2,
        ch: '\u{474}',
        combining: false,
    },
    Mapping {
        byte: 0xF3,
        ch: '\u{46A}',
        combining: false,
    },
];

/// Basic Greek (designation 0x53).
static C53: &[Mapping] = &[
    Mapping {
        byte: 0x21,
        ch: '\u{300}',
        combining: true,
    },
    Mapping {
        byte: 0x22,
        ch: '\u{301}',
        combining: true,
    },
    Mapping {
        byte: 0x23,
        ch: '\u{308}',
        combining: true,
    },
    Mapping {
        byte: 0x24,
        ch: '\u{342}',
        combining: true,
    },
    Mapping {
        byte: 0x25,
        ch: '\u{313}',
        combining: true,
    },
    Mapping {
        byte: 0x26,
        ch: '\u{314}',
        combining: true,
    },
    Mapping {
        byte: 0x27,
        ch: '\u{345}',
        combining: true,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{AB}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{BB}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{201C}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{201D}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{374}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{375}',
        combining: false,
    },
    Mapping {
        byte: 0x3B,
        ch: '\u{387}',
        combining: false,
    },
    Mapping {
        byte: 0x3F,
        ch: '\u{37E}',
        combining: false,
    },
    Mapping {
        byte: 0x41,
        ch: '\u{391}',
        combining: false,
    },
    Mapping {
        byte: 0x42,
        ch: '\u{392}',
        combining: false,
    },
    Mapping {
        byte: 0x44,
        ch: '\u{393}',
        combining: false,
    },
    Mapping {
        byte: 0x45,
        ch: '\u{394}',
        combining: false,
    },
    Mapping {
        byte: 0x46,
        ch: '\u{395}',
        combining: false,
    },
    Mapping {
        byte: 0x47,
        ch: '\u{3DA}',
        combining: false,
    },
    Mapping {
        byte: 0x48,
        ch: '\u{3DC}',
        combining: false,
    },
    Mapping {
        byte: 0x49,
        ch: '\u{396}',
        combining: false,
    },
    Mapping {
        byte: 0x4A,
        ch: '\u{397}',
        combining: false,
    },
    Mapping {
        byte: 0x4B,
        ch: '\u{398}',
        combining: false,
    },
    Mapping {
        byte: 0x4C,
        ch: '\u{399}',
        combining: false,
    },
    Mapping {
        byte: 0x4D,
        ch: '\u{39A}',
        combining: false,
    },
    Mapping {
        byte: 0x4E,
        ch: '\u{39B}',
        combining: false,
    },
    Mapping {
        byte: 0x4F,
        ch: '\u{39C}',
        combining: false,
    },
    Mapping {
        byte: 0x50,
        ch: '\u{39D}',
        combining: false,
    },
    Mapping {
        byte: 0x51,
        ch: '\u{39E}',
        combining: false,
    },
    Mapping {
        byte: 0x52,
        ch: '\u{39F}',
        combining: false,
    },
    Mapping {
        byte: 0x53,
        ch: '\u{3A0}',
        combining: false,
    },
    Mapping {
        byte: 0x54,
        ch: '\u{3DE}',
        combining: false,
    },
    Mapping {
        byte: 0x55,
        ch: '\u{3A1}',
        combining: false,
    },
    Mapping {
        byte: 0x56,
        ch: '\u{3A3}',
        combining: false,
    },
    Mapping {
        byte: 0x58,
        ch: '\u{3A4}',
        combining: false,
    },
    Mapping {
        byte: 0x59,
        ch: '\u{3A5}',
        combining: false,
    },
    Mapping {
        byte: 0x5A,
        ch: '\u{3A6}',
        combining: false,
    },
    Mapping {
        byte: 0x5B,
        ch: '\u{3A7}',
        combining: false,
    },
    Mapping {
        byte: 0x5C,
        ch: '\u{3A8}',
        combining: false,
    },
    Mapping {
        byte: 0x5D,
        ch: '\u{3A9}',
        combining: false,
    },
    Mapping {
        byte: 0x5E,
        ch: '\u{3E0}',
        combining: false,
    },
    Mapping {
        byte: 0x61,
        ch: '\u{3B1}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{3B2}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{3D0}',
        combining: false,
    },
    Mapping {
        byte: 0x64,
        ch: '\u{3B3}',
        combining: false,
    },
    Mapping {
        byte: 0x65,
        ch: '\u{3B4}',
        combining: false,
    },
    Mapping {
        byte: 0x66,
        ch: '\u{3B5}',
        combining: false,
    },
    Mapping {
        byte: 0x67,
        ch: '\u{3DB}',
        combining: false,
    },
    Mapping {
        byte: 0x68,
        ch: '\u{3DD}',
        combining: false,
    },
    Mapping {
        byte: 0x69,
        ch: '\u{3B6}',
        combining: false,
    },
    Mapping {
        byte: 0x6A,
        ch: '\u{3B7}',
        combining: false,
    },
    Mapping {
        byte: 0x6B,
        ch: '\u{3B8}',
        combining: false,
    },
    Mapping {
        byte: 0x6C,
        ch: '\u{3B9}',
        combining: false,
    },
    Mapping {
        byte: 0x6D,
        ch: '\u{3BA}',
        combining: false,
    },
    Mapping {
        byte: 0x6E,
        ch: '\u{3BB}',
        combining: false,
    },
    Mapping {
        byte: 0x6F,
        ch: '\u{3BC}',
        combining: false,
    },
    Mapping {
        byte: 0x70,
        ch: '\u{3BD}',
        combining: false,
    },
    Mapping {
        byte: 0x71,
        ch: '\u{3BE}',
        combining: false,
    },
    Mapping {
        byte: 0x72,
        ch: '\u{3BF}',
        combining: false,
    },
    Mapping {
        byte: 0x73,
        ch: '\u{3C0}',
        combining: false,
    },
    Mapping {
        byte: 0x74,
        ch: '\u{3DF}',
        combining: false,
    },
    Mapping {
        byte: 0x75,
        ch: '\u{3C1}',
        combining: false,
    },
    Mapping {
        byte: 0x76,
        ch: '\u{3C3}',
        combining: false,
    },
    Mapping {
        byte: 0x77,
        ch: '\u{3C2}',
        combining: false,
    },
    Mapping {
        byte: 0x78,
        ch: '\u{3C4}',
        combining: false,
    },
    Mapping {
        byte: 0x79,
        ch: '\u{3C5}',
        combining: false,
    },
    Mapping {
        byte: 0x7A,
        ch: '\u{3C6}',
        combining: false,
    },
    Mapping {
        byte: 0x7B,
        ch: '\u{3C7}',
        combining: false,
    },
    Mapping {
        byte: 0x7C,
        ch: '\u{3C8}',
        combining: false,
    },
    Mapping {
        byte: 0x7D,
        ch: '\u{3C9}',
        combining: false,
    },
    Mapping {
        byte: 0x7E,
        ch: '\u{3E1}',
        combining: false,
    },
];

/// Subscripts (designation 0x62).
static C62: &[Mapping] = &[
    Mapping {
        byte: 0x28,
        ch: '\u{208D}',
        combining: false,
    },
    Mapping {
        byte: 0x29,
        ch: '\u{208E}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{208A}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{208B}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{2080}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{2081}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{2082}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{2083}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{2084}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{2085}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{2086}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{2087}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{2088}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{2089}',
        combining: false,
    },
];

/// Greek Symbols (designation 0x67).
static C67: &[Mapping] = &[
    Mapping {
        byte: 0x61,
        ch: '\u{3B1}',
        combining: false,
    },
    Mapping {
        byte: 0x62,
        ch: '\u{3B2}',
        combining: false,
    },
    Mapping {
        byte: 0x63,
        ch: '\u{3B3}',
        combining: false,
    },
];

/// Superscripts (designation 0x70).
static C70: &[Mapping] = &[
    Mapping {
        byte: 0x28,
        ch: '\u{207D}',
        combining: false,
    },
    Mapping {
        byte: 0x2B,
        ch: '\u{207A}',
        combining: false,
    },
    Mapping {
        byte: 0x2D,
        ch: '\u{207B}',
        combining: false,
    },
    Mapping {
        byte: 0x30,
        ch: '\u{2070}',
        combining: false,
    },
    Mapping {
        byte: 0x31,
        ch: '\u{B9}',
        combining: false,
    },
    Mapping {
        byte: 0x32,
        ch: '\u{B2}',
        combining: false,
    },
    Mapping {
        byte: 0x33,
        ch: '\u{B3}',
        combining: false,
    },
    Mapping {
        byte: 0x34,
        ch: '\u{2074}',
        combining: false,
    },
    Mapping {
        byte: 0x35,
        ch: '\u{2075}',
        combining: false,
    },
    Mapping {
        byte: 0x36,
        ch: '\u{2076}',
        combining: false,
    },
    Mapping {
        byte: 0x37,
        ch: '\u{2077}',
        combining: false,
    },
    Mapping {
        byte: 0x38,
        ch: '\u{2078}',
        combining: false,
    },
    Mapping {
        byte: 0x39,
        ch: '\u{2079}',
        combining: false,
    },
];
