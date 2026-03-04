fn main() {
    let input = include_str!("../../input.txt");

    println!("{:?}", part1(&input));
    println!("{:?}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let mut sum = 0;
    for sequence in input.split(",") {
        let (lower_tp, upper_tp) = sequence.split_once('-').unwrap();

        let lower = lower_tp.parse::<u64>().unwrap();
        let upper = upper_tp.parse::<u64>().unwrap();

        for n in lower..=upper {
            let n_string = n.to_string();
            let split = n_string.len() / 2;

            if n_string[split..] == n_string[..split] {
                sum += n
            }
        }
    }
    sum
}

fn part2(input: &str) -> u64 {
    let mut sum = 0;
    for sequence in input.split(",") {
        let (lower_tp, upper_tp) = sequence.split_once('-').unwrap();

        let lower = lower_tp.parse::<u64>().unwrap();
        let upper = upper_tp.parse::<u64>().unwrap();

        for n in lower..=upper {
            let n_string = n.to_string();
            let split = n_string.len() / 2;

            if n_string[split..] == n_string[..split] {
                sum += n
            }
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yeah(){
        let test_input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        assert_eq!(part1(test_input), 1227775554);
    }
    #[test]
    fn yeah2(){
        let test_input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        assert_eq!(part2(test_input), 4174379265);
    }
    
}