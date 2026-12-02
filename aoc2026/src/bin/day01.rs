use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    let mut num_appearance = HashMap::new();
    for line in input.split("\n") {
        if num_appearance.contains_key(line) {
            let mut count: u32 = *num_appearance.get(line).unwrap();
            count += 1;
            num_appearance.insert(line, count);
        } else {
            num_appearance.insert(line, 1);
        }
    }
    let mut top: Vec<_> = num_appearance.iter().collect();
    top.sort_unstable_by(|a, b| b.1.cmp(a.1));
    top.truncate(3);
    let mut mult = 0;
    for item in &top {
        if &mult == &0 {
            mult += item.0.parse::<u64>().unwrap();
        } else {
            mult = mult * item.0.parse::<u64>().unwrap();
        }
    }
    return mult;
}

fn part2(input: &str) -> u64 {
    let mut num_appearance = HashMap::new();
    for line in input.split("\n") {
        if line == "" {
        } else {
            if num_appearance.contains_key(line) {
                let mut count: u32 = *num_appearance.get(line).unwrap();
                count += 1;
                num_appearance.insert(line, count);
            } else {
                num_appearance.insert(line, 1);
            }
        }
    }
    let mut top: Vec<_> = num_appearance.iter().collect();
    top.sort_unstable_by(|a, b| a.1.cmp(b.1));
    top.truncate(3);
    let mut mult = 0;
    for item in &top {
        println!("{}", item.0);
        if &mult == &0 {
            mult += item.0.parse::<u64>().unwrap();
        } else {
            mult = mult * item.0.parse::<u64>().unwrap();
        }
    }
    return mult;
}

fn main() {
    let input = std::fs::read_to_string("inputs/day01_a.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
