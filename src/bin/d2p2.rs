use std::{
    fs::File,
    io::{BufRead, BufReader},
};

struct IdRange {
    start: u64,
    end: u64,
}

fn main() {
    let file = File::open("inputs/d2.txt").unwrap();
    let invalid_total: u64 = BufReader::new(file)
        .split(b',')
        .flatten()
        .map(parse_range)
        .map(|range| invalid_ids_for_range(range))
        .flatten()
        .sum();

    println!("{}", invalid_total);
}

fn parse_range(raw: Vec<u8>) -> IdRange {
    let mut split = raw.split(|c| *c == b'-');
    let start = String::from_utf8(split.next().expect("missing start").to_vec())
        .expect("start invalid utf8")
        .trim()
        .parse()
        .expect("start not valid integer");
    let end = String::from_utf8(split.next().expect("missing end").to_vec())
        .expect("end invalid utf8")
        .trim()
        .parse()
        .expect("end not valid integer");

    IdRange {
        start: start,
        end: end,
    }
}

fn invalid_ids_for_range(range: IdRange) -> impl Iterator<Item = u64> {
    (range.start..=range.end).filter(|n| !is_valid_id(*n))
}

// I hate everything about what I've done here
fn is_valid_id(n: u64) -> bool {
    let n_str = n.to_string();
    let n_len = n_str.len();

    for i in 1..=n_len / 2 {
        let maybe_repeats = &n_str[0..i];
        let mut repeats = true;

        for j in (i..n_len).step_by(i) {
            if j + i > n_len {
                repeats = false;
                break;
            }
            let to_check = &n_str[j..j + i];
            if to_check != maybe_repeats {
                repeats = false;
                break;
            }
        }

        if repeats {
            return false;
        }
    }

    return true;
}
