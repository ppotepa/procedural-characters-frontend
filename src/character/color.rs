//! An sRGB colour that prints as `#rrggbb`.
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl Color {
    /// `0xrrggbb`.
    pub const fn hex(value: u32) -> Self {
        Self([(value >> 16) as u8, (value >> 8) as u8, value as u8])
    }

    /// Read `#rrggbb` or `#rgb`.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            6 => Some(Self::hex(value)),
            3 => Some(Self(
                [8, 4, 0].map(|shift| (value >> shift & 15) as u8 * 17),
            )),
            _ => None,
        }
    }

    /// Move `amount` (0 to 1) of the way toward another colour, channel by channel in sRGB.
    pub fn mix(self, toward: [f64; 3], amount: f64) -> Self {
        let t = amount.clamp(0.0, 1.0);
        Self(std::array::from_fn(|i| {
            (f64::from(self.0[i]) * (1.0 - t) + toward[i] * t).round() as u8
        }))
    }

    pub fn channels(self) -> [f64; 3] {
        self.0.map(f64::from)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}
