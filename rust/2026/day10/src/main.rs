use aochelpers::{Coordinate, Grid, Direction::{East, North, South, West}, ScoredItem, get_daily_input};
use std::{collections::{BinaryHeap, HashSet, VecDeque}, error::Error};

#[derive(Debug,Clone,Copy,PartialEq, Eq)]
enum Square {
    Open,
    Blocked,
    Goal
}

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(10,2026)?;
    let arenas = parse_data(&data);
    println!("Part 1: {}", part1(&arenas));
    println!("Part 2: {}", part2(&arenas));

    Ok(())
}

fn distances_from_goal(arena: &Grid<Square>) -> Grid<usize> {
    let mut distances = Grid::new();
    let goals = arena.iter().filter(|(_,v)| *v == Square::Goal).map(|(k,_)| k).collect::<Vec<Coordinate<usize>>>();
    for goal in goals {
        distances.insert(goal, 0);
        let mut unvisited = VecDeque::new();
        for neighbour in goal.neighbours() {
            unvisited.push_back((1,neighbour));
        }
        while let Some((distance, square)) = unvisited.pop_front(){
            if distances.contains_key(&square) || arena.get(&square) == Some(Square::Blocked) {
                continue;
            }
            distances.insert(square, distance);
            for neighbour in square.neighbours() {
                unvisited.push_back((distance+1, neighbour));
            }
        }
    }

    distances
}


fn part1(grids: &[(Grid<Square>, Vec<Coordinate<usize>>)] ) -> usize {
    grids.iter().map(|(grid, robots)| part1_single_arena(grid, robots)).product()
}

fn part2(grids: &[(Grid<Square>, Vec<Coordinate<usize>>)] ) -> usize {
    grids.iter().map(|(grid, robots)| solve_for_multi_robot(grid, robots.clone())).product()
}


fn part1_single_arena(arena: &Grid<Square>, robots:&[Coordinate<usize>]) -> usize {
    robots.iter().map(|r| solve_for_single_robot(arena, r)).sum()
}

fn solve_for_single_robot(arena: &Grid<Square>, robot: &Coordinate<usize>) -> usize{
    let mut unvisited = BinaryHeap::new();
    let mut visited = HashSet::new();
    let starting_state = ScoredItem{cost:0, item: *robot};
    unvisited.push(starting_state);
    while let Some(state) = unvisited.pop() {
        if visited.contains(&state.item) {
            continue;
        }
        if arena.get(&state.item) == Some(Square::Goal) {
            return state.cost;
        }
        visited.insert(state.item);
        for neighbour in state.item.neighbours() {
            if arena.get(&neighbour) != Some(Square::Blocked) && !visited.contains(&neighbour) {
                unvisited.push(ScoredItem { cost: state.cost +1, item: neighbour })
            }
        }
    }
    0
}


fn solve_for_multi_robot(arena: &Grid<Square>, robots: Vec<Coordinate<usize>>) -> usize{
    let mut unvisited = BinaryHeap::new();
    let mut visited = HashSet::new();
    let starting_state = ScoredItem{cost:0, item: (0,robots)};
    let mut goals = arena.iter().filter(|(_,v)| *v == Square::Goal).map(|(k,_)| k).collect::<Vec<Coordinate<usize>>>();
    let distances_from_goal = distances_from_goal(arena);
    goals.sort();
    unvisited.push(starting_state);
    // A* search - heuristic used: steps from goal for furthest robot plus steps taken so far. 
    while let Some(state) = unvisited.pop() {
        if visited.contains(&state.item.1) {
            continue;
        }
        if state.item.1 == goals {
            return state.item.0;
        }
        visited.insert(state.item.1.clone());
        for direction in [North,South,East,West] {
            let mut  next_robots = Vec::new();
            for robot in state.item.1.iter() {
                if arena.get(&robot.neighbour(direction)) == Some(Square::Blocked) {
                    next_robots.push(*robot);
                } else {
                    next_robots.push(robot.neighbour(direction));
                }
            }
            let mut next_weight = next_robots.iter().map(|r| distances_from_goal.get(r).expect("Wall?")).max().unwrap();

            next_weight += state.item.0 +1;
            if !visited.contains(&next_robots) {
                unvisited.push(ScoredItem { cost: next_weight, item: (state.item.0 +1, next_robots) });
            }
        }
    }
    0
}


fn parse_data(data: &str) -> Vec<(Grid<Square>, Vec<Coordinate<usize>>)> {
    data.split("\n\n").map(parse_arena).collect()
}

fn parse_arena(data: &str) -> (Grid<Square>, Vec<Coordinate<usize>>) {
    let mut robots = Vec::new();
    let mut arena = Grid::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => {arena.insert(Coordinate{x,y}, Square::Blocked);},
                '.' => {arena.insert(Coordinate{x,y}, Square::Open);},
                'S' => {arena.insert(Coordinate { x, y }, Square::Goal);},
                '@' => robots.push(Coordinate{x,y}),
                _ => unimplemented!()
            }
        }
    }
    (arena, robots)
}


#[cfg(test)]
mod tests {

    const TESTDATA: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
    use super::*;
    #[test]
    fn test_one_arena_p1() {
        let data = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let (arena, robots) = parse_arena(data);
        assert_eq!(part1_single_arena(&arena, &robots), 28);
    }

        #[test]
    fn test_one_arena_p2() {
        let data = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let (arena, robots) = parse_arena(data);
        assert_eq!(solve_for_multi_robot(&arena, robots), 21);
    }


        #[test]
    fn test_p2_ex2() {
        let data = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let (arena, robots) = parse_arena(data);
        assert_eq!(solve_for_multi_robot(&arena, robots), 21);
    }



    #[test]
        fn test_p1() {
            let arenas = parse_data(TESTDATA);
            assert_eq!(part1(&arenas), 48384);
    }



    #[test]
    fn test_p2() {
        let arenas = parse_data(TESTDATA);
        assert_eq!(part2(&arenas), 21 * 16 * 34);
    }

}