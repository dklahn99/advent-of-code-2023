use itertools::Itertools;

const INPUT_FILE: &str = "src/input.txt";

fn main() {
    let contents = std::fs::read_to_string(INPUT_FILE).expect("Unable to read file.");
    let nums: Vec<i32> = contents
        .split("\n")
        .map(|x| x.parse().expect(format!("could not parse {}", x).as_str()))
        .collect();
    let mut counts: Vec<(i32, usize)> = nums
        .iter()
        .counts()
        .iter()
        .map(|(k, v)| (**k, *v))
        .collect();
    counts.sort_by_key(|x| x.1);
    let most_common: Vec<&(i32, usize)> = counts.iter().rev().collect();
    println!("Most common: {:?}", &most_common[0..3]);
    println!("Least common: {:?}", &counts[0..3]);
}
