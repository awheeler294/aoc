pub fn solve(input: &[&str]) -> String {
    let part_1 = solve_part_1(input);
    let part_2 = solve_part_2(input);

    format!(" Part1: {part_1} \n Part2: {part_2}")
}

#[derive(Debug, Eq, PartialEq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("unknown waypoint char {value}"),
        }
    }
}

impl Waypoint {
    fn value(&self) -> i32 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn distance_to(&self, other: &Waypoint) -> i32 {
        let a = self.value();
        let b = other.value();

        if b > a {
            b - a
        } else if a > b {
            let mut steps = 0;
            let mut s = a;

            while s != b {
                s = (s + 1) % 6;
                steps += 1;
            }

            steps
        } else {
            6
        }
    }
}

struct Robot {
    position: Waypoint,
    distance: i32,
}

impl Robot {
    fn new() -> Self {
        Self {
            position: Waypoint::Red,
            distance: 0,
        }
    }
}

fn solve_part_1(input: &[&str]) -> i32 {
    let mut robot = Robot::new();

    for token in input[0].chars() {
        let next_waypoint = Waypoint::from(token);
        robot.distance += robot.position.distance_to(&next_waypoint);
        robot.position = next_waypoint;
    }

    robot.distance
}

fn solve_part_2(input: &[&str]) -> i32 {
    let mut waypoints = Vec::new();

    for token in input[0].chars() {
        let waypoint = Waypoint::from(token);
        waypoints.push(waypoint);
    }

    let mut robot = Robot::new();
    waypoints.sort_by_key(|waypoint| std::cmp::Reverse(robot.position.distance_to(waypoint)));

    for waypoint in waypoints {
        robot.distance += robot.position.distance_to(&waypoint);
        robot.position = waypoint;
    }

    robot.distance
}

#[cfg(test)]
mod tests {

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_solve_part_1() {
        for (input, expected) in [
            (["obbvb"], 16),
            (["roygbv"], 11),
            (["vbgyor"], 30),
            (["vvvvvv"], 35),
        ] {
            let actual = solve_part_1(&input);

            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_solve_part_2() {
        for (input, expected) in [
            (["rybryb"], 32),
            (["vrvbvg"], 33),
            (["groovyyoyo"], 55),
            (["roygbvroygbvroygbv"], 103),
        ] {
            let actual = solve_part_2(&input);

            assert_eq!(actual, expected);
        }
    }
}
