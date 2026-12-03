use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Display;
use std::str::FromStr;

use anyhow::{Error, Result, bail};
use aoc_lib::matrix::SquareMatrix;
use strum::{EnumCount, IntoEnumIterator};
use strum_macros::EnumIter;

#[derive(Copy, Clone, PartialEq, Eq, Hash, EnumCount, EnumIter)]
#[repr(u8)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Color {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            _ => bail!("Invalid color: {}", value as char),
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        };
        write!(f, "{c}")
    }
}

/// Distance matrix represents the pre-computed distance between each pair of colors.
///
/// The distance between two colors is defined as the number of steps it takes to go from one color
/// to another in the defined order of colors.
struct DistanceMatrix(SquareMatrix<u8>);

impl DistanceMatrix {
    fn new() -> Self {
        let mut matrix = SquareMatrix::new_with(Color::COUNT, 0u8);

        // SAFETY: We know that Color::COUNT is less than u8::MAX
        let count = u8::try_from(Color::COUNT).unwrap();

        for start in Color::iter() {
            for end in Color::iter() {
                let (start, end) = (start as u8, end as u8);
                let distance = match start.cmp(&end) {
                    Ordering::Equal => count,
                    Ordering::Less => end - start,
                    Ordering::Greater => count - (start - end),
                };
                matrix[(start as usize, end as usize)] = distance;
            }
        }

        Self(matrix)
    }

    /// Returns the distance between the start and end color.
    fn distance(&self, start: Color, end: Color) -> u8 {
        self.0[(start as usize, end as usize)]
    }
}

struct Program(Vec<Color>);

impl Program {
    /// Returns the distance that the robot would travel when executing the program.
    fn distance(&self) -> u64 {
        let distance_matrix = DistanceMatrix::new();

        let mut start = Color::Red;
        let mut total_distance = 0u64;

        for &color in &self.0 {
            total_distance += u64::from(distance_matrix.distance(start, color));
            start = color;
        }

        total_distance
    }

    /// Returns the distance that the robot would travel when executing the rearranged program.
    fn rearranged_distance(&self) -> u64 {
        let mut counter: HashMap<Color, u64> = HashMap::new();
        for &color in &self.0 {
            *counter.entry(color).or_insert(0) += 1;
        }

        let distance_matrix = DistanceMatrix::new();
        let mut start = Color::Red;
        let mut total_distance = 0;

        // Start with Red, then chain it up with other colors in reverse order skipping Red
        for color in std::iter::chain(std::iter::once(Color::Red), Color::iter().skip(1).rev()) {
            let Some(color_count) = counter.get(&color) else {
                continue;
            };
            total_distance += u64::from(distance_matrix.distance(start, color))
                + (color_count - 1) * (Color::COUNT as u64);
            start = color;
        }

        total_distance
    }
}

impl FromStr for Program {
    type Err = Error;

    fn from_str(s: &str) -> Result<Program, Error> {
        Ok(Program(
            s.trim()
                .bytes()
                .map(Color::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

impl Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for color in &self.0 {
            write!(f, "{color}")?;
        }
        Ok(())
    }
}

pub fn solve(input: &str) -> Result<()> {
    let program = Program::from_str(input)?;

    println!("Part 1: {}", program.distance());
    println!("Part 2: {}", program.rearranged_distance());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use test_case::test_case;

    #[test_case("obbvb", 16)]
    #[test_case("roygbv", 11)]
    #[test_case("vbgyor", 30)]
    #[test_case("vvvvvv", 35)]
    fn distance(input: &str, expected_distance: u64) {
        let program = Program::from_str(input).unwrap();
        assert_eq!(program.distance(), expected_distance);
    }

    #[test_case("rybryb", 32)]
    #[test_case("vrvbvg", 33)]
    #[test_case("groovyyoyo", 55)]
    #[test_case("roygbvroygbvroygbv", 103)]
    fn rearranged_distance(input: &str, expected_distance: u64) {
        let program = Program::from_str(input).unwrap();
        assert_eq!(program.rearranged_distance(), expected_distance);
    }
}
