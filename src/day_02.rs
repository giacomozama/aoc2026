use crate::day::Day;

pub struct Day02;

impl Day for Day02 {
    type Input = Vec<u8>;
    type Output1 = u16;
    type Output2 = u16;

    fn id() -> String {
        "02".to_string()
    }

    fn parse_input(input: &str) -> Self::Input {
        let waypoints = "roygbv";

        input
            .chars()
            .map(|c| {
                waypoints
                    .chars()
                    .position(|cc| cc == c)
                    .expect("Invalid input") as u8
            })
            .collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut pos = 0;
        let mut ans = 0u16;

        for &c in input {
            let d = (((c as i8 - pos) + 6) % 6) as u8;
            if d == 0 {
                ans += 6
            } else {
                pos = c as i8;
                ans += d as u16;
            }
        }

        ans
    }

    fn part_2(input: &Self::Input, _: Self::Output1) -> Self::Output2 {
        input.len() as u16 * 6 - 5
    }
}
