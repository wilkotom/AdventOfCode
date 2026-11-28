use aochelpers::get_daily_input;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(10,2026)?;
    let (part1, part2) = solve(&data);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve(data: &str) -> (i32,i32) {

    (0, 0)
}

#[cfg(test)]
mod tests {

    const TESTDATA: &str = "";
    use super::*;
    #[test]
    fn test_p1() {
    }
    #[test]
        fn test_p2() {


    }

}