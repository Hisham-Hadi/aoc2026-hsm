mod read_input;

use std::io::BufRead;

use read_input::read_input_bufreader;

fn main() {

    let input_file = read_input_bufreader("day4.txt");
    let mut total = 0;
    let mut input_long_string = String::new();

    for line in input_file.lines() {
        let input_string= match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };
        input_long_string += &input_string;
    }

    //println!("{}", input_long_string);

    let input_vec: Vec<char> = input_long_string.chars().collect();
    
    let word_length = input_vec.len();
    for token_size in 1..word_length+1 {
        //println!("evaluating token_size {}", token_size);
        let mut works = true;
        for base_index in 0..token_size {
            //println!("evaluating base_index {}", base_index);
            let mut letter = '?';
            let mut letter_found = false;
            for index in (base_index..word_length).step_by(token_size) {
                //println!("evaluating index {}", index);
                if !letter_found && input_vec[index]!='?' {
                    letter = input_vec[index];
                    letter_found = true;
                    //println!("letter_should be {}", letter);
                } else if letter_found && (input_vec[index]!=letter && input_vec[index]!='?') {
                    // token size won't work
                    //println!("letter found is {}, won't work", input_vec[index]);
                    works = false;
                    break;
                }
            }
            if !works {break;}
        }
        if works {
            //println!("{}: {}", input_string, token_size);
            total+=token_size;
            break;
        }
    }
    
    println!("total: {}", total);


}