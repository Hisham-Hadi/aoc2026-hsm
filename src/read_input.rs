use std::io::{BufReader, BufRead};
use std::fs::File;

pub fn read_input_bufreader(filename: &str) -> BufReader<File> {
    let full_path = "/home/hisham/Documents/Rust/AdventOfCode/aoc2026/inputs/".to_owned() + filename;
    let input_file =  match File::open(&full_path) {
        Err(why) => panic!("could not open file {} : {}", full_path, why),
        Ok(file) => file,
    };

    let input_file = BufReader::new(input_file);

    input_file
}

pub fn read_lines(filename:&str) -> Vec<String> {

    let input_file = read_input_bufreader(filename);

    let mut output: Vec<String> = Vec::new();

    for line in input_file.lines() {
        let line = match line {
            Ok(contents) => contents,
            Err(_) => panic!("line read gone wrong"),
        };
        output.push(line)
    }
    output
}