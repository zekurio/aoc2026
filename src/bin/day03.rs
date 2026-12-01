// 2026 AoC Day 3
// https://adventofcode.com/2026/day/3

const TREE: u8 = b'#';

fn parse_grid(map: &str) -> Vec<&[u8]> {
    map.lines().map(str::as_bytes).collect()
}

/// Squares whose sides lie along the grid axes.
fn count_axis_aligned_squares(grid: &[&[u8]]) -> u64 {
    let mut count = 0;

    for (r, row) in grid.iter().enumerate() {
        // Columns of the trees on this row, ascending.
        let trees: Vec<usize> = row
            .iter()
            .enumerate()
            .filter_map(|(c, &cell)| (cell == TREE).then_some(c))
            .collect();

        for (i, &left) in trees.iter().enumerate() {
            for &right in &trees[i + 1..] {
                let side = right - left;
                let Some(bottom) = grid.get(r + side) else {
                    // `side` only grows from here, so the rest are out of bounds too.
                    break;
                };
                if bottom.get(left) == Some(&TREE) && bottom.get(right) == Some(&TREE) {
                    count += 1;
                }
            }
        }
    }

    count
}

/// Squares at any orientation. Each pair of trees is treated as a side, and
/// the remaining two corners are looked for on either side of it. Every
/// square is found once from each of its four sides, so the total is divided
/// by four.
fn count_squares(grid: &[&[u8]]) -> u64 {
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == TREE)
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();

    let is_tree = |r: i64, c: i64| -> bool {
        let (Ok(r), Ok(c)) = (usize::try_from(r), usize::try_from(c)) else {
            return false;
        };
        grid.get(r).and_then(|row| row.get(c)) == Some(&TREE)
    };

    let mut completions = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            let (dr, dc) = (r2 - r1, c2 - c1);

            // Rotating the side vector by ±90° gives the other two corners.
            for (ur, uc) in [(-dc, dr), (dc, -dr)] {
                if is_tree(r1 + ur, c1 + uc) && is_tree(r2 + ur, c2 + uc) {
                    completions += 1;
                }
            }
        }
    }

    completions / 4
}

fn main() {
    let input = aoc2026::input(3);
    let grid = parse_grid(&input);

    let part1 = count_axis_aligned_squares(&grid);
    let part2 = count_squares(&grid);

    println!("Part 1: {part1}, Part 2: {part2}");
}
