use aochelpers::{Coordinate, get_daily_input};
use std::{collections::{HashMap, VecDeque}, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(6,2026)?;
    let grid = parse_data(&data);
    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid, "2026", Coordinate { x: 47, y: 30 }, Coordinate { x: 29, y: 59 }));

    Ok(())
}

fn part2<'a>(grid: &HashMap<&'a str, Vec<&'a str>>, sought: &'a str, fix_one: Coordinate<i32>, fix_two: Coordinate<i32>) -> String {
    for connections in grid.values().filter(|&v| v.len() ==2) { 
        let x_increments = distances_from_edge(grid, connections[0]);
        let y_increments = distances_from_edge(grid, connections[1]);
        let mut coords = HashMap::new();
        for loc in grid.keys() {
            coords.insert(loc, Coordinate{x: x_increments.get(loc).unwrap(), y: y_increments.get(loc).unwrap()});
        }
        let one = coords.get(&"1").unwrap();
        let two = coords.get(&"2").unwrap();
        let goal_location = *coords.get(&sought).unwrap();

        if one.x - two.x == fix_one.x - fix_two.x && one.y - two.y ==  fix_one.y - fix_two.y { // We don't actually need all three to get the right answer
            let y_diff = fix_one.y - one.y;
            let x_diff = fix_one.x - one.x;
            return format!("{},{}", goal_location.x + x_diff, goal_location.y + y_diff);
        } else if one.y - two.y == fix_one.x - fix_two.x && one.x - two.x ==  fix_one.y - fix_two.y{
            // The grid is reflected in x = y;
            let y_diff = fix_one.x - one.y;
            let x_diff = fix_one.y - one.x;
            return format!("{},{}", goal_location.y + y_diff, goal_location.x + x_diff);
        }       
    }
    "No Answer". to_string()
}

fn distances_from_edge<'a>(grid: &HashMap<&'a str, Vec<&'a str>>, next_right: &'a str) -> HashMap<&'a str, i32> {
    let mut unvisited = VecDeque::new();
    unvisited.push_back(next_right);
    let mut distances_from_edge = HashMap::new();
    while let Some(next) = unvisited.pop_front() {
        if distances_from_edge.contains_key(next) {
            continue;
        }
        let neighbours =  grid.get(next).unwrap();
        if neighbours.len() < 4 {
            distances_from_edge.insert(next, 0);
        }
        if neighbours.len() == 3 {
            neighbours.iter().for_each(|n| unvisited.push_back(n));
        }
    }

    for edge_member in distances_from_edge.keys() {
        for neighbour in grid.get(*edge_member).unwrap() {
            if !distances_from_edge.contains_key(neighbour) {
                unvisited.push_back(neighbour);
            }
        }
    }

    while let Some(loc) = unvisited.pop_front() {
        if distances_from_edge.contains_key(loc) {
            continue;
        }
        let conns = grid.get(loc).unwrap();
        if let Some(shortest) = conns.iter().flat_map(|c| distances_from_edge.get(c)).min() {
                distances_from_edge.insert(loc, *shortest +1);
        }
        for next in conns.iter() {
            if !distances_from_edge.contains_key(next) {
                unvisited.push_back(next);
            }
        }
    }
    distances_from_edge
}


fn part1<'a>(grid: &HashMap<&'a str, Vec<&'a str>>) -> &'a str {
    let mut distances_from_edge = HashMap::new();
    let mut unvisited: VecDeque<&'a str> = VecDeque::new();
    for (node, conns) in grid.iter() {
        if conns.len() < 4 {
            distances_from_edge.insert(*node, 0);
            conns.iter().for_each(|c| unvisited.push_back(*c));
        }
    }
    
    while let Some(loc) = unvisited.pop_front() {
        if distances_from_edge.contains_key(loc) {
            continue;
        }
        let conns = grid.get(&loc).unwrap();
        if let Some(shortest) = conns.iter().flat_map(|c| distances_from_edge.get(c)).min() {
                distances_from_edge.insert(loc, *shortest +1);
        }
        for next in conns.iter() {
            if !distances_from_edge.contains_key(next) {
                unvisited.push_back(next);
            }
        }
    }

    let mut winner = "";
    let mut winning_dist = 0;
    for (node,dist) in distances_from_edge {
        if dist > winning_dist {
            winner = node;
            winning_dist = dist;
        }
    }
    winner
}

fn parse_data(data: &str) -> HashMap<&str, Vec<&str>> {
    let mut grid: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in data.lines() {
        let mut tokens = line.split('-');
        let left = tokens.next().unwrap();
        for right in tokens.next().unwrap().split(',') {
            grid.entry(left).or_default().push(right);
            grid.entry(right).or_default().push(left);
        }
    }

    grid
}

#[cfg(test)]
mod tests {

    const TESTDATA: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    const P2TEST: &str = "1-2,6
3-2,8,4
7-2,6,8
4-9,5
9-8,10
5-10
11-6,12
12-7,13
13-8,14
14-9,15
15-10";
    use super::*;
    #[test]
    fn test_p1() {

        let grid = parse_data(TESTDATA);
        assert_eq!(part1(&grid), "6");
    }
    #[test]
    fn test_distances_from_edge() {

        let grid: HashMap<&str, Vec<&str>> = parse_data(P2TEST);
        let dists =  distances_from_edge(&grid,  "2");
        assert_eq!(dists.get("8"), Some(1).as_ref());
        assert_eq!(dists.get("15"), Some(2).as_ref());

        let dists =  distances_from_edge(&grid,  "6");
        assert_eq!(dists.get("10"), Some(4).as_ref());
        assert_eq!(dists.get("8"), Some(2).as_ref());
    }
    #[test]
    fn test_part2() {
        let grid: HashMap<&str, Vec<&str>> = parse_data(TESTDATA);
        assert_eq!(part2(&grid, "7", Coordinate { x: 11, y: 20 }, Coordinate { x: 10, y: 22 }), "12,22");
    }

}