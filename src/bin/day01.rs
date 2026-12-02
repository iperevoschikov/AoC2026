use std::{
    collections::HashMap,
    env, fs,
    io::{self, Read},
};

fn main() -> io::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "inputs/day01.txt".to_owned());
    let input = if path == "-" {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    } else {
        fs::read_to_string(path)?
    };

    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> io::Result<u64> {
    frequency_product(input, false)
}

fn part2(input: &str) -> io::Result<u64> {
    frequency_product(input, true)
}

fn frequency_product(input: &str, ascending: bool) -> io::Result<u64> {
    let mut counts = HashMap::new();
    for token in input.split_whitespace() {
        let number = token.parse::<u64>().map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Некорректное число {token:?}: {error}"),
            )
        })?;
        *counts.entry(number).or_insert(0_usize) += 1;
    }

    if counts.len() < 3 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Нужно хотя бы три различных числа",
        ));
    }

    let mut frequencies: Vec<_> = counts.into_iter().collect();
    // При равной частоте первым выбираем меньшее число.
    frequencies.sort_unstable_by(|(left_number, left_count), (right_number, right_count)| {
        let order = if ascending {
            left_count.cmp(right_count)
        } else {
            right_count.cmp(left_count)
        };
        order.then_with(|| left_number.cmp(right_number))
    });

    let top = &frequencies[..3];
    if top.iter().any(|&(number, _)| number == 0) {
        return Ok(0);
    }
    top.iter().try_fold(1_u64, |product, &(number, _)| {
        product.checked_mul(number).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Произведение не помещается в u64",
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let input = include_str!("../../examples/day01.txt");
        assert_eq!(part1(input).unwrap(), 186_276);
    }

    #[test]
    fn example_part2() {
        let input = include_str!("../../examples/day01.txt");
        // 55 встречается один раз, 45 — два, 78 — три.
        assert_eq!(part2(input).unwrap(), 193_050);
    }

    #[test]
    fn ties_choose_smaller_numbers() {
        assert_eq!(part1("4 3 2 1").unwrap(), 6);
        assert_eq!(part2("4 3 2 1").unwrap(), 6);
    }

    #[test]
    fn accepts_whitespace_and_zero() {
        assert_eq!(part1("0\r\n0\t2 2\n3").unwrap(), 0);
    }

    #[test]
    fn requires_three_distinct_numbers() {
        for input in ["", "1", "1 1 2"] {
            assert!(part1(input).is_err());
            assert!(part2(input).is_err());
        }
    }

    #[test]
    fn rejects_invalid_numbers() {
        assert!(part1("1 2 invalid").is_err());
        assert!(part2("1 2 invalid").is_err());
    }

    #[test]
    fn reports_product_overflow() {
        assert!(part1("18446744073709551615 2 3").is_err());
        assert!(part2("18446744073709551615 2 3").is_err());
    }

    #[test]
    fn zero_product_does_not_overflow() {
        assert_eq!(
            part1("18446744073709551615 18446744073709551615 2 2 0").unwrap(),
            0
        );
    }
}
