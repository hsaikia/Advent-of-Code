use std::collections::{HashSet, VecDeque};

use aoc::io;

enum Action {
    Set(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

const ACTIONS: [Action; 9] = [
    Action::Set(1),
    Action::Set(8),
    Action::Multiply(6),
    Action::Multiply(7),
    Action::Divide(3),
    Action::Replace(0, 5),
    Action::Replace(1, 9),
    Action::Octal,
    Action::Backspace,
];

fn apply_action(current: usize, action: &Action) -> usize {
    match *action {
        Action::Set(x) => current * 10 + x,
        Action::Multiply(x) => current * x,
        Action::Divide(x) => current / x,
        Action::Replace(x, y) => {
            io::parse_num(&current.to_string().replace(&x.to_string(), &y.to_string()))
        }
        Action::Octal => io::parse_num(&format!("{:o}", current)),
        Action::Backspace => current / 10,
    }
}

fn solve<const PART: usize>(available_actions: &[Action]) -> usize {
    let mut answers: HashSet<usize> = HashSet::new();
    let mut list: VecDeque<(usize, usize)> = VecDeque::new();
    list.push_back((0, 0));

    while let Some((current, presses)) = list.pop_front() {
        if PART == 1 && presses > 3 {
            continue;
        }
        answers.insert(current);
        for action in available_actions.iter() {
            let new_current = apply_action(current, action);
            if PART == 2 && new_current.to_string().len() > 4 {
                continue;
            }
            if !answers.contains(&new_current) {
                list.push_back((new_current, presses + 1));
            }
        }
    }
    answers.iter().sum()
}

fn main() {
    println!("{}", solve::<1>(&ACTIONS));
    println!("{}", solve::<2>(&ACTIONS));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        const SAMPLE_ACTIONS: [Action; 6] = [
            Action::Set(9),
            Action::Multiply(9),
            Action::Divide(2),
            Action::Replace(1, 9),
            Action::Octal,
            Action::Backspace,
        ];
        assert_eq!(solve::<1>(&SAMPLE_ACTIONS), 4268);
        assert_eq!(solve::<2>(&SAMPLE_ACTIONS), 35332647);
    }
}
