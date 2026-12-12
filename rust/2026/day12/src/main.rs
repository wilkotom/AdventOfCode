use aochelpers::{Coordinate, Grid, Direction::{self, East, North, South, West}, ScoredItem, get_daily_input};
use std::{collections::{ VecDeque}, error::Error};
use hashbrown::{HashMap, HashSet};
struct RoomDefinition {
    recursive_map: Grid<char>,
    mundane_costs: HashMap<Direction, HashMap<Direction, usize>>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(12,2026)?;
    let (rooms, bounds) = parse_data(&data);
    // 8 levels of recursion on top of the initial one
    println!("Part 1: {:?}", part1('T', &rooms, bounds, 9));

    Ok(())
}

fn solve(
        room_id: char, 
        entry_direction: Direction, 
        rooms: &HashMap<char, RoomDefinition>, 
        bounds: Coordinate<usize>, 
        level: usize, 
        cache: &mut HashMap<(char, Direction, usize), Vec<(Direction, usize)>>) -> Vec<(Direction, usize)>{

    if let Some(answer) = cache.get(&(room_id, entry_direction, level)) {
        return answer.clone()
    }

    // Cost to go to next square is determined by the cost of traversing the sub-square
    // to each of the available edges
    // Assumptions: 
    // - There is only ever one unblocked entrance to a room on each side, and 
    //   that it's in the middle.
    // - There are no cycles in the data, and there is only one valid path
    //   through the maze. Without going back the way you came, which I've disallowed in 
    //   the parsed data, it's impossible to visit a room more than once. Hence 
    //   Dijkstra's algorithm is not needed. Standard DFS is more than good enough.

    if level == 0 {
        rooms.get(&room_id).expect("bad room ID")
            .mundane_costs
            .get(&entry_direction).unwrap_or(&HashMap::new())
            .iter().map(|(k,v)| (*k, *v)).collect::<Vec<_>>()

    } else {

        let starting_square = match entry_direction {
            North => Coordinate{x:bounds.x /2, y: bounds.y},
            South => Coordinate{x:bounds.x /2 , y: 0},
            East => Coordinate { x: 0, y: bounds.y / 2 },
            West => Coordinate { x: bounds.x, y: bounds.y / 2 },
            _ => unimplemented!()
        };
        let mut unvisited = Vec::new();
        unvisited.push(ScoredItem{cost:0, item: (starting_square, entry_direction)});
        let mut next_stages = Vec::new();
        let recursive_map = &rooms.get(&room_id).expect("Unknown Room ID").recursive_map;
        while let Some(node) = unvisited.pop() {
            
            let (location, facing) = node.item;
            let next_room_id = recursive_map.get(&location).unwrap();
            let next_squares = solve(next_room_id, facing, rooms, bounds, level -1, cache);
            for (direction, next_cost) in next_squares{
                match location.checked_neighbour(direction).filter(|n| n.x <= bounds.x && n.y <= bounds.y) {
                    None => next_stages.push((direction, node.cost + next_cost)),
                    Some(neighbour) => {
                        unvisited.push(ScoredItem { cost: node.cost + next_cost + 1, item: (neighbour, direction) });
                    }
                }
            }
        }

        cache.insert((room_id, entry_direction, level), next_stages.clone());
        next_stages
    }


}

fn part1(room_id: char, rooms: &HashMap<char, RoomDefinition>, bounds: Coordinate<usize>, level: usize) -> usize {
    solve(room_id, East, rooms, bounds, level, &mut HashMap::new())
        .into_iter()
        .filter(|(direction, _)| *direction == East)
        .map(|(_, cost)| cost)
        .next().unwrap()
}

fn opposite(direction: Direction) -> Direction {
    match direction {
        North => South,
        South => North,
        East => West,
        West => East,
        _ => unimplemented!(),
    }
}

fn parse_data(data: &str) -> (HashMap<char, RoomDefinition>, Coordinate<usize>) {
    let mut parsed = HashMap::new();
    let mut arena_bounds = Coordinate{x:0,y:0};
    for room in  data.split("\n\n\n") {
        let mut details = room.split("\n\n");
        let room_id = details.next().unwrap().chars().nth(6).unwrap();
        let recursive_def = details.next().unwrap();
        let mundane_map = details.next().unwrap();
        let recursive_map = parse_recursive(recursive_def);
        let (mundane_costs, bounds) = parse_mundane(mundane_map);

        arena_bounds = bounds;
        parsed.insert(room_id, RoomDefinition { recursive_map, mundane_costs });
    }
    (parsed, arena_bounds)
}

fn parse_recursive(section: &str) -> Grid<char> {
    let mut arena = Grid::new();
    for (y, line) in section.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            arena.insert(Coordinate { x, y }, c);
        }
    }
    arena
}

fn parse_mundane(section: &str) -> (HashMap<Direction, HashMap<Direction, usize>>, Coordinate<usize>) {
    let mut arena = HashSet::new();
    let mut bounds = Coordinate{x:0, y:0};
    for (y, line) in section.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            if c == '.' {
                arena.insert(Coordinate{x,y});
            }
            bounds.x = bounds.x.max(x);
        }
        bounds.y = bounds.y.max(y);
    }
    let on_edge = |c: &Coordinate<usize>| c.x == 0 || c.y == 0 || c.x == bounds.x || c.y == bounds.y;
    let leaving_direction = |c: &Coordinate<usize>| {
        if c.x == 0 { West } else if c.x == bounds.x { East } else if c.y == 0 { North } else { South }
    };
    let mut directional_pairs: HashMap<Direction, HashMap<Direction, usize>> = HashMap::new();
    for entrypoint in arena.iter().filter(|c| on_edge(c)) {
        let mut seen = HashMap::new();
        let mut unseen = VecDeque::new();
        unseen.push_back((0,*entrypoint));
        while let Some((steps, loc)) = unseen.pop_front() {
            if seen.contains_key(&loc) {
                continue;
            }
            seen.insert(loc, steps);
            for neighbour in loc.checked_neighbours().filter(|c| c.x <= bounds.x && c.y <= bounds.y && arena.contains(c) && !seen.contains_key(c)) { 
                unseen.push_back((steps +1, neighbour));
            }
        }
        let entry = opposite(leaving_direction(entrypoint));
        for (exit_loc, distance) in seen.iter().filter(|(c, _)| on_edge(c)) {
            let exit = leaving_direction(exit_loc);
            if exit == opposite(entry) {
                continue; // Back out through the edge we came in by
            }
            let best = directional_pairs.entry(entry).or_default().entry(exit).or_insert(*distance);
            *best = (*best).min(*distance);
        }
    }
    (directional_pairs, bounds)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mundane_distances() {
        let data = "#########.#########
#...#.............#
###.###.#########.#
#.#.............#.#
#.#####.#####.#####
#.#.#.#...#.#...#.#
#.#.#.#.###.#####.#
#.#.#...#.#...#...#
#.#.#.###.#.###.#.#
..#...........#.#..
#.###.#.#.#.###.###
#.#...#.#.#.#.....#
###.#.#.###.#.#####
#...#.#.#.........#
#.#.###.#.#.#.###.#
#.#.#...#.#.#.#.#.#
###.#.#.###.#.#.###
#...#.#...#.#.....#
#########.#########";
        assert_eq!(parse_mundane(data), (HashMap::from(
            [
                (North, HashMap::from([(East,34),(North,26)])),
                (South, HashMap::from([(East,38),(South,26)])),
                (West, HashMap::from([(North,38), (South,34)]))
            ]
        ), Coordinate{x:18, y:18}));
    }

    #[test]
    fn test_p1() {
        let (rooms, bounds) = parse_data(TESTDATA);
        assert_eq!(part1('T', &rooms, bounds, 1), 40);
        assert_eq!(part1('T', &rooms, bounds, 9), 19472200);
    }

    const TESTDATA: &str = "Room 'T':

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room 't':

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room '9':

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room '2':

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";
}