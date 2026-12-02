use std::{
    env, fs,
    io::{self, Read},
};

const BUFFER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> io::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "inputs/day02.txt".to_owned());
    let input = if path == "-" {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    } else {
        fs::read_to_string(path)?
    };

    let program = parse_program(&input)?;

    println!("Part 1: {}", part1(&program, &BUFFER));
    println!("Part 2: {}", part2(&program));
    Ok(())
}

fn parse_program(input: &str) -> io::Result<Vec<usize>> {
    input
        .trim()
        .chars()
        .map(|instruction| {
            BUFFER
                .iter()
                .position(|&cell| cell == instruction)
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Неизвестная команда: {instruction:?}"),
                    )
                })
        })
        .collect()
}

fn part1(_program: &[usize], _buffer: &[char; 6]) -> usize {
    let mut result = 0;
    let mut pointer = 0;
    for &instruction in _program {
        result += shift(instruction, pointer);
        pointer = instruction;
    }
    result
}

fn part2(_program: &[usize]) -> usize {
    let mut program = _program.to_vec();
    let mut pointer = 0;
    let mut result = 0;

    while !program.is_empty() {
        let count = program
            .iter()
            .filter(|&&instruction| instruction == pointer)
            .count();
        result += count * BUFFER.len();
        program.retain(|&instruction| instruction != pointer);
        if let Some((index, next)) = program
            .iter()
            .copied()
            .enumerate()
            .max_by_key(|&(_, value)| shift(value, pointer))
        {
            program.remove(index);
            result += shift(next, pointer);
            pointer = next;
        } else {
            break;
        }
    }

    result
}

fn shift(next: usize, current: usize) -> usize {
    if next == current {
        BUFFER.len()
    } else if next > current {
        next - current
    } else {
        BUFFER.len() + next - current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_same_position_travels_full_cycle() {
        for position in 0..BUFFER.len() {
            assert_eq!(shift(position, position), BUFFER.len());
        }
    }

    #[test]
    fn shift_moves_forward() {
        assert_eq!(shift(1, 0), 1);
        assert_eq!(shift(5, 0), 5);
        assert_eq!(shift(4, 2), 2);
    }

    #[test]
    fn shift_wraps_around_buffer() {
        assert_eq!(shift(0, 5), 1);
        assert_eq!(shift(1, 4), 3);
        assert_eq!(shift(0, 1), 5);
    }

    #[test]
    fn buffer_has_expected_order() {
        assert_eq!(BUFFER, ['r', 'o', 'y', 'g', 'b', 'v']);
    }

    #[test]
    fn parses_buffer_letters_in_order() {
        assert_eq!(parse_program("roygbv").unwrap(), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn preserves_repeated_instructions() {
        assert_eq!(parse_program("rr").unwrap(), vec![0, 0]);
    }

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(
            parse_program("\r\nroygbv\r\n").unwrap(),
            vec![0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn parses_empty_program() {
        assert!(parse_program("").unwrap().is_empty());
    }

    #[test]
    fn rejects_unknown_instructions() {
        let error = parse_program("rx").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn example_part1_forward_order() {
        let program = parse_program("roygbv").unwrap();
        assert_eq!(part1(&program, &BUFFER), 11);
    }

    #[test]
    fn example_part1_reverse_order() {
        let program = parse_program("vbgyor").unwrap();
        assert_eq!(part1(&program, &BUFFER), 30);
    }

    #[test]
    fn example_part1_repeated_letter() {
        let program = parse_program("vvvvvv").unwrap();
        assert_eq!(part1(&program, &BUFFER), 35);
    }

    #[test]
    fn example_part2_rybryb() {
        let program = parse_program("rybryb").unwrap();
        assert_eq!(part2(&program), 32);
    }

    #[test]
    fn example_part2_vrvbvg() {
        let program = parse_program("vrvbvg").unwrap();
        assert_eq!(part2(&program), 33);
    }

    #[test]
    fn example_part2_groovyyoyo() {
        let program = parse_program("groovyyoyo").unwrap();
        assert_eq!(part2(&program), 55);
    }

    #[test]
    fn example_part2_repeated_buffer() {
        let program = parse_program("roygbvroygbvroygbv").unwrap();
        assert_eq!(part2(&program), 103);
    }
}
