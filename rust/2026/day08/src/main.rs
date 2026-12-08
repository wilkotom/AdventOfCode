use aochelpers::get_daily_input;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(8,2026)?;
    let (seed,start,length) = parse_data(&data);
    println!("Part 1: {}", solve(seed, start, length));
    println!("Part 2: {}", solve(seed, 100000000000000+ start, length));

    Ok(())
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();
    for pos in start..start+length {
        password.push(get_letter_from_pos(seed, pos-1));
    }
    password
}

fn get_letter_from_pos(seed: &str, mut pos: usize) -> char{

    while pos >= seed.len(){
        // We're offset from the triangle numbers by the length of the seed
        let triangle_index = pos - seed.len();

        // Triangle root formula to get the level in the triangle of a from an entry
        let triangle_root = (((8 * triangle_index + 1) as f64).sqrt() as usize).div_ceil(2);

        // Ecah row is backwards, so we need to work backward from the nth triangle number
        let level_offset = triangle_index - triangle_root * (triangle_root - 1) / 2;

        pos = 2 * triangle_root - 2 - level_offset;
    }
    seed.chars().nth(pos).unwrap()
}

fn parse_data(data: &str) -> (&str, usize, usize) {
    let mut lines = data.lines();
    let seed = &lines.next().unwrap()[6..];
    let start = lines.next().unwrap()[16..].parse::<usize>().unwrap();
    let length = lines.next().unwrap()[17..].parse::<usize>().unwrap();

    (seed,start,length)
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_solve() {
        let data = "Seed: abcde
Password start: 60
Password length: 8";
        let (seed,start,length) = parse_data(data);
        assert_eq!(seed, "abcde");
        assert_eq!(start, 60);
        assert_eq!(length, 8);
    }


}