use std::{collections::HashMap, io::BufRead};

mod read_input;

use read_input::read_input_bufreader;

fn main() {

    let input_file = read_input_bufreader("day2.txt");

    let mut block_count = 0;
    let mut last_encoding = 0;
    let mut letter_counts = HashMap::new();

    for line in input_file.lines() {
        let line = match line {
            Ok(contents) => contents,
            Err(_) => panic!("line read gone wrong"),
        };

        for letter in line.chars() {
            let encoding = match letter {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                //'r' => 6,
                _ => 9            
            };
            //println!("letter, encoding: ({},{})", letter, encoding);
            let count = letter_counts.entry(encoding).or_insert(0);
            *count+=1;

            if encoding <= last_encoding {
                block_count += 1;
                //println!("block crossed");
            }

            last_encoding = encoding;
        }
    }

    println!("{}", block_count*6+last_encoding);
    println!("{:?}", letter_counts);

    // part 2

    let mut encoding = 0;
    let mut last_encoding = 0;
    let mut distance = 0;

    while letter_counts.keys().len() > 0 {
        //println!("starting loop with enc: {}", encoding);
        let encoding_entry = letter_counts.get(&encoding);
        if let Some(val) = encoding_entry {
            let step = last_encoding-encoding;
            if step < 0 {
                distance += encoding-last_encoding;
            } else {
                distance += 6 - (last_encoding-encoding);
            }
            distance += (*val-1)*6;
            
            letter_counts.remove(&encoding);
            last_encoding = encoding;
            println!("found {}, distance: {}", encoding, distance);
        }
        encoding = match encoding {
            0 => 5,
            _ => encoding-1,
        };
        println!("setting enc to {}, hashmap size {}", encoding, letter_counts.keys().len());
        
    }

    println!("distance: {}", distance);

}
