fn main() {
    let input = include_str!("../../input.txt");

    println!("{:?}", part1(&input));
    println!("{:?}", part2(&input));
}

fn part1(input: &str) -> i32 {
    input.lines().map(|line| {
        let (rotation, amount) = line.split_at(1);
        (rotation.as_bytes()[0], amount.parse::<i32>().unwrap())
    }).scan(50, |dial, (rotation, amount)| {
        // 76 = L, 82 = R
        *dial = match rotation {
            76 => *dial - amount,
            82 => *dial + amount,
            _ => unreachable!()
        }.rem_euclid(100);
        Some(*dial == 0) // <-- the_some
    }).filter(|the_some| *the_some).count() as i32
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
    #[test]
    fn yeah() {
        let input = include_str!("../../input.txt");

        assert_eq!(part1(input), 1158);
    }
}