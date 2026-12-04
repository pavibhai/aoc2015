const MULTIPLIER: u64 = 252533;
const DIVISOR: u64 = 33554393;
const START_CODE: u64 = 20151125;

pub fn generator(input: &str) -> (u32, u32) {
    let mut splits = input.trim().split(' ').rev();
    let col: u32 = splits.next().unwrap().trim_suffix('.').parse().unwrap();
    splits.next();
    let row: u32 = splits.next().unwrap().trim_suffix(',').parse().unwrap();
    (row, col)
}

pub fn part1(rc: &(u32, u32)) -> u64 {
    let mut curr = START_CODE;
    for _ in 1..find_sequence(rc.0, rc.1) {
        curr = next_code(curr);
    }
    curr
}

pub fn part2(_: &(u32, u32)) -> u64 {
    0
}

fn next_code(current: u64) -> u64 {
    (current * MULTIPLIER) % DIVISOR
}

fn find_sequence(row: u32, col: u32) -> u32 {
    let ridx = row + col - 1;
    let idx = ridx * (ridx - 1) / 2;
    idx + ridx - row + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "To continue, please consult the code grid in the manual.  Enter the code at row 2947, column 3029.
";

    #[test]
    fn test_generator() {
        let (r, c) = generator(INPUT);
        assert_eq!(r, 2947);
        assert_eq!(c, 3029);
    }

    #[test]
    fn test_part1() {
        assert_eq!(find_sequence(1, 1), 1);
        assert_eq!(find_sequence(2, 3), 9);
        assert_eq!(find_sequence(5, 2), 17);

        assert_eq!(part1(&(3, 3)), 1601130);
        assert_eq!(part1(&(4, 6)), 31527494);
    }

    #[test]
    fn test_repetition() {
        assert_eq!(next_code(20151125), 31916031);
        assert_eq!(next_code(31916031), 18749137);

        let mut curr = START_CODE;
        for _ in 0..10000000 {
            curr = next_code(curr);
        }
        println!("{}", curr);
    }
}
