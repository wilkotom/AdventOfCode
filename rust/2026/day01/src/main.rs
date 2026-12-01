use aochelpers::get_daily_input;
use std::{collections::HashMap, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(1,2026)?;
    let nums = data.lines().map(|l| l.parse::<i64>().unwrap()).collect::<Vec<_>>();
    let (part1, part2) = solve(&nums);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve(data: &[i64]) -> (i64, i64) {
    let mut counter: HashMap<i64, usize> = HashMap::new();
    data.iter().for_each(|e| *counter.entry(*e).or_default() +=1);
    let mut sorted = counter.iter().collect::<Vec<_>>();
    sorted.sort_unstable_by(|(_,a), (_,b)| b.cmp(a));
    let part1: i64 = sorted.iter().take(3).fold(1, |acc, (n,_)| acc * *n);
    let part2: i64 = sorted.iter().rev().take(3).fold(1, |acc, (n,_)| acc * *n);

    (part1, part2)
}


#[cfg(test)]
mod tests {

    const TESTDATA: &str = "57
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

    use super::*;
    #[test]
    fn test_p1() {
        let nums = TESTDATA.lines().map(|l| l.parse::<i64>().unwrap()).collect::<Vec<_>>();
        let (p1, _) = solve(&nums);
        assert_eq!(p1, 186276)
    }
    #[test]
        fn test_p2() {
    }

}