use crate::day::Day;

pub struct Day03;

impl Day for Day03 {
    type Input = Vec<Vec<bool>>;
    type Output1 = u32;
    type Output2 = u32;

    fn id() -> String {
        "03".to_string()
    }

    fn parse_input(input: &str) -> Self::Input {
        input
            .lines()
            .map(|l| l.chars().map(|c| c == '#').collect())
            .collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut ans = 0;
        let n = input.len();

        for x in 0..n {
            for y in 0..n {
                if !input[y][x] {
                    continue;
                }
                for d in 1..(n - x.max(y)) {
                    if input[y][x] && input[y + d][x] && input[y][x + d] && input[y + d][x + d] {
                        ans += 1;
                    }
                }
            }
        }

        ans
    }

    fn part_2(input: &Self::Input, part_1_output: Self::Output1) -> Self::Output2 {
        let mut ans = part_1_output;
        let n = input.len();

        for x in 0..n {
            for y in 0..n {
                for d in 2..(n - x.max(y)) {
                    for s in 1..d {
                        if input[y][x + s]
                            && input[y + d - s][x]
                            && input[y + s][x + d]
                            && input[y + d][x + d - s]
                        {
                            ans += 1;
                        }
                    }
                }
            }
        }

        ans
    }
}
