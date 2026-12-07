//! A* on a 3×3 museum floor. Zero encodes a closed room.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const INF: u32 = u32::MAX / 4;

fn distance(i: usize, j: usize) -> usize {
    (i / 3).abs_diff(j / 3) + (i % 3).abs_diff(j % 3)
}

fn astar(board: &[u32; 9]) -> Option<(u32, Vec<usize>)> {
    if board[0] == 0 || board[8] == 0 {
        return None;
    }
    let mut heap = BinaryHeap::new();
    let mut best = [INF; 9];
    let mut parent = [0; 9];
    best[0] = 0;
    heap.push(Reverse((4, 0, 0)));
    while let Some(Reverse((_, g, u))) = heap.pop() {
        if g != best[u] {
            continue;
        }
        if u == 8 {
            let mut path = vec![u];
            while *path.last().unwrap() != 0 {
                path.push(parent[*path.last().unwrap()]);
            }
            path.reverse();
            return Some((g, path));
        }
        for (v, &cost) in board.iter().enumerate() {
            if cost == 0 || distance(u, v) != 1 {
                continue;
            }
            let candidate = g + cost;
            if candidate < best[v] {
                best[v] = candidate;
                parent[v] = u;
                heap.push(Reverse((candidate + distance(v, 8) as u32, candidate, v)));
            }
        }
    }
    None
}

fn oracle(board: &[u32; 9]) -> Option<u32> {
    if board[0] == 0 || board[8] == 0 {
        return None;
    }
    let mut d = [INF; 9];
    d[0] = 0;
    for _ in 0..8 {
        let prev = d;
        for r in 0..3_i32 {
            for c in 0..3_i32 {
                let v = (3*r+c) as usize;
                if board[v] == 0 { continue; }
                for (rr, cc) in [(r-1,c),(r+1,c),(r,c-1),(r,c+1)] {
                    if (0..3).contains(&rr) && (0..3).contains(&cc) {
                        d[v] = d[v].min(prev[(3*rr+cc) as usize] + board[v]);
                    }
                }
            }
        }
    }
    (d[8] != INF).then_some(d[8])
}

fn main() {
    for mut code in 0..3_u32.pow(9) {
        let mut board = [0; 9];
        for cost in &mut board {
            *cost = [0, 1, 4][(code % 3) as usize];
            code /= 3;
        }
        let solution = astar(&board);
        assert_eq!(solution.as_ref().map(|x| x.0), oracle(&board));
        if let Some((g, path)) = solution {
            assert_eq!(path[0], 0);
            assert_eq!(*path.last().unwrap(), 8);
            assert!(path.windows(2).all(|w| distance(w[0], w[1]) == 1));
            assert!(path.iter().all(|&v| board[v] > 0));
            assert_eq!(path.iter().skip(1).map(|&v| board[v]).sum::<u32>(), g);
        }
    }
    println!("Validated cost, reachability and path over 19,683 boards.");
}
