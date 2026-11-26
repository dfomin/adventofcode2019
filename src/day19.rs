use std::collections::{BinaryHeap, HashSet, VecDeque};

#[derive(Debug, Clone)]
enum IntCodeState {
    Created,
    WaitInput,
    Halted,
}

#[derive(Clone)]
struct IntCode {
    memory: Vec<i64>,
    index: usize,
    input: VecDeque<i64>,
    output: Vec<i64>,
    state: IntCodeState,
    relative_base: i64,
}

impl IntCode {
    fn new(memory: Vec<i64>, input: VecDeque<i64>) -> Self {
        Self {
            memory,
            index: 0,
            input,
            output: vec![],
            state: IntCodeState::Created,
            relative_base: 0,
        }
    }

    fn add_input(&mut self, input: i64) {
        self.input.push_back(input);
        if matches!(self.state, IntCodeState::WaitInput) {
            self.execute()
        }
    }

    fn parameter(&self, mode_index: usize, mut modes: i64) -> i64 {
        for _ in 0..mode_index - 1 {
            modes /= 10;
        }
        let mode = modes % 10;
        let index = self.index + mode_index;
        match mode {
            0 => self.memory[index],
            1 => index as i64,
            2 => self.memory[index] + self.relative_base,
            _ => panic!(""),
        }
    }

    fn memory_value(&mut self, index: usize) -> &mut i64 {
        while index >= self.memory.len() {
            self.memory.push(0);
        }
        &mut self.memory[index]
    }

    fn execute(&mut self) {
        loop {
            let op = self.memory[self.index] % 100;
            let modes = self.memory[self.index] / 100;

            let op_count = match op {
                1 | 2 | 7 | 8 => 4,
                3 | 4 => 2,
                5 | 6 => 3,
                9 => 2,
                99 => 1,
                _ => panic!("Unexpected command: {}", self.memory[self.index]),
            };

            let ops = (1..op_count)
                .map(|i| self.parameter(i, modes))
                .collect::<Vec<_>>();
            match op {
                1 => {
                    *self.memory_value(ops[2] as usize) =
                        *self.memory_value(ops[0] as usize) + *self.memory_value(ops[1] as usize);
                    self.index += 4;
                }
                2 => {
                    *self.memory_value(ops[2] as usize) =
                        *self.memory_value(ops[0] as usize) * *self.memory_value(ops[1] as usize);
                    self.index += 4;
                }
                3 => {
                    if let Some(next_input) = self.input.pop_front() {
                        *self.memory_value(ops[0] as usize) = next_input;
                        self.index += 2;
                    } else {
                        self.state = IntCodeState::WaitInput;
                        break;
                    }
                }
                4 => {
                    let value = *self.memory_value(ops[0] as usize);
                    self.output.push(value);
                    self.index += 2;
                }
                5 => {
                    if *self.memory_value(ops[0] as usize) != 0 {
                        self.index = *self.memory_value(ops[1] as usize) as usize;
                    } else {
                        self.index += 3;
                    }
                }
                6 => {
                    if *self.memory_value(ops[0] as usize) == 0 {
                        self.index = *self.memory_value(ops[1] as usize) as usize;
                    } else {
                        self.index += 3;
                    }
                }
                7 => {
                    if *self.memory_value(ops[0] as usize) < *self.memory_value(ops[1] as usize) {
                        *self.memory_value(ops[2] as usize) = 1;
                    } else {
                        *self.memory_value(ops[2] as usize) = 0;
                    }
                    self.index += 4;
                }
                8 => {
                    if *self.memory_value(ops[0] as usize) == *self.memory_value(ops[1] as usize) {
                        *self.memory_value(ops[2] as usize) = 1;
                    } else {
                        *self.memory_value(ops[2] as usize) = 0;
                    }
                    self.index += 4;
                }
                9 => {
                    self.relative_base += *self.memory_value(ops[0] as usize);
                    self.index += 2;
                }
                99 => {
                    self.state = IntCodeState::Halted;
                    break;
                }
                _ => panic!("Unexpected command: {}", self.memory[self.index]),
            }
        }
    }
}

fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .split(",")
        .map(|x| x.parse().unwrap())
        .collect::<Vec<i64>>()
}

fn process(input: &str, size: i64) -> i64 {
    let values = parse(input);
    (0..size)
        .flat_map(|x| (0..size).map(move |y| (x, y)))
        .map(|(x, y)| {
            let mut int_code = IntCode::new(values.clone(), VecDeque::from([x, y]));
            int_code.execute();
            int_code.output[0]
        })
        .sum()
}

fn fit_square(input: &str, size: i64) -> i64 {
    let values = parse(input);
    let mut dist = 1;
    let start_x;
    let start_y;
    'outer: loop {
        for x in 0..=dist {
            let y = dist - x;

            let mut int_code = IntCode::new(values.clone(), VecDeque::from([x, y]));
            int_code.execute();
            if int_code.output[0] == 1 {
                start_x = x;
                start_y = y;
                break 'outer;
            }
        }
        dist += 1;
    }
    println!("{} {}", start_x, start_y);
    let mut heap = BinaryHeap::new();
    heap.push((-start_x - start_y, start_x, start_y));
    let mut used = HashSet::from([(start_x, start_y)]);
    while let Some((_, x, y)) = heap.pop() {
        let mut int_code = IntCode::new(values.clone(), VecDeque::from([x, y]));
        int_code.execute();
        if int_code.output[0] == 0 {
            continue;
        }
        for point in [(x + 1, y), (x, y + 1), (x + 1, y + 1)] {
            if used.contains(&point) {
                continue;
            }
            used.insert(point);
            heap.push((-point.0 - point.1, point.0, point.1));
        }

        int_code = IntCode::new(values.clone(), VecDeque::from([x + size - 1, y]));
        int_code.execute();
        if int_code.output[0] == 0 {
            continue;
        }

        int_code = IntCode::new(values.clone(), VecDeque::from([x, y + size - 1]));
        int_code.execute();
        if int_code.output[0] == 0 {
            continue;
        }

        return x * 10000 + y;
    }
    -1
}

pub fn part1(input: &str) -> i64 {
    process(input, 50)
}

pub fn part2(input: &str) -> i64 {
    fit_square(input, 100)
}

#[cfg(test)]
mod tests {
    use crate::read_input;

    use super::*;

    #[test]
    fn test_day19_part1() {
        assert_eq!(process(&read_input(19), 10), 7);
    }

    #[test]
    fn test_day19_part2() {
        assert_eq!(fit_square(&read_input(19), 10), 750090);
    }
}
