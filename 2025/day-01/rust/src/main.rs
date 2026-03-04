fn main() {
    let input = include_str!("../../input.txt");

    println!("{:?}", part1(&input));
}

fn part1(input: &str) -> i32 {
    let (_, password) = input.lines().fold((50, 0), |(mut dial, mut password), line| {
        let rotation = line.as_bytes()[0];
        let amount: i32 = line[1..].parse().unwrap();

        match rotation {
            76 => dial -= amount,
            82 => dial += amount,
            _ => ()
        }
        dial = dial.rem_euclid(100);
        
        if dial == 0 {
            password += 1;
        }
        (dial, password)
    });
    password
}
#[cfg(test)]
mod tests {
    use super::*;

    
}