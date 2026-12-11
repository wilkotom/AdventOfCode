use aochelpers::get_daily_input;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    let data = get_daily_input(4,2026)?;
    let part1 = part1(&data);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2(&data));

    Ok(())
}

fn part1(data: &str) -> usize {
    data.lines().map(minimal_colours).sum::<usize>() 
}

fn part2(data: &str) -> usize {
    let mut full_data = data.to_string();
    full_data.retain(|c| !c.is_whitespace());
    minimal_colours(&full_data)
}

fn minimal_colours(label: &str) -> usize {
    let mut group_len = 0;
    'outer: while group_len < label.len() {
        group_len +=1;
        let subgroups = (0..label.len())
            .step_by(group_len)
            .map(|v| &label[v..(v+group_len).min(label.len())])
            .collect::<Vec<_>>();
        for (i, left_group) in subgroups.iter().enumerate() {
            for right_group in subgroups[i+1..].iter() {
                for (c1, c2) in left_group.chars().zip(right_group.chars()) {
                    if !(c1 == c2) && !(c1 == '?' || c2 == '?') {
                        continue 'outer;
                    }
                }
            }
        }
        return group_len ;
    }
    label.len()
}


#[cfg(test)]
mod tests {

    const TESTDATA: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    use super::*;

    #[test]
    fn test_p1() {
        assert_eq!(part1(TESTDATA), 16)
    }
    #[test]
    fn test_min_colours() {
        let tests: [(&str, usize); 10] = [
            ("aaaaaa", 1),
            ("ab", 2),
            ("abc", 3),
            ("abab", 2),
            ("a?bc", 4),
            ("?????", 1),
            ("??b??", 1),
            ("?b?b?",1),
            ("??bg?v??", 4),
            ("o??v???y", 5),
            ];
        for (input, expected) in tests {
            assert_eq!(minimal_colours(input),expected);
        }

    }

}