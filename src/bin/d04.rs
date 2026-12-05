use std::time::Instant;
use y26::{args, result};

const BIN: &str = env!("CARGO_BIN_NAME");

fn find_minimal_repeating(s: &str) -> u32 {
    for i in 1..s.len() {
        let mut pattern = s[..i].to_string();

        let mut matched = true;
        for c_i in 0..s.len() {
            let c_p_i = c_i % pattern.len();
            let c_s = s.chars().nth(c_i).unwrap();
            let c_p = pattern.chars().nth(c_p_i).unwrap();

            if c_s != c_p {
                if c_p != '?' && c_s != '?' {
                    matched = false;
                    break;
                }
                if c_s != '?' {
                    unsafe {
                        pattern.as_bytes_mut()[c_p_i] = c_s as u8;
                    }
                }
            }
        }
        if matched {
            return pattern.len() as u32;
        }
    }

    s.len() as u32
}

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let solution: u32 = if !args.second {
        args.input.lines().map(|l| find_minimal_repeating(l)).sum()
    } else {
        find_minimal_repeating(&args.input.replace("\n", ""))
    };

    result(solution, now.elapsed(), &args);
}
