use std::collections::HashSet;
use std::fmt::{Display, Write};
use std::str::FromStr;

use anyhow::{Error, Result, bail};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<u8> for Color {
    type Error = Error;

    fn try_from(value: u8) -> Result<Color, Error> {
        match value {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            b'?' => Ok(Color::Unknown),
            _ => bail!("unknown color: {}", value as char),
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
            Color::Unknown => '?',
        };
        f.write_char(ch)
    }
}

struct Barcode(Vec<Color>);

impl Barcode {
    /// Returns the minimum number of instructions required to print this barcode.
    fn min_required_instruction(&self) -> usize {
        for pattern_length in 1..=self.0.len() {
            let mut valid = true;
            for position in 0..pattern_length {
                let mut known_colors: HashSet<Color> = HashSet::new();
                let mut next_position = position;
                while next_position < self.0.len() {
                    if let color = self.0[next_position]
                        && color != Color::Unknown
                    {
                        known_colors.insert(color);
                    }
                    next_position += pattern_length;
                }
                if known_colors.len() > 1 {
                    valid = false;
                    break;
                }
            }
            if valid {
                return pattern_length;
            }
        }

        self.0.len()
    }
}

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> Result<Barcode, Error> {
        let colors = s
            .bytes()
            .map(Color::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Barcode(colors))
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for color in &self.0 {
            color.fmt(f)?;
        }
        Ok(())
    }
}

struct Barcodes(Vec<Barcode>);

impl Barcodes {
    /// Returns the minimum number of instructions required to print all barcodes.
    fn sum_min_required_instruction(&self) -> usize {
        self.0.iter().map(Barcode::min_required_instruction).sum()
    }

    /// Returns a new barcode that is the result of merging all barcodes.
    fn merged(&self) -> Barcode {
        Barcode(self.0.iter().fold(Vec::new(), |mut acc, barcode| {
            acc.extend(barcode.0.iter().copied());
            acc
        }))
    }
}

impl FromStr for Barcodes {
    type Err = Error;

    fn from_str(s: &str) -> Result<Barcodes, Error> {
        Ok(Barcodes(
            s.lines()
                .map(Barcode::from_str)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

pub fn solve(input: &str) -> Result<()> {
    let barcodes = Barcodes::from_str(input)?;

    println!("Part 1: {}", barcodes.sum_min_required_instruction());
    println!("Part 2: {}", barcodes.merged().min_required_instruction());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const SAMPLE_INPUT2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn sum_min_required_instruction() {
        let barcodes = Barcodes::from_str(SAMPLE_INPUT1).unwrap();
        assert_eq!(barcodes.sum_min_required_instruction(), 16);
    }

    #[test]
    fn merged_min_required_instruction() {
        let barcodes = Barcodes::from_str(SAMPLE_INPUT2).unwrap();
        assert_eq!(barcodes.merged().min_required_instruction(), 16);
    }
}
