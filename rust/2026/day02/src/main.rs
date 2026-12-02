use aochelpers::get_daily_input;
use std::{char, collections::{HashMap, HashSet}, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(2,2026)?;
    println!("Part 1: {}", part1(&data));
    println!("Part 2: {}", part2(&data));

    Ok(())
}

fn part1(data: &str) -> usize {
    let mut pointer = 0;
    let waypoints = ['r','o','y','g','b','v'];
    for char in data.chars(){
        pointer +=1;
        while waypoints[pointer % waypoints.len()] != char {
            pointer +=1;
        }
    }
    pointer
}

fn part2(data: &str) -> usize {
    let mut unique_instructions = data.chars().collect::<HashSet<_>>();
    let waypoints = ['r','o','y','g','b','v'];
    // The longest step is always from a letter to the next letter of the same type, 
    // so we only need to find cost of the steps that take us from one letter to a
    // different one.
    let mut pointer = (data.len() - unique_instructions.len()) * 6;
    while !unique_instructions.is_empty() {
        let mut winning_instr = 'x';
        let mut best_move_result = pointer;
        for candidate in &unique_instructions {
            let mut possible_pointer = pointer +1;
            while waypoints[possible_pointer % waypoints.len()] != *candidate {
                possible_pointer +=1;
            }
            if possible_pointer >  best_move_result {
                best_move_result = possible_pointer;
                winning_instr = *candidate;
            }
        }
        pointer = best_move_result;
        unique_instructions.remove(&winning_instr);
    }
    pointer
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_p1() {

        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);


    }
    #[test]
    fn test_p2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);

    }

}