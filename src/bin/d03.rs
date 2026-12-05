use std::{collections::HashSet, time::Instant};
use y26::{args, result};

const BIN: &str = env!("CARGO_BIN_NAME");

fn find_squares(all_corners: &Vec<(usize, usize)>, grid: &HashSet<(usize, usize)>) -> i32 {
    let mut squares = 0;
    for i in 0..all_corners.len() - 1 {
        for j in (i + 1)..all_corners.len() {
            if all_corners[i].1 != all_corners[j].1 {
                continue;
            }
            let d = all_corners[j].0 - all_corners[i].0;

            if !grid.contains(&(all_corners[i].0, all_corners[i].1 + d))
                || !grid.contains(&(all_corners[j].0, all_corners[j].1 + d))
            {
                continue;
            }
            squares += 1;
        }
    }
    squares
}

fn find_rotated_squares(all_corners: &Vec<(usize, usize)>, grid: &HashSet<(usize, usize)>) -> i32 {
    let mut squares = 0;
    for i in 0..all_corners.len() - 2 {
        for j in (i + 1)..all_corners.len() - 1 {
            let dj_x = all_corners[j].0 as i32 - all_corners[i].0 as i32;
            let dj_y = all_corners[j].1 as i32 - all_corners[i].1 as i32;
            for k in (j + 1)..all_corners.len() {
                let dk_x = all_corners[k].0 as i32 - all_corners[i].0 as i32;
                let dk_y = all_corners[k].1 as i32 - all_corners[i].1 as i32;
                if dj_x.abs() != dk_y.abs() || dj_y.abs() != dk_x.abs() {
                    continue;
                }
                let n_x = all_corners[i].0 as i32 + dj_x + dk_x;
                let n_y = all_corners[i].1 as i32 + dj_y + dk_y;
                if n_x < 0 || n_y < 0 {
                    continue;
                }
                if (n_x - all_corners[i].0 as i32).pow(2) + (n_y - all_corners[i].1 as i32).pow(2)
                    != (all_corners[k].0 as i32 - all_corners[j].0 as i32).pow(2)
                        + (all_corners[k].1 as i32 - all_corners[j].1 as i32).pow(2)
                {
                    continue;
                }

                if !grid.contains(&(n_x as usize, n_y as usize)) {
                    continue;
                }
                squares += 1;
            }
        }
    }
    squares
}

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let all_corners: Vec<(usize, usize)> = args
        .input
        .lines()
        .enumerate()
        .map(|(i_l, l)| {
            l.chars()
                .enumerate()
                .filter_map(move |(i_c, c)| if c == '#' { Some((i_c, i_l)) } else { None })
        })
        .flatten()
        .collect();
    let sparse_grid = HashSet::from_iter(all_corners.iter().map(|(x, y)| (*x, *y)));

    let solution: i32 = if !args.second {
        find_squares(&all_corners, &sparse_grid)
    } else {
        find_rotated_squares(&all_corners, &sparse_grid)
    };

    result(solution, now.elapsed(), &args);
}
