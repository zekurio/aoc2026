fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}
// Join forced edges and rule out any edge that closes a smaller circuit.
fn repair(board: &mut [u8], w: usize) {
    let total = board.iter().filter(|&&t| t != 0).count();
    let mut parent: Vec<_> = (0..board.len()).collect();
    let mut size = vec![1; board.len()];
    let mut edges = vec![0u8; board.len()];
    let mut possible = board.to_vec();
    loop {
        let mut changed = false;
        for i in w..board.len() - w {
            if board[i] == 0 {
                continue;
            }
            for (dir, j) in [i - w, i + 1, i + w, i - 1].into_iter().enumerate() {
                let bit = 1 << dir;
                let opposite = 1 << ((dir + 2) % 4);
                if edges[i] & bit != 0 || possible[i] & bit == 0 {
                    continue;
                }
                let a = root(&mut parent, i);
                let b = root(&mut parent, j);
                if possible[j] & opposite == 0 || (a == b && size[a] < total) {
                    possible[i] &= !bit;
                    possible[j] &= !opposite;
                    changed = true;
                } else if possible[i].count_ones() == 2 || possible[j].count_ones() == 2 {
                    edges[i] |= bit;
                    edges[j] |= opposite;
                    if a != b {
                        parent[a] = b;
                        size[b] += size[a];
                    }
                    for k in [i, j] {
                        if edges[k].count_ones() == 2 {
                            possible[k] = edges[k];
                        }
                    }
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    assert!(
        edges
            .iter()
            .zip(board.iter())
            .all(|(e, &t)| t == 0 || e.count_ones() == 2)
    );
    board.copy_from_slice(&possible);
}
// Bits clockwise from north encode the two connected edges.
const TRACES: [(u8, u8, u64); 6] = [
    (b'|', 5, 2),
    (b'-', 10, 3),
    (b'F', 6, 5),
    (b'7', 12, 7),
    (b'L', 3, 11),
    (b'J', 9, 13),
];
fn main() {
    let input = aoc2026::input(9);
    let w = input.lines().next().unwrap().len() + 2;
    let mut board = vec![0; w];
    for line in input.lines() {
        board.push(0);
        for ch in line.bytes() {
            board.push(match ch {
                b'#' => 0,
                b'.' => 15,
                _ => TRACES.iter().find(|t| t.0 == ch).unwrap().1,
            });
        }
        board.push(0);
    }
    board.resize(board.len() + w, 0);
    loop {
        let mut changed = false;
        for i in w..board.len() - w {
            if board[i] != 15 {
                continue;
            }
            let mut required = 0u8;
            let mut possible = 0u8;
            for (dir, j) in [i - w, i + 1, i + w, i - 1].into_iter().enumerate() {
                if board[j] & (1 << ((dir + 2) % 4)) != 0 {
                    possible |= 1 << dir;
                    if board[j] != 15 {
                        required |= 1 << dir;
                    }
                }
            }
            if required.count_ones() == 2 || possible.count_ones() == 2 {
                board[i] = if required.count_ones() == 2 {
                    required
                } else {
                    possible
                };
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let score = |board: &[u8]| {
        board
            .iter()
            .enumerate()
            .map(|(i, &tile)| {
                let cost = TRACES.iter().find(|t| t.1 == tile).map_or(0, |t| t.2);
                if cost == 0 {
                    0
                } else {
                    cost * (i / w + 1000 * (i % w - 1)) as u64
                }
            })
            .sum::<u64>()
    };
    let p = score(&board);
    repair(&mut board, w);
    println!("Part 1: {p}, Part 2: {}", score(&board));
}
