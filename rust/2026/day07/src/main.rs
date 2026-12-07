use aochelpers::{Coordinate, get_daily_input, matrix_to_echelon_form};
use std::{collections::HashMap, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(7,2026)?;
    let answers =solve(&data, &["SHOVEL", "X"]);
    println!("Part 1: {},{}", answers[0].0, answers[0].1);
    println!("Part 2: {},{}", answers[1].0, answers[1].1);
    Ok(())
}

fn solve(data: &str, sought: &[&str]) -> Vec<(i128,i128)>{
    let mut rules = Vec::new();
    let mut labels = HashMap::new();
    
    for line in data.lines() {
        let tokens = line.split_ascii_whitespace().collect::<Vec<_>>();
        if tokens[2] == "at" {
            if !labels.contains_key(&tokens[0]) {
                labels.insert(tokens[0], labels.len());
            }
            let mut coords = tokens[3].split(',');
            rules.push((tokens[0], Location::At(Coordinate { x: coords.next().unwrap().parse::<i128>().unwrap(), y: coords.next().unwrap().parse::<i128>().unwrap()})));
        } else if tokens[2] == "between" {
           rules.push((tokens[0], Location::Between(tokens[3], tokens[5])));
           for label in [tokens[0],tokens[3], tokens[5]] {
                if !labels.contains_key(label) {
                    labels.insert(label, labels.len());
                }
           }
        } else {
            let mut coords = tokens[2].split(',');
            for label in [tokens[0],tokens[4]] {
                if !labels.contains_key(label) {
                    labels.insert(label, labels.len());
                }

            }
            rules.push((tokens[0], Location::Relative(Coordinate { x: coords.next().unwrap().parse::<i128>().unwrap(), y: coords.next().unwrap().parse::<i128>().unwrap()}, tokens[4])));

        }
    }
    let mut x_matrix: Vec<Vec<i128>> = Vec::new();
    let mut y_matrix: Vec<Vec<i128>> = Vec::new();
    for (subject, action) in rules.iter() {
        match action {
            Location::At(coordinate) => {
                let mut new_x_line = vec![0; labels.len() +1];
                let mut new_y_line = vec![0; labels.len() +1];
                new_x_line[*labels.get(subject).unwrap()] = 1;
                new_x_line[labels.len()] = coordinate.x;
                new_y_line[*labels.get(subject).unwrap()] = 1;
                new_y_line[labels.len()] = coordinate.y;
                x_matrix.push(new_x_line);
                y_matrix.push(new_y_line);

            },
            Location::Between(left, right) => {
                let mut new_x_line = vec![0; labels.len() +1];
                let mut new_y_line = vec![0; labels.len() +1];
                new_x_line[*labels.get(subject).unwrap()] = 2;
                new_x_line[*labels.get(left).unwrap()] = -1;
                new_x_line[*labels.get(right).unwrap()] = -1;

                new_y_line[*labels.get(subject).unwrap()] = 2;
                new_y_line[*labels.get(left).unwrap()] = -1;
                new_y_line[*labels.get(right).unwrap()] = -1;
                x_matrix.push(new_x_line);
                y_matrix.push(new_y_line);

            },
            Location::Relative(coordinate, point) => {
                let mut new_x_line = vec![0; labels.len() +1];
                let mut new_y_line = vec![0; labels.len() +1];
                new_x_line[*labels.get(subject).unwrap()] = 1;
                new_x_line[*labels.get(point).unwrap()] = -1;
                new_x_line[labels.len()] = coordinate.x;
                new_y_line[*labels.get(subject).unwrap()] = 1;
                new_y_line[*labels.get(point).unwrap()] = - 1;
                new_y_line[labels.len()] = coordinate.y;
                x_matrix.push(new_x_line);
                y_matrix.push(new_y_line);

            }
        }
            
    }

    let x_echelon =  matrix_to_echelon_form(x_matrix);
    let y_echelon =  matrix_to_echelon_form(y_matrix);
    let mut answers = Vec::new();
    for label in sought {
        let idx = labels[label];
        let x = x_echelon[idx][x_echelon.len()] / x_echelon[idx][idx];
        let y = y_echelon[idx][y_echelon.len()] / y_echelon[idx][idx];
        answers.push((x,y));
    }
    answers
}

#[derive(Debug,Clone, Copy, PartialEq, Eq)]
enum Location<'a> {
    At(Coordinate<i128>),
    Between(&'a str, &'a str),
    Relative(Coordinate<i128>, &'a str)
}

#[cfg(test)]
mod tests {

    const TESTDATA: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    use super::*;
    #[test]
    fn test_sample_data() {
        assert_eq!(solve(TESTDATA, &["SHOVEL"]), vec![(10185,13797)]);

    }
    #[test]
    fn test_x_defined_in_between() {
        let data = "A is at 0,0
B is at 4,8
C is at 1,1
M is between A and B
M is between C and X";

       assert_eq!(solve(data, &["X"]), vec![(3, 7)]);

    }

    #[test]
    fn test_x_requires_simultaneous_equation() {
        let data = "A is at 0,0
B is at 6,6
P is between A and X
X is between P and B";
        // let mut instrs = parse_data(data);
        solve(data, &["X"]);
    }


}

/*
Px = Ax + Xx /2
Xx = Px + Bx /2

Xx =( (Ax + Xx) /2) + Bx )/2
2Xx =  (Ax + Xx) /2) +Bx
4Xx =  Ax + Xx + 2Bx
3Xx = Ax + 2Bx
Xx = (Ax + 2Bx) / 3

Bx = 6
Ax = 0
3Xx = 0+12
Xx = 4

*/