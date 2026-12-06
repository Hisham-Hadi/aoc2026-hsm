mod read_input;

use std::{collections::HashMap, io::BufRead};

use read_input::read_input_bufreader;

fn main() {

    let input_file = read_input_bufreader("day4.txt");
    let mut total = 0;

    for line in input_file.lines() {
        let input_string = match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };

        let letters: Vec<char> = input_string.chars().collect();
        let input_length = letters.len(); 
        let mut positions = HashMap::new();

        for i in 0..letters.len() {
            let letter = letters[i];
            if letter != '?' {
                let count: &mut Vec<usize> = positions.entry(letter).or_insert(Vec::new());
                count.push(i);
            }
        }

        let unique_letters = positions.keys().len();
        

        if unique_letters == 0 {
            total += 1;
            //println!("{} : {} (sp1)", input_string, 1);
            continue;
        }

        if unique_letters==input_length {
            total += input_length;
            //println!("{} : {} (sp2)", input_string, input_length);
            continue;
        }

        for token_size in unique_letters..input_length {
            //println!("checking token_size {}", token_size);
            let mut works = true;
            for (current_letter, pos_vec) in &positions {
                //println!("checking letter {}, appearing at {:?}", *current_letter, pos_vec);

                for pos in pos_vec {
                    let pos_hash = pos%token_size;
                    //println!("For position {}, the hash is {}", pos, pos_hash);
                    
                    for check_index in (pos_hash..input_length).step_by(token_size) {
                        //println!("checking what is at index {}", check_index);
                        if letters[check_index]!=*current_letter && letters[check_index]!='?' {
                            //println!("its not something we want. this won't work");
                            // this won't work
                            works = false;
                            break;
                        }
                    }
                    // if all check indexes succeeded, go to next pos
                    // if it doesn't work, no need to check this token size at all
                    if !works {
                        //println!("exit loop 3");
                        break;
                    }
                }
                // if all of these worked, go to next letter
                // if it doesn't work, no need to check this token size at all
                if !works {
                    //println!("exit loop 2");
                    break;
                }

            }
            // if all of these worked, this is the answer
            if works {
                total += token_size;
                if unique_letters>1 {
                    println!("{} : {}", input_string, token_size);
                }
                break;
            }

        }

    }
    println!("total : {}", total);

}