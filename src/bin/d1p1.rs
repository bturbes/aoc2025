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
        |(point, count), turn| {
            let point = rotate(point, turn);
            if point == 0 {
                (point, count + 1)
            } else {
                (point, count)
            }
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

fn rotate(n: i32, turn: Turn) -> i32 {
    let n = match turn {
        Turn::Left(t) => n - t,
        Turn::Right(t) => n + t,
    };

    return n % 100;
}
