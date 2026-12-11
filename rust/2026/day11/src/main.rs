use aochelpers::get_daily_input;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(11,2026)?;
    println!("Part 1: {}", part1(&data, 2026));
    println!("Part 2: {}", part2(&data,2026));

    Ok(())
}

fn part2(data:&str, target: i64) -> i64 {
    part2_ranges(data, target).iter().map(|(a,b)| b - a + 1).sum()
} 

fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if intervals.is_empty() {
        return Vec::new();
    }
    let mut new_intervals = Vec::new();
    intervals.sort();
    let (mut start, mut end) = intervals[0];
    for &(next_start, next_end) in &intervals[1..] {
        if next_start <= end +1 {
            end = end.max(next_end);
        } else {
            new_intervals.push((start, end));
            start = next_start;
            end = next_end;
        }
    }
    new_intervals.push((start,end));

    new_intervals
}

fn part2_ranges(data: &str, target: i64) -> Vec<(i64, i64)> {
    let mut possibilities = vec![(target, target)];
    for line in data.lines().rev() {
        let tokens = line.split_ascii_whitespace().collect::<Vec<_>>();
        let mut new_possibilities = Vec::new();
        for &(mut start, mut end) in &possibilities {
            let (mut min, mut max) = match (tokens[2], tokens[3], tokens[4]) {
                ("acc", "+", n) | (n, "+", "acc" )=> { let n: i64 = n.parse().unwrap(); (start - n, end - n) }
                ("acc", "-", n) => { let n: i64 = n.parse().unwrap(); (start + n, end + n) }
                (n, "-", "acc") => { let n: i64 = n.parse().unwrap(); (n - end, n - start) }
                _ => unimplemented!()
            };
            if tokens.len() == 5 {
                new_possibilities.push((min, max));
                continue;
            }
            let check_value: i64 = tokens[8].parse().unwrap();
            match tokens[7] {
                ">" => { end = end.min(check_value); min = min.max(check_value + 1); }
                "<" => { start = start.max(check_value); max = max.min(check_value - 1); }
                _ => unimplemented!()
            }
            if start <= end { new_possibilities.push((start, end)); }
            if min <= max { new_possibilities.push((min, max)); }
        }
        possibilities = merge_intervals(new_possibilities);
    }
    possibilities
}

fn part1(data: &str, mut acc: i64) -> i64 {

    for line in data.lines() {
        let tokens = line.split_ascii_whitespace().collect::<Vec<_>>();
        if tokens.len() == 9 {
            let left = tokens[6].parse().unwrap_or(acc);
            let right = tokens[8].parse().unwrap_or(acc);
            if tokens[7] == ">" && left <= right || tokens[7] == "<" && left >= right{
                continue;
            }
        }
        let left = tokens[2].parse().unwrap_or(acc);
        let right = tokens[4].parse().unwrap_or(acc);
        acc = if tokens[3] == "+" { left + right } else {left - right};
    }


acc
}

#[cfg(test)]
mod tests {

    const TESTDATA: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    use super::*;
    #[test]
    fn test_p1() {
        assert_eq!(part1(TESTDATA, 2026), 3545);
    }
    #[test]
    fn test_p2() {
        assert_eq!(
            part2(TESTDATA, 2026),40);
    }
    #[test]
    fn test_merge_intervals() {
        assert_eq!(merge_intervals(vec![(1,3),(2,4)]), vec![(1,4)]);
        assert_eq!(merge_intervals(vec![(1,2),(3,4)]), vec![(1,4)]);
        assert_eq!(merge_intervals(vec![(3,4),(1,2)]), vec![(1,4)]);
        assert_eq!(merge_intervals(vec![(1,2),(4,5)]), vec![(1,2),(4,5)]);
        assert_eq!(merge_intervals(vec![(4,5),(1,2)]), vec![(1,2),(4,5)]);
        assert_eq!(merge_intervals(vec![(1,5),(2,3)]), vec![(1,5)]);
    }

}