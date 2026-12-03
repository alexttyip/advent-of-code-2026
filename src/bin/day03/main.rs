#![feature(test)]

use itertools::Itertools;
use num::Complex;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::time::Instant;

fn parse() -> HashSet<Complex<isize>> {
    include_str!("input.txt").lines().enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate()
                .map(move |(x, c)| (x, y, c))
        })
        .filter_map(|(x, y, c)| (c == '#').then_some(Complex::new(x as isize, y as isize)))
        .collect()
}

fn complex_cmp(n1: &&Complex<isize>, n2: &&Complex<isize>) -> Ordering {
    n1.im.cmp(&n2.im).then_with(|| n1.re.cmp(&n2.re))
}

fn get_other_corners(
    tree1: &Complex<isize>,
    tree2: &Complex<isize>,
) -> (Complex<isize>, Complex<isize>) {
    let delta = (tree2 - tree1) * Complex::i();
    (tree1 + delta, tree2 + delta)
}

fn solve(part2: bool) -> usize {
    let trees = parse();

    trees
        .iter()
        .sorted_unstable_by(complex_cmp)
        .tuple_combinations()
        .filter(|(&tree1, &tree2)| {
            if part2 {
                (tree2 - tree1).re > 0
            } else {
                (tree2 - tree1).im == 0
            }
        })
        .map(|(tree1, tree2)| get_other_corners(tree1, tree2))
        .filter(|(tree3, tree4)| trees.contains(tree3) && trees.contains(tree4))
        .count()
}

fn part1() -> usize {
    solve(false)
}

fn part2() -> usize {
    solve(true)
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 03 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 359);
    assert_eq!(part2, 1945);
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
