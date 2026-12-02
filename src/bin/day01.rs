use std::cmp::Reverse;

const INPUT: &str = include_str!("../inputs/day01.txt");

/// Every number in the input is below this, so a number can be used
/// directly as an index into an array of counts.
const MAX_NUMBER: usize = 1000;

/// Returns `(number, how often it occurs)` for every number in the input.
fn counts(input: &str) -> Vec<(i64, u32)> {
    let mut counts = [0u32; MAX_NUMBER];

    // Build each number digit by digit straight from the bytes, which is
    // much cheaper than `lines()` + `parse()`.
    let mut n = 0;
    let mut in_number = false;
    for &b in input.as_bytes() {
        if b.is_ascii_digit() {
            n = n * 10 + (b - b'0') as usize;
            in_number = true;
        } else if in_number {
            counts[n] += 1;
            n = 0;
            in_number = false;
        }
    }
    // The last line may not end with a newline.
    if in_number {
        counts[n] += 1;
    }

    counts
        .iter()
        .enumerate()
        .filter(|&(_, &count)| count > 0)
        .map(|(n, &count)| (n as i64, count))
        .collect()
}

fn part1(input: &str) -> i64 {
    let mut pairs = counts(input);
    // Moves the three most common numbers to the front without sorting the rest.
    pairs.select_nth_unstable_by_key(2, |&(_, count)| Reverse(count));

    pairs[..3].iter().map(|&(n, _)| n).product()
}

fn part2(input: &str) -> i64 {
    let mut pairs = counts(input);
    // Moves the three least common numbers to the front without sorting the rest.
    pairs.select_nth_unstable_by_key(2, |&(_, count)| count);

    pairs[..3].iter().map(|&(n, _)| n).product()
}

fn main(){
    aoc26::run("Part 1", INPUT, part1);
    aoc26::run("Part 2", INPUT, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const TEST_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST_INPUT), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST_INPUT), 193050);
    }
}
