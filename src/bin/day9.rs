use std::io::BufRead;

use itertools::Itertools;

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| {
            l.unwrap()
                .split(',')
                .map(|x| x.parse::<i64>().unwrap())
                .collect_tuple::<(_, _)>()
                .unwrap()
        })
        .collect_vec();
    println!("{}", part1(&input));
    println!("{}", part2());
}

fn part1(input: &[(i64, i64)]) -> i64 {
    input
        .iter()
        .combinations(2)
        .map(|best_rectangle| {
            let width = (best_rectangle[0].0 - best_rectangle[1].0).abs() + 1;
            let height = (best_rectangle[0].1 - best_rectangle[1].1).abs() + 1;
            width * height
        })
        .max()
        .unwrap()
}
fn part2() -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        let input = [
            (7, 1),
            (11, 1),
            (11, 7),
            (9, 7),
            (9, 5),
            (2, 5),
            (2, 3),
            (7, 3),
        ];

        assert_eq!(50, part1(&input));
    }
}
