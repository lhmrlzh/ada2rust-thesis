use crate::chars::*;

use std::ops::RangeInclusive;

/* 符号类型 */
pub const GRAPHIC_CHARACTER: RangeInclusive<char> = ' '..='~';
pub const LINE_TERMINATOR: RangeInclusive<char> = LF..=CR;

/* token类型 */
const fn init_special_characters() -> [bool; 256] {
    let table = [false; 256];
    table
}

const fn init_identifier_char() -> [bool; 256] {
    let mut table = [false; 256];
    // Support English Only.
    let mut c = b'a';
    while c <= b'z' {
        table[c as usize] = true;
        c += 1;
    }
    let mut c = b'A';
    while c <= b'Z' {
        table[c as usize] = true;
        c += 1;
    }
    let mut c = b'0';
    while c <= b'9' {
        table[c as usize] = true;
        c += 1;
    }
    table[b'_' as usize] = true;
    table[b'[' as usize] = true;
    table
}

pub static SPECIAL_CHARACTERS: [bool; 256] = init_special_characters();
pub static IDENTIFIER_CHAR: [bool; 256] = init_identifier_char();
