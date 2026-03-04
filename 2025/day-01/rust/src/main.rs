use std::ops::Add;

fn main() {
    let input = include_str!("../../input.txt");

    println!("{:?}", part1(&input));
    println!("{:?}", part2(&input));
}

fn part1(input: &str) -> i32 {
    let (_, password) = input.lines().fold((50, 0), |(mut dial, mut password), line| {
        let rotation = line.as_bytes()[0];
        let amount: i32 = line[1..].parse().unwrap();
        // 76 = L, 82 = R
        match rotation {
            76 => dial -= amount,
            82 => dial += amount,
            _ => ()
        }
        dial = dial.rem_euclid(100);
        
        if dial == 0 {password += 1};

        (dial, password)
    });
    password
}

fn part2(input: &str) -> i32 {
    let (_, password) = input.lines().fold((50, 0), |(mut dial, mut password), line| {
        let amount: i32 = line[1..].parse().unwrap();
        // 76 = L, 82 = R
        match line.as_bytes()[0] {
            76 => {
                let percentage = (100 - dial) % 100;
                password += (percentage + amount) / 100; 
                dial = (dial - amount).rem_euclid(100);
            },
            82 => {password += (dial + amount) / 100; dial = (dial + amount) % 100},
            _ => ()
        }
        (dial, password)
    });
    password
}

#[cfg(test)]
mod tests {
    use super::*;

    
}