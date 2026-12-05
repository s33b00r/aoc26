use std::{collections::HashMap, time::Instant};
use y26::{args, result};

const BIN: &str = env!("CARGO_BIN_NAME");

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let mut distance: HashMap<(char, char), i32> = HashMap::new();
    for (s_i, s_c) in "roygbv".char_indices() {
        for (e_i, e_c) in "roygbv".char_indices() {
            let mut dist = e_i as i32 - s_i as i32;
            if dist == 0 {
                dist = 6;
            } else if dist < 0 {
                dist = dist + 6;
            }
            distance.insert((s_c, e_c), dist);
        }
    }

    let solution: i32 = if !args.second {
        args.input
            .chars()
            .filter(|c| c.is_alphabetic())
            .fold(('r', 0), |(pos, dist), c| {
                (c, dist + distance.get(&(pos, c)).unwrap())
            })
            .1
    } else {
        let mut count: HashMap<char, i32> = HashMap::new();
        for c in args.input.chars() {
            if !count.contains_key(&c) {
                count.insert(c, 0);
            }
            count.insert(c, 1 + count[&c]);
        }
        let mut prev = 'r';
        let mut total = 0;
        for c in "rvbgyo".chars() {
            if !count.contains_key(&c) {
                continue;
            }
            total += (count[&c] - 1) * 6 + distance[&(prev, c)];
            prev = c;
        }
        total
    };

    result(solution, now.elapsed(), &args);
}
