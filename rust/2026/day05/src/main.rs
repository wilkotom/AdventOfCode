use aochelpers::get_daily_input;
use std::{collections::{HashSet, VecDeque}, error::Error};


fn main() -> Result<(), Box<dyn Error>> {
    let buttons = parse_data(&get_daily_input(5,2026)?);
    let (p1, p2) = solve(&buttons);
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);

    Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(char,char),
    Octal,
    Backspace
}

fn press_button(button: &Button, screen: i64) -> i64 {
    match button {
        Button::Append(n) => screen *10 + n,
        Button::Multiply(n) => screen * n,
        Button::Divide(n) => screen / n,
        Button::Backspace => screen / 10,
        Button::Replace(a, b) => 
            format!("{}", screen).replace(*a, &b.to_string()).parse().unwrap(),
        Button::Octal => 
            format!("{:o}", screen).parse().unwrap(),
    }

}

fn parse_data(data:&str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let inner = &data[1..data.len()-1];
    for section in inner.split("] [") {
        if section == "bksp" {
            buttons.push(Button::Backspace);
        } else if section == "oct" {
            buttons.push(Button::Octal);
        } else if section.contains("->") {
            buttons.push(Button::Replace(section.chars().next().unwrap(), section.chars().last().unwrap()));
        } else if section.starts_with('/') {
            buttons.push(Button::Divide(section.chars().nth(1).and_then(|c| c.to_digit(10)).expect("parse failed") as i64));
        } else if section.starts_with('*') {
            buttons.push(Button::Multiply(section.chars().nth(1).and_then(|c| c.to_digit(10)).expect("parse failed") as i64));
        } else {
            buttons.push(Button::Append(section.parse::<i64>().expect("Parse failed")));
        }
    }
    buttons
}

fn solve(buttons: &[Button]) -> (i64, i64) {
    let mut p1vals = HashSet::new();
    let mut p2vals = HashSet::new();
    let mut next_presses = VecDeque::new();
    next_presses.push_back((0_usize, 0_i64));
    while let Some((press_count, screen)) = next_presses.pop_front() {
        if press_count <=3 {
            p1vals.insert(screen);
        }
        for button in buttons.iter() {
            let next_screen = press_button(button, screen);
            if next_screen < 10000 && p2vals.insert(next_screen) {
                next_presses.push_back((press_count +1, next_screen));
            }
        }
    }
   (p1vals.iter().sum(), p2vals.iter().sum())
}

#[cfg(test)]
mod tests {

    //const TESTDATA: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    const TESTDATA: &str = "[/3] [1->9] [1] [*5] [6] [bksp] [0->8] [oct] [*7]";
    use super::*;
    #[test]
    fn test_solution() {
        let buttons: Vec<Button> = parse_data(TESTDATA);

        assert_eq!(solve(&buttons), (4268, 35332647));
    }

    #[test]
    fn test_buttons() {
        assert_eq!(press_button(&Button::Octal, 9), 11);
        assert_eq!(press_button(&Button::Replace('1', '8'), 101), 808);
        assert_eq!(press_button(&Button::Replace('1', '8'), 0), 0);

    }

}