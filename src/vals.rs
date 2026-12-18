use crate::core::*;

pub const DEF_WIDTH_INDEX:  usize = 3;
pub const DEF_SIGNED:       bool = false;
pub const DEF_AUTO_SYNC:    bool = true;

pub const DEF_OPERANDS: [&str; Ops::EVERY.len()] = ["1", "2", "0xFF", "0x0F", "2", "10"];

pub type RGB = (u8, u8, u8);

pub const DIMMED: RGB = (111, 111, 144);
pub const LABELS: RGB = (248, 200, 100);
pub const HEADER: RGB = (121, 171, 252);
pub const VALUES: RGB = (180, 222, 150);
pub const NANVAL: RGB = (222, 121, 222);
pub const INFVAL: RGB = (248, 171, 99);

pub const LABELS_WIDTH: u32 = 6;
pub const CHROME_WIDTH: u32 = 4;

pub const COLUMN_WEIGHTS: [u32; 5] = [3, 3, 3, 3, 3];
pub const MIN_COLUMN_WIDTH: u32 = 6; 

pub const WRAP_MASK: &str = "\u{21BB} ";
pub const ELLIPSIS: char = '\u{2026}';
