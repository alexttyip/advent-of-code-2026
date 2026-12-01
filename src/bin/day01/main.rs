#![feature(test)]

use itertools::Itertools;
use std::time::Instant;

fn part1() -> u64 {
    include_str!("input.txt")
        .lines()
        .flat_map(str::parse::<u64>)
        .counts()
        .iter()
        .sorted_unstable_by_key(|(_, v)| *v)
        .rev()
        .take(3)
        .map(|(k, _)| k)
        .product()
}

fn part2() -> u64 {
    include_str!("input.txt")
        .lines()
        .flat_map(str::parse::<u64>)
        .counts()
        .iter()
        .sorted_unstable_by_key(|(_, v)| *v)
        .take(3)
        .map(|(k, _)| k)
        .product()
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 01 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 52416072);
    assert_eq!(part2, 21901376);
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
