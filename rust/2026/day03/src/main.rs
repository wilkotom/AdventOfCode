use aochelpers::{Coordinate, get_daily_input};
use std::{collections::HashSet, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(3,2026)?;
    let forest = parse_data(&data);
    
    println!("Part 1: {}", part1(&forest));
    println!("Part 2: {}", part2(&forest));

    Ok(())
}

fn part1(forest: &HashSet<Coordinate<i32>>) -> usize {
    let mut answer = 0;
    let bounds = Coordinate{
        x: forest.iter().map(|c| c.x).max().unwrap_or(0), 
        y: forest.iter().map(|c| c.y).max().unwrap_or(0)};
    for tree in forest {
        let mut side = 1;
        while tree.x +side <= bounds.x && tree.y +side <= bounds.y {
            let corners = [Coordinate{x: tree.x + side, y: tree.y}, 
                Coordinate{x: tree.x, y: tree.y+ side}, 
                Coordinate{x: tree.x + side, y: tree.y + side}];
            if corners.iter().all(|c| forest.contains(c)) {
                answer +=1;
            }
            side +=1;
        }
    }
    answer
}

fn part2(forest: &HashSet<Coordinate<i32>>) -> usize {
    let mut answer = 0;
    for tree in forest {
        // find all possible corners in the quadrant c.x > t.x &&  t.y <= c.y
        // use that to find the two missing tree positions
        for possible_pair in forest {
            if possible_pair.x > tree.x && possible_pair.y >= tree.y {
                let offset_x = possible_pair.x - tree.x;
                let offset_y = possible_pair.y - tree.y;
                let bottom_right = Coordinate{x: possible_pair.x - offset_y, y: possible_pair.y + offset_x};
                let bottom_left = Coordinate{x: tree.x - offset_y, y: tree.y + offset_x};
                if [&bottom_left, &bottom_right].iter().all(|t| forest.contains(t)) {
                    answer +=1;
                }
            }
        } 
    }
    answer
}

fn parse_data(data: &str) -> HashSet<Coordinate<i32>> {
    let mut forest = HashSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            if c == '#' {
                forest.insert(Coordinate { x: x as i32, y:y as i32 });
            }
        }
    }
    forest
}

#[cfg(test)]
mod tests {



    const P1TESTDATA: &str = "#####
#####
#####
#####
#####";

const P2TESTDATA: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    use super::*;
    #[test]
    fn test_p1() {
        let forest = parse_data(P1TESTDATA);
        assert_eq!(part1(&forest),30);
    }
    #[test]
    fn test_p2() {
        let forest = parse_data(P2TESTDATA);
        assert_eq!(part2(&forest), 5);


    }

}