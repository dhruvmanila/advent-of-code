use std::fmt::{Display, Write};
use std::slice::Iter;
use std::str::FromStr;

use anyhow::Result;
use aoc_lib::matrix::{Matrix, MatrixError, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Ground,
    Tree,
}

impl Cell {
    const fn is_tree(self) -> bool {
        matches!(self, Cell::Tree)
    }
}

impl TryFrom<u8> for Cell {
    type Error = MatrixError;

    fn try_from(value: u8) -> Result<Cell, MatrixError> {
        match value {
            b'.' => Ok(Cell::Ground),
            b'#' => Ok(Cell::Tree),
            c => Err(MatrixError::InvalidCharacter(c as char)),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Ground => f.write_char('.'),
            Cell::Tree => f.write_char('#'),
        }
    }
}

/// Represents a square with 4 positions in clockwise order starting from top left corner.
///
/// So, the positions represents the positions of the top-left, top-right, bottom-right and
/// bottom-left corner in order.
///
/// This square data structure and its API is specialized to this specific problem. It is not a
/// general data structure.
#[derive(Debug)]
struct Square([Position; 4]);

impl Square {
    fn new(top_left: Position, size: usize) -> Square {
        Square([
            top_left,
            top_left.add_col(size),
            top_left.add_row(size).add_col(size),
            top_left.add_row(size),
        ])
    }

    fn corners(&self) -> Iter<'_, Position> {
        self.0.iter()
    }

    /// Rotate the square fixed at the top-left corner.
    fn rotate(&self) -> Option<Square> {
        let [top_left, top_right, bottom_right, bottom_left] = self.0;
        Some(Square([
            top_left,
            top_right.checked_add_row(1)?.checked_sub_col(1)?,
            bottom_right.checked_sub_col(2)?,
            bottom_left.checked_sub_row(1)?.checked_sub_col(1)?,
        ]))
    }
}

struct Forest(Matrix<Cell>);

impl Forest {
    /// Returns the number of squares in the forest.
    fn square_count(&self) -> u64 {
        self.square_count_impl(false)
    }

    /// Returns the number of squares in the forest, considering all rotations of the squares as
    /// well.
    fn rotated_square_count(&self) -> u64 {
        self.square_count_impl(true)
    }

    fn square_count_impl(&self, include_rotation: bool) -> u64 {
        let mut count = 0;
        let (nrows, ncols) = (self.0.nrows(), self.0.ncols());

        for (position, cell) in self.0.enumerate() {
            if !cell.is_tree() {
                continue;
            }

            let size_limit = (nrows - position.row()).min(ncols - position.col());
            for size in 1..size_limit {
                let square = Square::new(position, size);
                if square
                    .corners()
                    .skip(1) // top-left corner is already checked above
                    .all(|corner| {
                        // This indexing is safe because of the size limit calculation above.
                        self.0[corner].is_tree()
                    })
                {
                    count += 1;
                }
            }

            if !include_rotation {
                continue;
            }

            let size_limit = nrows - position.row();

            // Rotating a 1x1 square will always yield the same square, so we can skip size 1.
            for size in 2..size_limit {
                let mut square = Square::new(position, size);
                let rotation_limit = size - 1;
                for _ in 0..rotation_limit {
                    let Some(rotated_square) = square.rotate() else {
                        break;
                    };
                    // Rotation is fixed on the top-left corner and that has been checked above,
                    // so we can skip it for all rotations.
                    if rotated_square.corners().skip(1).all(|corner| {
                        // We could try to figure out how many rotations will be valid and only
                        // check those to avoid the `.get` call, but that seems more complicated
                        // than just checking for the `None` case here.
                        let Some(cell) = self.0.get(*corner) else {
                            return false;
                        };
                        cell.is_tree()
                    }) {
                        count += 1;
                    }
                    square = rotated_square;
                }
            }
        }

        count
    }
}

impl FromStr for Forest {
    type Err = MatrixError;

    fn from_str(s: &str) -> Result<Forest, MatrixError> {
        Matrix::try_from_rows(s.lines().map(|line| line.bytes().map(Cell::try_from))).map(Forest)
    }
}

pub fn solve(input: &str) -> Result<()> {
    let forest = Forest::from_str(input)?;

    println!("Part 1: {}", forest.square_count());
    println!("Part 2: {}", forest.rotated_square_count());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use test_case::test_case;

    #[test_case(
        "\
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[test_case(
        "\
.#..#
.....
.....
.#..#
.....
",
        1
    )]
    #[test_case(
        "\
.....
.....
.##..
.##..
.....
",
        1
    )]
    #[test_case(
        "\
#.###
.##.#
##.##
.#.#.
.##.#
",
        1
    )]
    #[test_case(
        "\
#..#
.##.
.##.
#..#
",
        2
    )]
    #[test_case(
        "\
#...#
.....
..#.#
.....
#.#.#
",
        2
    )]
    #[test_case(
        "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
        2
    )]
    #[test_case(
        "\
.##..
.##.#
.....
#.##.
..##.
",
        2
    )]
    #[test_case(
        "\
#.#.#
.....
#.#.#
.....
#.#.#
",
        5
    )]
    #[test_case(
        "\
#####
#####
#####
#####
#####
",
        30
    )]
    fn square_count(input: &str, expected: u64) {
        let forest = Forest::from_str(input).unwrap();
        assert_eq!(forest.square_count(), expected);
    }

    #[test_case(
        "\
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[test_case(
        "\
.#...
....#
.....
#....
...#.
",
        1
    )]
    #[test_case(
        "\
..#..
.....
#...#
.....
..#..
",
        1
    )]
    #[test_case(
        "\
....#..
.......
#......
.......
......#
.......
..#....
",
        1
    )]
    #[test_case(
        "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        6
    )]
    #[test_case(
        "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        6
    )]
    #[test_case(
        "\
#.###
.##.#
##.##
.#.#.
.##.#
",
        5
    )]
    #[test_case(
        "\
#######
#######
#######
#######
#######
#######
#######
",
        196
    )]
    fn rotated_square_count(input: &str, expected: u64) {
        let forest = Forest::from_str(input).unwrap();
        assert_eq!(forest.rotated_square_count(), expected);
    }
}
