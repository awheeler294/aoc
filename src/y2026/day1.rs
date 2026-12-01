use std::collections::HashMap;

pub fn solve(input: &[&str]) -> String {
    let part_1 = solve_part_1(input);
    let part_2 = solve_part_2(input);

    format!(" Part1: {part_1} \n Part2: {part_2}")
}

fn solve_part_1(input: &[&str]) -> u32 {
    let mut frequency = HashMap::new();

    for line in input {
        let Ok(id) = line.parse::<u32>() else {
            panic!("could not parse {line} as u32");
        };

        frequency
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let sorted = {
        let mut unsorted = Vec::from_iter(frequency);
        unsorted.sort_by_key(|(_id, count)| *count);
        unsorted
    };

    sorted
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

fn solve_part_2(input: &[&str]) -> u32 {
    let mut frequency = HashMap::new();

    for line in input {
        let Ok(id) = line.parse::<u32>() else {
            panic!("could not parse {line} as u32");
        };

        frequency
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let sorted = {
        let mut unsorted = Vec::from_iter(frequency);
        unsorted.sort_by_key(|(_id, count)| *count);
        unsorted
    };

    sorted.into_iter().take(3).map(|(id, _count)| id).product()
}

#[cfg(test)]
mod tests {

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_solve_part_1() {
        let input = [
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];

        let expected = 186276;

        let actual = solve_part_1(&input);

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_solve_part_2() {
        let input = [
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];

        let expected = 193050;

        let actual = solve_part_2(&input);

        assert_eq!(actual, expected);
    }
}
