use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use y26::{args, result};

const BIN: &str = env!("CARGO_BIN_NAME");

fn add_neighbors(full_map: &mut HashMap<u32, HashSet<u32>>, neighbor: &str) {
    let (main_node, other_nodes) = neighbor.split_once('-').unwrap();
    let main_node = u32::from_str_radix(main_node, 10).unwrap();

    if !full_map.contains_key(&main_node) {
        full_map.insert(main_node, HashSet::new());
    }

    let other_nodes: Vec<u32> = other_nodes
        .split(',')
        .map(|s| u32::from_str_radix(s, 10).unwrap())
        .collect();

    for n in other_nodes {
        if !full_map.contains_key(&n) {
            full_map.insert(n, HashSet::new());
        }
        full_map.get_mut(&main_node).unwrap().insert(n);
        full_map.get_mut(&n).unwrap().insert(main_node);
    }
}

fn create_grid(full_map: &HashMap<u32, HashSet<u32>>) -> Vec<Vec<u32>> {
    let mut grid: Vec<Vec<u32>> = vec![vec![], vec![]];

    // Add arbitrary corner
    for (n, neighbors) in full_map {
        if neighbors.len() == 2 {
            grid[0].push(*n);
            for (y, c_n) in neighbors.iter().enumerate() {
                grid[y].push(*c_n);
            }
            break;
        }
    }

    // Populate grid from corner
    let mut known_width = usize::MAX;
    let mut known_height = usize::MAX;
    loop {
        if grid.iter().all(|r| r.len() == known_width) {
            break;
        }
        for y in (0..grid.len()).rev() {
            let x = grid[y].len() - 1;
            if x > known_width || y > known_height {
                continue;
            }

            let light = grid[y][x];
            let neighbors = full_map.get(&light).unwrap();
            if x == 0 {
                let potential_right_neighbors = full_map.get(&grid[y - 1][x + 1]).unwrap();
                let right_neighbor = neighbors
                    .iter()
                    .filter(|n| potential_right_neighbors.contains(n) && **n != grid[y - 1][x])
                    .next()
                    .unwrap();
                grid[y].push(*right_neighbor);

                if neighbors.len() == 2 {
                    known_height = y + 1;
                    continue;
                }
                let down_neighbor = neighbors
                    .iter()
                    .filter(|n| *n != right_neighbor && **n != grid[y - 1][x])
                    .next()
                    .unwrap();
                grid.push(vec![*down_neighbor]);
            } else if y == 0 {
                if neighbors.len() == 2 {
                    known_width = x + 1;
                    continue;
                }
                let right_neighbor = neighbors
                    .iter()
                    .filter(|n| **n != grid[y][x - 1] && **n != grid[y + 1][x])
                    .next()
                    .unwrap();
                grid[y].push(*right_neighbor);
            } else {
                if x == known_width - 1 {
                    continue;
                }
                let potential_right_neighbors = full_map.get(&grid[y - 1][x + 1]).unwrap();
                let right_neighbor = neighbors
                    .iter()
                    .filter(|n| potential_right_neighbors.contains(n) && **n != grid[y - 1][x])
                    .next()
                    .unwrap();
                grid[y].push(*right_neighbor);
                if y == known_height - 1 && grid[y].len() == known_width {
                    break;
                }
            }
        }
    }

    grid
}

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let mut full_map = HashMap::new();
    args.input
        .lines()
        .for_each(|l| add_neighbors(&mut full_map, l));
    let grid = create_grid(&full_map);

    let solution: u32 = if !args.second {
        grid[grid.len() / 2][grid[0].len() / 2]
    } else {
        let e_c1 = (47, 30);
        let e_c2 = (29, 59);
        let e_c3 = (56, 35);
        let mut c1 = (i32::MAX, i32::MAX);
        let mut c2 = (i32::MAX, i32::MAX);
        let mut c3 = (i32::MAX, i32::MAX);
        let mut c2026 = (i32::MAX, i32::MAX);
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                match grid[y][x] {
                    1 => c1 = (x as i32, y as i32),
                    2 => c2 = (x as i32, y as i32),
                    3 => c3 = (x as i32, y as i32),
                    2026 => c2026 = (x as i32, y as i32),
                    _ => {}
                }
            }
        }
        // Rotate
        loop {
            if e_c1.0 - e_c2.0 == c1.0 - c2.0 && e_c1.0 - e_c3.0 == c1.0 - c3.0 {
                break;
            }
            c1 = (grid.len() as i32 - 1 - c1.1, c1.0);
            c2 = (grid.len() as i32 - 1 - c2.1, c2.0);
            c3 = (grid.len() as i32 - 1 - c3.1, c3.0);
            c2026 = (grid.len() as i32 - 1 - c2026.1, c2026.0);
        }
        if e_c1.1 - e_c2.1 != c1.1 - c2.1 || e_c1.1 - e_c3.1 != c1.1 - c3.1 {
            c1 = (c1.0, grid.len() as i32 - 1 - c1.1);
            c2026 = (c2026.0, grid.len() as i32 - 1 - c2026.1);
        }
        let to_translate = (e_c1.0 - c1.0, e_c1.1 - c1.1);

        println!("{},{}", c2026.0 + to_translate.0, c2026.1 + to_translate.1);
        0
    };

    result(solution, now.elapsed(), &args);
}
