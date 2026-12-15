use crate::Error;

/// A hostname character.
pub(crate) enum Character {
    Hex(HexadecimalDigit),
    Colon,
}

/// An enum representing a parsed hexadecimal digit.
///
/// We use this to model a character that we have validated is in fact a hexadecimal digit.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum HexadecimalDigit {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Eleven,
    Twelve,
    Thirteen,
    Fourteen,
    Fifteen,
}

impl Character {
    pub(crate) const fn from_char(c: char) -> Result<Self, Error> {
        Ok(match c {
            ':' => Self::Colon,
            c => match HexadecimalDigit::from_char(c) {
                Ok(digit) => Self::Hex(digit),
                Err(err) => return Err(err),
            },
        })
    }
}

impl HexadecimalDigit {
    pub(crate) const fn from_char(c: char) -> Result<Self, Error> {
        Ok(match c {
            '0' => Self::Zero,
            '1' => Self::One,
            '2' => Self::Two,
            '3' => Self::Three,
            '4' => Self::Four,
            '5' => Self::Five,
            '6' => Self::Six,
            '7' => Self::Seven,
            '8' => Self::Eight,
            '9' => Self::Nine,
            'A' => Self::Ten,
            'B' => Self::Eleven,
            'C' => Self::Twelve,
            'D' => Self::Thirteen,
            'E' => Self::Fourteen,
            'F' => Self::Fifteen,
            other => return Err(Error::InvalidCharacter(other)),
        })
    }

    #[cfg(test)]
    pub(crate) const fn from_u8(i: u8) -> Result<Self, Error> {
        Ok(match i {
            0x0 => Self::Zero,
            0x1 => Self::One,
            0x2 => Self::Two,
            0x3 => Self::Three,
            0x4 => Self::Four,
            0x5 => Self::Five,
            0x6 => Self::Six,
            0x7 => Self::Seven,
            0x8 => Self::Eight,
            0x9 => Self::Nine,
            0xA => Self::Ten,
            0xB => Self::Eleven,
            0xC => Self::Twelve,
            0xD => Self::Thirteen,
            0xE => Self::Fourteen,
            0xF => Self::Fifteen,
            other => return Err(Error::InvalidCharacter(other as char)),
        })
    }

    pub(crate) const fn to_digit(self) -> u8 {
        match self {
            Self::Zero => 0x00,
            Self::One => 0x01,
            Self::Two => 0x02,
            Self::Three => 0x03,
            Self::Four => 0x04,
            Self::Five => 0x05,
            Self::Six => 0x06,
            Self::Seven => 0x07,
            Self::Eight => 0x08,
            Self::Nine => 0x09,
            Self::Ten => 0x0A,
            Self::Eleven => 0x0B,
            Self::Twelve => 0x0C,
            Self::Thirteen => 0x0D,
            Self::Fourteen => 0x0E,
            Self::Fifteen => 0x0F,
        }
    }
}
