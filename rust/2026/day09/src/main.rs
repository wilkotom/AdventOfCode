use aochelpers::{Coordinate, Direction::{self, East, North, South, West}, Grid, get_daily_input};
use std::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CircuitComponent {
    Connection(Direction, Direction),
    BrokenTrace,
    Blocked
}

#[derive(Debug, PartialEq, Eq)]
enum CircuitEvaluation{
    Complete(usize),
    Incomplete,
    NotPartOfCircuit
}

struct CircuitBoard {
    board:Grid<CircuitComponent>,
    cells: usize,
    blocked: usize,
}

impl CircuitBoard {

    fn is_blocked(&self, loc: &Coordinate<usize>, direction: Direction) -> bool {
        let neighbour = loc.checked_neighbour(direction).and_then(|n| self.board.get(&n)).unwrap_or(CircuitComponent::Blocked);
        match direction{
            North => {
                !matches!(neighbour, CircuitComponent::BrokenTrace | CircuitComponent::Connection(South, _) | CircuitComponent::Connection(_, South))
            },
            East => {
                !matches!(neighbour, CircuitComponent::BrokenTrace | CircuitComponent::Connection(_, West))
            },
            South => {
                !matches!(neighbour, CircuitComponent::BrokenTrace | CircuitComponent::Connection(North, _))
            },
            West => {
                !matches!(neighbour, CircuitComponent::BrokenTrace | CircuitComponent::Connection(East, _) | CircuitComponent::Connection(_, East))
            }
            _ => unimplemented!()
        }
    }

    fn is_dangling(&self, loc: &Coordinate<usize>, direction: Direction) -> bool {
        let neighbour = loc.checked_neighbour(direction).and_then(|n| self.board.get(&n)).unwrap_or(CircuitComponent::Blocked);
        match direction{
            North => {
                matches!(neighbour, CircuitComponent::Connection(South, _) | CircuitComponent::Connection(_, South))
            },
            East => {
                matches!(neighbour, CircuitComponent::Connection(_, West))
            },
            South => {
                matches!(neighbour, CircuitComponent::Connection(North, _))
            },
            West => {
                matches!(neighbour, CircuitComponent::Connection(East, _) | CircuitComponent::Connection(_, East))
            }
            _ => unimplemented!()
        }
    }

    fn populate_single_trace(&self, loc: &Coordinate<usize>) -> Option<CircuitComponent>{
        let mut updated = None;
        // Check to see which sides are blocked already - if two are, then we know what kind of piece this is
        match (self.is_blocked(loc, North), self.is_blocked(loc, South), self.is_blocked(loc, East), self.is_blocked(loc, West)) {
            // NS Blocked
            (true, true, false, false) => {
                updated = Some(CircuitComponent::Connection(East, West));
            },
            // NE Blocked
            (true, false, true, false) => {
                updated = Some( CircuitComponent::Connection(South, West));
            },
            // NW blocked
            (true, false, false, true) => {
                updated = Some(CircuitComponent::Connection(South, East));
            },
            //SE blocked
            (false, true, true, false) => {
                updated = Some(CircuitComponent::Connection(North, West));
            },
            //SW Blocked
            (false, true, false, true) => {
                updated = Some(CircuitComponent::Connection(North, East));
            },
            //NS Blocked
            (false, false, true, true) => {
                updated = Some(CircuitComponent::Connection(North, South));
            },
            _ => {},
        }

        // Similarly - check to see if two neighbours point to this square - if they do, then we know what kind of piece this is

        match (self.is_dangling(loc, North), self.is_dangling(loc, South), self.is_dangling(loc, East), self.is_dangling(loc, West)) {
            // NS both open connections
            (true, true, false, false) => {
                updated = Some(CircuitComponent::Connection(North, South));
            },
            // NE
            (true, false, true, false) => {
                updated = Some(CircuitComponent::Connection(North, East));
            },
            // NW
            (true, false, false, true) => {
                updated = Some(CircuitComponent::Connection(North, West));
            },
            // SE
            (false, true, true, false) => {
                updated = Some(CircuitComponent::Connection(South, East));
            },
            // SW
            (false, true, false, true) => {
                updated = Some(CircuitComponent::Connection(South, West));
            },
            // EW
            (false, false, true, true) => {
                updated = Some(CircuitComponent::Connection(East, West));
            },
            _ => {}
            }
        updated
    }

    // Resolve broken traces by deduction, starting from `seeds`. When a cell
    // resolves, only its neighbours can change, so only those are queued.
    fn populate_from(&mut self, seeds: impl IntoIterator<Item = Coordinate<usize>>) -> Vec<Coordinate<usize>> {
        let mut changed = Vec::new();
        let mut queue: Vec<_> = seeds.into_iter().collect();
        while let Some(loc) = queue.pop() {
            if self.board.get(&loc) != Some(CircuitComponent::BrokenTrace) {
                continue;
            }
            if let Some(resolved) = self.populate_single_trace(&loc) {
                self.board.insert(loc, resolved);
                changed.push(loc);
                queue.extend(loc.checked_neighbours());
            }
        }
        changed
    }

    // Part 1 has no starting point, so seed with every broken trace
    fn populate(&mut self) -> Vec<Coordinate<usize>> {
        let seeds: Vec<_> = self.board.iter::<usize>()
            .filter(|(_, v)| *v == CircuitComponent::BrokenTrace)
            .map(|(k, _)| k)
            .collect();
        self.populate_from(seeds)
    }

    fn printing_time(&self) -> i64 {
        let bounds = Coordinate{
                x: self.board.keys::<usize>().map(|c  | c.x).max().unwrap_or(0), 
                y: self.board.keys::<usize>().map(|c| c.y).max().unwrap_or(0)
        };
        let mut cost = 0;
        for x in 0..=bounds.x {
            for y in 0..=bounds.y {
                let base_cost = match self.board.get(&Coordinate { x, y }) {
                    Some(CircuitComponent::Blocked) |  Some(CircuitComponent::BrokenTrace) => 0,
                    Some(CircuitComponent::Connection(North, South )) => 2,
                    Some(CircuitComponent::Connection(East, West )) => 3,
                    Some(CircuitComponent::Connection(South, East )) => 5,
                    Some(CircuitComponent::Connection(South, West )) => 7,
                    Some(CircuitComponent::Connection(North, East )) => 11,
                    Some(CircuitComponent::Connection(North, West )) => 13,
                    _ => unimplemented!(),
                };
                cost += ( (x * 1000 + y) +1 ) as i64 * base_cost;
            }
        }

        cost
    }

    fn from_str(data: &str) -> Self{
        let mut board = Grid::new();
        let mut cells = 0;
        let mut blocked =0;
        for (y,line) in data.split('\n').enumerate() {
            for (x, c) in line.chars().enumerate() {
                cells += 1;
                match c {
                    '|' => {board.insert(Coordinate{x, y},CircuitComponent::Connection(North, South));},
                    '-' => {board.insert(Coordinate{x, y}, CircuitComponent::Connection(East, West));},
                    'L' => {board.insert(Coordinate{x, y},CircuitComponent::Connection(North, East));},
                    'J' => {board.insert(Coordinate{x, y},CircuitComponent::Connection(North, West));},
                    '7' => {board.insert(Coordinate{x, y},CircuitComponent::Connection(South, West));},
                    'F' => {board.insert(Coordinate{x, y},CircuitComponent::Connection(South, East));},
                    '.' => {board.insert(Coordinate{x, y},CircuitComponent::BrokenTrace);},
                    '#' => {board.insert(Coordinate{x, y},CircuitComponent::Blocked); blocked +=1;},
                    _ => panic!()
                };
            }
        }
        Self{board, cells, blocked}
    }

    fn identify_broken_traces(&self) -> Vec<(Coordinate<usize>, Vec<CircuitComponent>)>{
        // Look at each of the broken traces, and generate a list of possible fixes for it
        let broken_locs = self.board.iter::<usize>().filter(|(_,v)| *v == CircuitComponent::BrokenTrace).map(|(k,_)| k).collect::<Vec<_>>();
        let mut possible_joins = Vec::new();
        for loc in broken_locs {
            let possibilities = self.suggest_fixes_for_trace(&loc);
            possible_joins.push((loc, possibilities));
        }
        possible_joins
    }

    fn suggest_fixes_for_trace(&self, loc: &Coordinate<usize>) -> Vec<CircuitComponent>{

            let north_dangling = self.is_dangling(loc, North);
            let south_dangling = self.is_dangling(loc, South);
            let east_dangling = self.is_dangling(loc, East);
            let west_dangling = self.is_dangling(loc, West);

            let mut possibilities = Vec::new();
            if north_dangling {
                // this is a piece with a north join - could be NE, NW or NS
                if !self.is_blocked(loc, South) && !east_dangling && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(North, South));
                }
                if !self.is_blocked(loc, East) && !south_dangling && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(North, East));
                }
                if !self.is_blocked(loc, West) && !south_dangling && !east_dangling {
                    possibilities.push(CircuitComponent::Connection(North,West));
                }
            } else if south_dangling {
                // this is a piece with a south join - could be SE, SW or NS
                if !self.is_blocked(loc, North) && !east_dangling && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(North, South));
                }
                if !self.is_blocked(loc, East) && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(South, East));
                }
                if !self.is_blocked(loc, West) && !east_dangling {
                    possibilities.push(CircuitComponent::Connection(South,West));
                } 
            } else if east_dangling {
                // this is a piece with a East join - could be EW, NE or SE
                if !self.is_blocked(loc, North) && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(North, East));
                }
                if !self.is_blocked(loc, South) && !west_dangling {
                    possibilities.push(CircuitComponent::Connection(South, East));
                }
                if !self.is_blocked(loc, West) {
                    possibilities.push(CircuitComponent::Connection(East,West));
                }            

            } else if west_dangling {
                // this is a piece with a West join - could be NW, SW or EW
                if !self.is_blocked(loc, North) {
                    possibilities.push(CircuitComponent::Connection(North, West));
                }
                if !self.is_blocked(loc, South) {
                    possibilities.push(CircuitComponent::Connection(South, West));
                }
                if !self.is_blocked(loc, East) {
                    possibilities.push(CircuitComponent::Connection(East, West));
                }
            } else {
                // No dangling connections. Remove any possiblities which point to a blocked square
                // This is the case that one neighbour out of 4 is blocked and the others are still
                // undetermined
                possibilities = [
                    CircuitComponent::Connection(North, South), CircuitComponent::Connection(North, East),
                    CircuitComponent::Connection(North, West),  CircuitComponent::Connection(South, East),
                    CircuitComponent::Connection(South, West),  CircuitComponent::Connection(East, West),
                ]
                .into_iter()
                .filter(|c| match c {
                    CircuitComponent::Connection(a, b) => !self.is_blocked(loc, *a) && !self.is_blocked(loc, *b),
                    _ => false,
                })
                .collect();
            };
        
        possibilities
    }

    // If a broken trace has no valid fixes, there's no solution from here.
    // Only neighbours of changed cells can have lost options, so only check those.
    fn has_dead_trace_near(&self, cells: &[Coordinate<usize>]) -> bool {
        cells.iter()
            .flat_map(|c| c.checked_neighbours())
            .any(|n| self.board.get(&n) == Some(CircuitComponent::BrokenTrace)
                  && self.suggest_fixes_for_trace(&n).is_empty())
    }

    // true if any of these cells is now part of a closed loop that doesn't cover the whole board
    fn created_short_loop(&self, cells: &[Coordinate<usize>]) -> bool {
        let target = self.cells - self.blocked;
        cells.iter().any(|c| matches!(self.circuit_length(c), CircuitEvaluation::Complete(n) if n != target))
    }

    // traverse the circuit constructed so far. If we end up where we started, we have a potential
    // winner that we'll test to see if it occupies all squares. 
    fn circuit_length(&self, start: &Coordinate<usize>) -> CircuitEvaluation {
        let Some(CircuitComponent::Connection(first, _)) = self.board.get(start) else {
            return CircuitEvaluation::NotPartOfCircuit;
        };
        let mut prev = *start;
        let mut cur = start.checked_neighbour(first).expect("connection points off the board");
        let mut length = 1;
        while cur != *start {
            match self.board.get(&cur) {
                Some(CircuitComponent::Connection(a, b)) => {
                    let (na, nb) = (cur.checked_neighbour(a), cur.checked_neighbour(b));
                    let next = if na == Some(prev) { nb } else { na }.expect("connection points off the board");
                    prev = cur;
                    cur = next;
                    length += 1;
                },
                Some(CircuitComponent::BrokenTrace) => return CircuitEvaluation::Incomplete,
                Some(CircuitComponent::Blocked) | None => unimplemented!(),
            }
        }
        CircuitEvaluation::Complete(length)
    }

    // Backtracking search on a single board: each guess is applied in place and
    // undone on failure. 
    fn attempt_repair(&mut self, broken_trace: Coordinate<usize>) -> Option<i64> {
        for repair in self.suggest_fixes_for_trace(&broken_trace) {
            self.board.insert(broken_trace, repair);
            let mut changed = self.populate_from(broken_trace.checked_neighbours());
            changed.push(broken_trace);
            if !self.has_dead_trace_near(&changed) && !self.created_short_loop(&changed) {
                match self.circuit_length(&broken_trace) {
                    CircuitEvaluation::Complete(length) => {
                        if length + self.blocked == self.cells {
                            return Some(self.printing_time());
                        }
                    },
                    CircuitEvaluation::Incomplete => {
                        // Look for the next trace to repair - it should be the one with the fewest possible choices to make
                        // this will reduce available choices for other broken traces
                        let next_broken_trace = self.board.iter::<usize>()
                            .filter(|(_, v)| *v == CircuitComponent::BrokenTrace)
                            .min_by_key(|(k, _)| (self.suggest_fixes_for_trace(k).len(), *k))
                            .map(|(k, _)| k)
                            .unwrap();
                        if let Some(result) = self.attempt_repair(next_broken_trace) {
                            return Some(result);
                        }
                    },
                    CircuitEvaluation::NotPartOfCircuit => unreachable!(),
                }
            }
            // Undo this guess and everything populate_from() inferred from it
            for loc in changed {
                self.board.insert(loc, CircuitComponent::BrokenTrace);
            }
        }

        None
    }


}

fn part2(mut board: CircuitBoard) -> i64 {
    let change = board.identify_broken_traces().iter().next().unwrap().0;
    board.attempt_repair( change).unwrap()

}


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(9,2026)?;
    let mut board = CircuitBoard::from_str(&data);
    board.populate();
    println!("Part 1: {}", board.printing_time());
    println!("Part 1: {}", part2(board));

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_part1() {
        let data = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        let mut board = CircuitBoard::from_str(data);
        board.populate();
        assert_eq!(board.printing_time(),290521);
    }
    #[test]
    fn test_part2() {
        let data = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        let mut board= CircuitBoard::from_str(data);
        board.populate();
        board.identify_broken_traces();

        assert_eq!(part2(board), 662985);
    }

    #[test]
    fn test_circuit_length() {
        let circuit = "F7\nLJ";
        let board: CircuitBoard = CircuitBoard::from_str(circuit);
        assert_eq!(board.circuit_length(&Coordinate { x: 0, y: 0 }), CircuitEvaluation::Complete(4));
        let circuit = "F7\nL.";
        let board: CircuitBoard = CircuitBoard::from_str(circuit);
        assert_eq!(board.circuit_length(&Coordinate { x: 0, y: 0 }), CircuitEvaluation::Incomplete);
        let circuit = "F7.\n||\nLJ";
        let board: CircuitBoard = CircuitBoard::from_str(circuit);
        assert_eq!(board.circuit_length(&Coordinate { x: 0, y: 0 }), CircuitEvaluation::Complete(6));
        assert_eq!(board.circuit_length(&Coordinate { x: 1, y: 1 }), CircuitEvaluation::Complete(6));
        assert_eq!(board.circuit_length(&Coordinate { x: 2, y: 0 }), CircuitEvaluation::NotPartOfCircuit);
    }

    #[test]
    fn test_bigger_p2_example() {
        let circuit = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
        let mut board= CircuitBoard::from_str(circuit);

        board.populate();
        board.identify_broken_traces();

        assert_eq!(part2(board), 2663193);


    }

    #[test]
    fn test_print_cost() {
        let data = "F-7
|#|
L-J";
        let board: CircuitBoard = CircuitBoard::from_str(data);
        assert_eq!(board.printing_time(), 50104);
    }

}