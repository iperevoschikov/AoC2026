use std::{
    env, fs,
    io::{self, Read},
};

fn main() -> io::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "inputs/day__DAY__.txt".to_owned());
    let input = if path == "-" {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    } else {
        fs::read_to_string(path)?
    };

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(_input: &str) -> u64 {
    todo!("Решить первую часть дня __DAY__")
}

fn part2(_input: &str) -> u64 {
    todo!("Решить вторую часть дня __DAY__")
}

// Когда появится условие, добавь примеры и проверки:
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn example_part1() {
//         let input = include_str!("../../examples/day__DAY__.txt");
//         assert_eq!(part1(input), 42); // Замени на ответ из условия.
//     }
// }
