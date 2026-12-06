mod read_input;

use std::{collections::{HashSet, VecDeque}, io::BufRead};

use read_input::read_input_bufreader;

fn main() {

    let input_file = read_input_bufreader("day5.txt");

    for line in input_file.lines() {
        let input_string= match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };

        let buttons: Vec<&str> =input_string.split(' ')
                                           .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
                                           .collect();

        let mut queue: VecDeque<u32> = VecDeque::from([0]);
        let mut achievable = HashSet::new();
        achievable.insert(0);
        let mut sum = 0;

        while !queue.is_empty() {
            let current_val = queue.pop_front().unwrap();
            for button in &buttons {
                let new_val = process_key(*button, current_val);
                if new_val>9999 {continue;}
                if let None = achievable.get(&new_val) {
                    achievable.insert(new_val);
                    sum += new_val;
                    //println!("sum: {}", sum);
                    if !queue.contains(&new_val) {
                        queue.push_back(new_val);
                    };
                };
            }
        }

        println!("sum: {}", sum);
    }
    

}



fn process_key(key: &str, current_val: u32) -> u32 {
    if key=="bksp" {
        current_val/10
    } else if key=="oct" {
        dec_to_oct(current_val)
    } else if key.len()==2 {
        if key.chars().nth(0)==Some('*') {
            current_val*(key.chars().nth(1).unwrap().to_digit(10).unwrap())
        } else if key.chars().nth(0)==Some('/') {
            current_val/(key.chars().nth(1).unwrap().to_digit(10).unwrap())
        } else {
            panic!("invalid input");
        }
    } else if key.chars().nth(1)==Some('-'){
        let from = key.chars().nth(0).unwrap();
        let to = key.chars().nth(3).unwrap();
        
        let newstr: String = current_val.to_string()
                        .chars()
                        .map(|c| if c==from {to} else {c})
                        .collect();

        newstr.parse().expect("valid number")
    } else {
        current_val*10 + key.chars().nth(0).unwrap().to_digit(10).unwrap()
    }
}

fn dec_to_oct(dec: u32) -> u32 {
    let mut answer = 0;
    let mut place = 1;
    let mut dec = dec;
    

    while dec>0 {
        answer = answer + (dec%8)*place;
        place *= 10;
        dec /= 8;
    }
    
    answer
}