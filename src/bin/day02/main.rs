#![feature(test)]

use itertools::Itertools;
use std::time::Instant;

const N: usize = 6;

fn colour_to_index(colour: char) -> usize {
    match colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected colour"),
    }
}

fn part1() -> usize {
    ("r".to_owned() + include_str!("input.txt"))
        .trim()
        .chars()
        .map(colour_to_index)
        .tuple_windows()
        .map(|(i, j)| (N + j - i - 1) % N + 1)
        .sum()
}

fn part2() -> usize {
    include_str!("input.txt")
        .trim()
        .chars()
        .map(colour_to_index)
        .sorted_unstable()
        .tuple_windows()
        .fold(N, |acc, (i, j)| acc + N + i - j)
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 02 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 3270);
    assert_eq!(part2, 5431);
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
