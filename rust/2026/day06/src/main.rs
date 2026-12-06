use aochelpers::{Coordinate, get_daily_input};
use std::{collections::{HashMap, VecDeque}, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(6,2026)?;
    let grid = parse_data(&data);
    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));

    Ok(())
}

fn part2<'a>(grid: &HashMap<&'a str, Vec<&'a str>>) -> String {
    for connections in grid.values().filter(|&v| v.len() ==2) { 
        let x_increments = distances_from_edge(grid, connections[0]);
        let y_increments = distances_from_edge(grid, connections[1]);
        let mut coords = HashMap::new();
        
        for loc in grid.keys() {
            coords.insert(loc, Coordinate{x: x_increments.get(loc).unwrap(), y: y_increments.get(loc).unwrap()});
        }
        let one = coords.get(&"1").unwrap();
        let two = coords.get(&"2").unwrap();
        if one.x - two.x == 47 -29 && one.y - two.y ==  30 - 59 { // We don't actually need all three to get the right answer
            let twentytwentysix = *coords.get(&"2026").unwrap();
            let y_diff = 30 - one.y;
            let x_diff = 47 - one.x;
            return format!("{},{}", twentytwentysix.x + x_diff, twentytwentysix.y + y_diff);
        } else if one.y - two.y == 47 - 29 && one.x - two.x ==  30 - 59 {
            // The grid is reflected in x = y;
            let twentytwentysix = *coords.get(&"2026").unwrap();
            let y_diff = 47 - one.y;
            let x_diff = 30 - one.x;
            return format!("{},{}", twentytwentysix.y + y_diff, twentytwentysix.x + x_diff);
        }       
    }
    "No Answer". to_string()
}

fn distances_from_edge<'a>(grid: &HashMap<&'a str, Vec<&'a str>>, next_right: &'a str) -> HashMap<&'a str, i32> {
    let mut unvisited = VecDeque::new();
    unvisited.push_back(next_right);
    let mut distances_from_edge = HashMap::new();
    while let Some(next) = unvisited.pop_front() {
        if distances_from_edge.contains_key(&next) {
            continue;
        }
        let neighbours =  grid.get(&next).unwrap();
        if neighbours.len() < 4 {
            distances_from_edge.insert(next, 0);
        }
        if neighbours.len() == 3 {
            neighbours.iter().for_each(|n| unvisited.push_back(n));
        }
    }

    let mut new_pairs = Vec::new();
    while distances_from_edge.len() < grid.len() {
        new_pairs.clear();
        // O(n^2) solution. We could be more sensible about this but I don't have time
        for (node, conns) in grid.iter() {
            if !distances_from_edge.contains_key(node)
                && let Some(shortest) = conns.iter().flat_map(|c| distances_from_edge.get(c)).min() {

                    new_pairs.push((node, *shortest +1));
                };
        }
        new_pairs.iter().for_each(|(k,v)| {distances_from_edge.insert(*k, *v);});
        }
        distances_from_edge
}


fn part1<'a>(grid: &HashMap<&'a str, Vec<&'a str>>) -> &'a str {
    let mut distances_from_edge = HashMap::new();
    for (node, conns) in grid.iter() {
        if conns.len() < 4 {
            distances_from_edge.insert(node, 0);
        }
    }

    while distances_from_edge.len() < grid.len() {
        let mut new_pairs = Vec::new();
        for (node, conns) in grid.iter() {
            if distances_from_edge.contains_key(node) {
                continue;
            }
            if let Some(shortest) = conns.iter().flat_map(|c| distances_from_edge.get(c)).min() {
                new_pairs.push((node, *shortest +1));
            }
        }
        new_pairs.iter().for_each(|(k,v)| {distances_from_edge.insert(*k, *v);});
    }
    let mut winner = "";
    let mut winning_dist = 0;
    for (node,dist) in distances_from_edge {
        if dist > winning_dist {
            winner = *node;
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
        part1(&grid);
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
    fn test_gen_coordinates() {
        let grid: HashMap<&str, Vec<&str>> = parse_data(P2TEST);
        part2(&grid);
    }

}