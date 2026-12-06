#![feature(test)]

use crate::Buttons::{Append, Backspace, Divide, Multiply, Octal, Replace};
use itertools::Itertools;
use std::collections::HashSet;
use std::time::Instant;

enum Buttons {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Buttons {
    fn parse(s: &str) -> Self {
        match s {
            "[oct]" => Octal,
            "[bksp]" => Backspace,
            _ if &s[1..2] == "*" => Multiply(s[2..3].parse().unwrap()),
            _ if &s[1..2] == "/" => Divide(s[2..3].parse().unwrap()),
            _ if &s[2..3] == "-" => Replace(s[1..2].to_owned(), s[4..5].to_owned()),
            _ => Append(s[1..2].parse().unwrap()),
        }
    }

    fn press(&self, mut state: u32) -> u32 {
        match self {
            Append(i) => state * 10 + i,
            Multiply(i) => state * i,
            Divide(i) => state / i,
            Replace(i, j) => state.to_string().replace(i, j).parse().unwrap(),
            Octal => {
                let mut result = 0;
                let mut position = 1;

                loop {
                    let m = state % 8;
                    state /= 8;

                    result += m * position;
                    position *= 10;
                    if state == 0 {
                        break;
                    }
                }

                result
            }
            Backspace => state / 10,
        }
    }
}

fn parse() -> Vec<Buttons> {
    include_str!("input.txt")
        .split_ascii_whitespace()
        .map(Buttons::parse)
        .collect_vec()
}

fn process_states(buttons: &Vec<Buttons>, outs: &HashSet<u32>, states: &Vec<u32>) -> HashSet<u32> {
    states
        .iter()
        .cartesian_product(buttons)
        .map(|(state, button)| button.press(*state))
        .filter(|out| !outs.contains(out) && out.ilog10() < 4)
        .collect()
}

fn part1() -> u32 {
    let buttons = parse();

    let mut outs: HashSet<u32> = HashSet::from([0]);
    let mut states = vec![0];

    for _ in 0..3 {
        let new_outs = process_states(&buttons, &outs, &states);
        states = new_outs.iter().copied().collect();
        outs.extend(new_outs)
    }

    outs.iter().sum()
}

fn part2() -> u32 {
    let buttons = parse();

    let mut outs: HashSet<u32> = HashSet::from([0]);
    let mut states = vec![0];

    while states.len() > 0 {
        let new_outs = process_states(&buttons, &outs, &states);
        states = new_outs.iter().copied().collect();
        outs.extend(new_outs)
    }

    outs.iter().sum()
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 05 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 21505);
    assert_eq!(part2, 39105514);
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        b.iter(part1);
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        b.iter(part2);
    }
}
