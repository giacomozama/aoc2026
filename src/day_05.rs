use std::collections::{HashSet, VecDeque};

use crate::day::Day;

pub struct Day05;

#[derive(Clone, Copy)]
pub enum Btn {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn parse_btn(input: &str) -> Btn {
    if &input[1..2] == "*" {
        Btn::Mult((&input[2..3]).parse().expect("Invalid input"))
    } else if &input[1..2] == "/" {
        Btn::Div((&input[2..3]).parse().expect("Invalid input"))
    } else if &input[1..2] == "o" {
        Btn::Oct
    } else if &input[1..2] == "b" {
        Btn::Bksp
    } else if input.len() == 3 {
        Btn::Append((&input[1..2]).parse().expect("Invalid input"))
    } else {
        Btn::Replace(
            (&input[1..2]).parse().expect("Invalid input"),
            (&input[4..5]).parse().expect("Invalid input"),
        )
    }
}

fn replace_digit(buf: u32, old: u8, new: u8) -> u32 {
    if buf == old as u32 {
        return new as u32;
    }

    let mut mask = 1;
    let mut rem = buf;
    let mut ans = 0;

    while rem > 0 {
        let digit = (rem % 10) as u8;
        ans += mask * if digit == old { new } else { digit } as u32;
        mask *= 10;
        rem /= 10;
    }

    ans
}

fn dec_to_oct(buf: u32) -> u32 {
    let mut mask = 1;
    let mut rem = buf;
    let mut ans = 0;

    while rem > 0 {
        ans += mask * (rem % 8);
        mask *= 10;
        rem /= 8
    }

    ans
}

fn execute_btn(buf: u32, btn: Btn) -> u32 {
    match btn {
        Btn::Append(arg) => buf * 10 + arg as u32,
        Btn::Mult(arg) => buf * arg as u32,
        Btn::Div(arg) => buf / arg as u32,
        Btn::Replace(old, new) => replace_digit(buf, old, new),
        Btn::Oct => dec_to_oct(buf),
        Btn::Bksp => buf / 10,
    }
}

impl Day for Day05 {
    type Input = Vec<Btn>;
    type Output1 = u32;
    type Output2 = u32;

    fn id() -> String {
        "05".to_string()
    }

    fn parse_input(input: &str) -> Self::Input {
        input
            .trim()
            .to_owned()
            .split(" ")
            .map(parse_btn)
            .collect::<Vec<Btn>>()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut queue = VecDeque::from([0]);
        let mut unique = HashSet::<u32>::from([0]);

        for _ in 0..3 {
            for _ in 0..queue.len() {
                let cur = queue.pop_back().unwrap();
                for &btn in input {
                    let next = execute_btn(cur, btn);
                    if unique.insert(next) {
                        queue.push_front(next);
                    }
                }
            }
        }

        unique.iter().sum::<u32>()
    }

    fn part_2(input: &Self::Input, _: Self::Output1) -> Self::Output2 {
        let mut queue = VecDeque::from([0]);
        let mut unique = HashSet::<u32>::from([0]);

        loop {
            let unique_size_at_start = unique.len();
            for _ in 0..queue.len() {
                let cur = queue.pop_back().unwrap();
                for &btn in input {
                    let next = execute_btn(cur, btn);
                    if next < 10_000 && unique.insert(next) {
                        queue.push_front(next);
                    }
                }
            }
            if unique_size_at_start == unique.len() {
                break;
            }
        }

        unique.iter().sum::<u32>()
    }
}
