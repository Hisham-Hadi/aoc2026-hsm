use std::collections::HashMap;
use std::io::BufRead;

mod read_input;

use read_input::read_input_bufreader;

fn main() {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    let input_file = read_input_bufreader("day1.txt");

    for line in input_file.lines() {
        let line = match line {
            Ok(contents) => contents,
            Err(_) => panic!("line read gone wrong"), 
        };
        let line_as_num: u32 = line.parse().unwrap();

        let count = counts.entry(line_as_num).or_insert(0);
        *count += 1;
    }

    let mut first = (0,0);
    let mut second = (0,0);
    let mut third = (0,0);

    for (key, value) in &counts {
        if *value >= first.1 {
            third = second;
            second = first;
            first = (*key, *value);
        } else if *value >= second.1 {
            third = second;
            second = (*key, *value);
        } else if *value >= third.1 {
            third = (*key, *value);
        }
    }
    
    let product1 = first.0 * second.0 * third.0; 
    println!("{:?}, {:?}, {:?}, product = {}", first, second, third, product1); 

    let mut last = (1000,2001);
    let mut second_last = (1000,2001);
    let mut third_last = (1000,2001);

    for (key, value) in &counts {
        if *value <= last.1 {
            third_last = second_last;
            second_last = last;
            last = (*key, *value);
        } else if *value <= second_last.1 {
            third_last = second_last;
            second_last = (*key, *value);
        } else if *value <= third_last.1 {
            third_last = (*key, *value);
        }
    }

    let product2 = last.0 * second_last.0 * third_last.0; 
    println!("{:?}, {:?}, {:?}, product = {}", last, second_last, third_last, product2);

}
