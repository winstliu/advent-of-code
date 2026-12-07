use std::{cmp::min, collections::HashSet};

#[derive(Eq, PartialEq, Hash)]
struct Coord {
    row: usize,
    col: usize,
}

pub fn part_1(contents: &str) -> Result<u64, String> {
    let mut trees = HashSet::new();

    let mut max_row = 0;
    let mut max_col = 0;
    for (row, line) in contents.lines().enumerate() {
        max_row = row;

        for (col, spot) in line.chars().enumerate() {
            if spot == '#' {
                trees.insert(Coord { row, col });
            }

            if max_col < col {
                max_col = col;
            }
        }
    }

    let mut squares = 0;
    for tree in &trees {
        for offset in 1..=min(max_row - tree.row, max_col - tree.col) {
            if trees.contains(&Coord {
                row: tree.row + offset,
                col: tree.col,
            }) && trees.contains(&Coord {
                row: tree.row,
                col: tree.col + offset,
            }) && trees.contains(&Coord {
                row: tree.row + offset,
                col: tree.col + offset,
            }) {
                squares += 1;
            }
        }
    }
    Ok(squares)
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let mut trees = HashSet::new();

    let mut max_row = 0;
    let mut max_col = 0;
    for (row, line) in contents.lines().enumerate() {
        max_row = row;

        for (col, spot) in line.chars().enumerate() {
            if spot == '#' {
                trees.insert(Coord { row, col });
            }

            if max_col < col {
                max_col = col;
            }
        }
    }

    let mut squares = 0;
    for tree in &trees {
        for row_offset in 1..=min(max_row - tree.row, tree.col) {
            for col_offset in 0..=max_col - tree.col {
                if trees.contains(&Coord {
                    row: tree.row + row_offset,
                    col: tree.col + col_offset,
                }) && trees.contains(&Coord {
                    row: tree.row + row_offset + col_offset,
                    col: tree.col + col_offset - row_offset,
                }) && trees.contains(&Coord {
                    row: tree.row + col_offset,
                    col: tree.col - row_offset,
                }) {
                    squares += 1;
                }
            }
        }
    }
    Ok(squares)
}
