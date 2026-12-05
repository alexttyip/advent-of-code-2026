#![feature(test)]

use itertools::Itertools;
use std::time::Instant;

fn check_length(line: &str, length: usize) -> bool {
    (0..length).all(|offset| {
        line.chars()
            .enumerate()
            .filter_map(|(i, c)| (i % length == offset && c != '?').then_some(c))
            .all_equal()
    })
}

fn part1() -> usize {
    include_str!("input.txt")
        .lines()
        .filter_map(|line| (1..=line.len()).find_or_first(|length| check_length(&line, *length)))
        .sum()
}

fn part2() -> usize {
    let line = include_str!("input.txt").replace('\n', "");

    (1..=line.len())
        .find_or_first(|length| check_length(&line, *length))
        .unwrap()
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 04 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 8064);
    assert_eq!(part2, 1640);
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
