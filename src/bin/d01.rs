use std::{collections::HashMap, time::Instant};
use y26::{args, result};

const BIN: &str = env!("CARGO_BIN_NAME");

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let mut res_map: HashMap<u32, u32> = HashMap::new();
    for item in args.input.lines().map(|l| l.parse::<u32>().unwrap()) {
        if let Some(v) = res_map.get_mut(&item) {
            *v = *v + 1;
        } else {
            res_map.insert(item, 1);
        }
    }
    let mut resulting_vec: Vec<(u32, u32)> = res_map.iter()
        .map(|(k, v)| (*k, *v)).collect();
    
    let solution: u32 = if !args.second {
        resulting_vec.sort_by(|(_, b1), (_, b2)| b2.cmp(b1));
        resulting_vec.iter().take(3).fold(1, |acc, (v, _)| acc * v)
    } else {
        resulting_vec.sort_by(|(_, b1), (_, b2)| b1.cmp(b2));
        resulting_vec.iter().take(3).fold(1, |acc, (v, _)| acc * v)
    };

    result(solution, now.elapsed(), &args);
}
