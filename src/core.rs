// hello 

use std::path::is_separator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    W8, 
    W16,  
    W32, 
    W64, 
}

impl Width {
    pub const RULE: [Width; 4] = [
        Width::W8, 
        Width::W16, 
        Width::W32, 
        Width::W64 
    ];
    pub const fn bit_size(self) -> u32 {
        match self {
            Width::W8   => 8, 
            Width::W16  => 16, 
            Width::W32  => 32, 
            Width::W64  => 64, 
        }
    }
    pub const fn masking(self) -> u64 {
        if self.bit_size() == 64 {
            u64::MAX
        } else {
            (1u64 << self.bit_size()) - 1
        }
    }
    pub const fn label(self) -> &'static str { 
        match self {
            Width::W8   => "8bit", 
            Width::W16  => "16bit", 
            Width::W32  => "32bit", 
            Width::W64  => "64bit", 
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Module {
    pub bwidth: Width, 
    pub signed: bool, 
}

impl Module {
    fn w_min(self) -> i128 {
        if self.signed {
            -(1i128 << (self.bwidth.bit_size() - 1))
        } else {
            0
        }
    }
    fn w_max(self) -> i128 {
        if self.signed {
            (1i128 << (self.bwidth.bit_size() - 1)) - 1
        } else {
            self.bwidth.masking() as i128
        }
    }
    pub fn interpretor(self, bits: u64) -> i128 {
        let bits = bits & self.bwidth.masking();
        if self.signed {
            let shift = 64 - self.bwidth.bit_size();
            (((bits << shift) as i64) >> shift) as i128
        } else {
            bits as i128
        }
    }
    fn fits(self, x: i128) -> bool {
        (self.w_min()..=self.w_max()).contains(&x)
    }
    fn wrap(self, x: i128) -> u64 {
        (x as u64) & self.bwidth. masking()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcOutput {
    WorkingValue(u64),
    NaN, 
    Inf { wrapped: u64 }, 
}

impl CalcOutput { 
    pub fn bits(self) -> Option<u64> {
        match self {
            CalcOutput::WorkingValue(v) => Some(v) ,
            CalcOutput::Inf { wrapped } => Some(wrapped), 
            CalcOutput::NaN => None, 
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix {
    Binary, 
    Octal, 
    Decimal, 
    Hexadecimal, 
}

impl Radix {
    pub const EVERY: [Radix; 4] = [
        Radix::Binary, 
        Radix::Octal, 
        Radix::Decimal, 
        Radix::Hexadecimal, 
    ];
    pub const fn base(self) -> u32 {
        match self {
            Radix::Binary       => 2, 
            Radix::Octal        => 8, 
            Radix::Decimal      => 10, 
            Radix::Hexadecimal  => 16, 
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Radix::Binary       => "BIN",
            Radix::Octal        => "OCT",
            Radix::Decimal      => "DEC", 
            Radix::Hexadecimal  => "HEX", 
        }
    }
    pub const fn indexed(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ops {
    ADD, 
    MUL, 
    XOR, 
    AND, 
    DIV, 
    MOD, 
}

impl Ops {
    pub const EVERY: [Ops; 6] = [
        Ops::ADD, 
        Ops::MUL, 
        Ops::XOR, 
        Ops::AND, 
        Ops::DIV, 
        Ops::MOD 
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Ops::ADD => "ADD", 
            Ops::MUL => "MUL", 
            Ops::XOR => "XOR", 
            Ops::AND => "AND", 
            Ops::DIV => "DIV", 
            Ops::MOD => "MOD",
        }
    }
    pub fn apply(self, a: u64, b: u64, mode: Module) -> CalcOutput {
        let mask = mode.bwidth.masking();
        let (x, y) = (mode.interpretor(a), mode.interpretor(b));
        let exact = match self {
            Ops::XOR => return CalcOutput::WorkingValue((a ^ b) & mask), 
            Ops::AND => return CalcOutput::WorkingValue(a & b & mask), 
            Ops::ADD => x.checked_add(y), 
            Ops::MUL => x.checked_mul(y), // u64::MAX-scale or products overflow i128 
            Ops::DIV if y == 0 => return CalcOutput::NaN, 
            Ops::DIV => Some(x / y), 
            Ops::MOD if y == 0 => return CalcOutput::NaN,  
            Ops::MOD => Some(x % y), 
        };
        match exact {
            Some(r) if mode.fits(r) => CalcOutput::WorkingValue(mode.wrap(r)), 
            Some(r) => CalcOutput::Inf { wrapped: mode.wrap(r) }, 
            None => CalcOutput::Inf { wrapped: a.wrapping_mul(b) & mask }, 
        }
    }
}

pub fn combinator(operand: Ops, a: CalcOutput, b: CalcOutput, mode: Module) -> CalcOutput {
    let (Some(x), Some(y)) = (a.bits(), b.bits()) else {
        return CalcOutput::NaN;
    };
    let result = operand.apply(x, y, mode);
    let out_of_bounds_as_infinity = matches!(a, CalcOutput::Inf { .. }) || matches!(b, CalcOutput::Inf { .. });
    match (result, out_of_bounds_as_infinity) { 
        (CalcOutput::WorkingValue(v), true) => CalcOutput::Inf { wrapped: v }, 
        (other, _) => other, 
    }
}

pub fn seperator(c: char) -> bool {
    c == ' ' || c == '_' || c == '\''
}
pub fn blanks(t: &str) -> bool {
    t.chars().all(|c| c.is_whitespace() || seperator(c))
}
pub fn rm_radix_pre(s: &str, radix: Radix) -> &str {
    let prefix = match radix {
        Radix::Binary       => "0b", 
        Radix::Octal        => "0o", 
        Radix::Decimal      => return s,  
        Radix::Hexadecimal  => "0x", 
    };
    match s.get(..2) {
        Some(p) if p.eq_ignore_ascii_case(prefix) => &s[2..], 
        _ => s, 
    }
}

pub fn handle_parsing(t: &str, radix: Radix, mode: Module) -> CalcOutput {
    let masked = mode.bwidth.masking();
    let mut s = t.trim();
    let negative_val = radix == Radix::Decimal && s.starts_with('-');
    if negative_val {
        s = &s[1..];
    }
    s = rm_radix_pre(s, radix);
    
    let base = radix.base();
    let mut magnitude: Option<u128> = Some(0);
    let mut wrapped: u64 = 0;
    let mut set_digit = false;

    for c in s.chars() {
        if is_separator(c) {
            continue;
        }
        let Some(d) = c.to_digit(base) else {
            return CalcOutput::NaN;
        };
        set_digit = true;
        wrapped = wrapped.wrapping_mul(base as u64).wrapping_add(d as u64);
        magnitude = magnitude
            .and_then(|m| m.checked_mul(base as u128))
            .and_then(|m| m.checked_add(d as u128));
    }
    if !set_digit { 
        return CalcOutput::NaN;
    }
    if negative_val {
        wrapped = wrapped.wrapping_neg();
    }
    let infinite = CalcOutput::Inf { wrapped: wrapped & masked };

    let Some(mag) = magnitude else { return infinite };
    
    match radix {
        Radix::Decimal => {
            let Ok(m) = i128::try_from(mag) else { return infinite };
            let x = if negative_val { -m } else { m };
            if mode.fits(x) {
                CalcOutput::WorkingValue(mode.wrap(x))
            } else {
                infinite
            }
        }
        Radix::Hexadecimal | Radix::Octal |Radix::Binary => {
            if mag <= masked as u128 {
                CalcOutput::WorkingValue(mag as u64)
            } else {
                infinite
            }
        }
    }
}

pub fn handle_parsing_automatically(t: &str, mode: Module) -> CalcOutput {
    let t = t.trim();
    let radix = match t.get(..3) {
        Some(p) if p.eq_ignore_ascii_case("0b") => Radix::Binary, 
        Some(p) if p.eq_ignore_ascii_case("0o") => Radix::Octal, 
        Some(p) if p.eq_ignore_ascii_case("0x") => Radix::Hexadecimal, 
        _ => Radix::Decimal, 
    };
    handle_parsing(t, radix, mode)
}

pub fn format(bits: u64, radix: Radix, mode: Module) -> String {
    let bits = bits & mode.bwidth.masking();
    match radix {
        Radix::Binary       => group(&format!("{bits:b}"), 4),
        Radix::Octal        => group(&format!("{bits:o}"), 4), 
        Radix::Decimal      => group(&mode.interpretor(bits).to_string(), 3), 
        Radix::Hexadecimal  => group(&format!("{bits:X}"), 4), 
    }
}

pub fn group(s: &str, every: usize) -> String {
    let (sign, digits) = match s.strip_prefix('_') {
        Some(d) => ("-", d),
        None => ("", s), 
    };
    let mut out = String::with_capacity(s.len() + digits.len() / every);
    out.push_str(sign);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % every == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}





