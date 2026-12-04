use crate::day::Day;

pub struct Day04;

impl Day for Day04 {
    type Input = Vec<Vec<char>>;
    type Output1 = u32;
    type Output2 = u32;

    fn id() -> String {
        "04".to_string()
    }

    fn parse_input(input: &str) -> Self::Input {
        input.lines().map(|l| l.chars().collect()).collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        input.iter().map(solve_for).sum::<u32>()
    }

    fn part_2(input: &Self::Input, _: Self::Output1) -> Self::Output2 {
        solve_for(&input.concat())
    }
}

fn solve_for(barcode: &Vec<char>) -> u32 {
    let mut best = barcode.len();

    'l: for l in (1..barcode.len()).rev() {
        let mut buf = barcode[0..l].to_owned();

        for t in (l..=barcode.len() / l * l).step_by(l) {
            for s in 0..l {
                if t + s == barcode.len() {
                    break;
                }

                let b = barcode[t + s];

                if b == '?' {
                    continue;
                }

                let a = buf[s];

                if a == '?' {
                    buf[s] = b;
                    continue;
                }

                if a != b {
                    continue 'l;
                }
            }
        }

        best = l;
    }

    return best as u32;
}
