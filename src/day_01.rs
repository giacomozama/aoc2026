use crate::day::Day;

pub struct Day01;

impl Day for Day01 {
    type Input = Vec<usize>;
    type Output1 = u32;
    type Output2 = u32;

    fn id() -> String {
        "01".to_string()
    }

    fn parse_input(input: &str) -> Self::Input {
        input
            .lines()
            .map(|l| l.parse().expect("Invalid input"))
            .collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut count = [0u16; 1000];
        let mut mf_1 = 0usize;
        let mut mf_2 = 1usize;
        let mut mf_3 = 2usize;

        for &n in input {
            count[n] += 1;

            if count[n] >= count[mf_1] {
                mf_3 = mf_2;
                mf_2 = mf_1;
                mf_1 = n;
            } else if count[n] >= count[mf_2] {
                mf_3 = mf_2;
                mf_2 = n;
            } else if count[n] > count[mf_3] {
                mf_3 = n;
            }
        }

        (mf_1 * mf_2 * mf_3) as u32
    }

    fn part_2(input: &Self::Input, _: Self::Output1) -> Self::Output2 {
        let mut count = [1000u16; 1000];

        for &n in input {
            if count[n] == 1000 {
                count[n] = 0;
            }
            count[n] += 1;
        }

        let mut lf_1 = 0usize;
        let mut lf_2 = 1usize;
        let mut lf_3 = 2usize;

        for &n in input {
            if count[n] <= count[lf_1] {
                lf_3 = lf_2;
                lf_2 = lf_1;
                lf_1 = n;
            } else if count[n] <= count[lf_2] {
                lf_3 = lf_2;
                lf_2 = n;
            } else if count[n] < count[lf_3] {
                lf_3 = n;
            }
        }

        (lf_1 * lf_2 * lf_3) as u32
    }
}
