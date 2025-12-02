use std::{
    fs::File,
    io::{BufRead, BufReader},
};

enum Turn {
    Left(i32),
    Right(i32),
}

fn main() {
    let file = File::open("inputs/d1.txt").unwrap();
    let lines = BufReader::new(file).lines();
    let (_, count) = lines.flatten().map(|line| parse_turn(line.as_str())).fold(
        (50, 0),
        |(position, hits), turn| {
            let (new_position, new_hits) = rotate(position, &turn);
            (new_position, hits + new_hits)
        },
    );

    println!("{}", count);
}

fn parse_turn(line: &str) -> Turn {
    let direction = line.chars().nth(0).expect("missing direction");
    let n = line[1..].parse::<i32>().expect("input was not a number");

    match direction {
        'L' => Turn::Left(n),
        'R' => Turn::Right(n),
        _ => panic!("invalid direction"),
    }
}

fn rotate(position: i32, turn: &Turn) -> (i32, i32) {
    let delta: i32 = match turn {
        Turn::Left(t) => t * -1,
        Turn::Right(t) => t * 1,
    };
    let overflow_position = position + delta;
    let new_position = overflow_position.rem_euclid(100);
    let mut hits = (overflow_position / 100).abs();
    // There has to be a better way to handle this edge case but fuuu
    if position != 0 && overflow_position <= 0 {
        hits += 1;
    }

    return (new_position, hits);
}
