mod read_input;

use std::{collections::HashMap, io::BufRead};
use read_input::read_input_bufreader;

#[derive(Clone)]
enum Step {
    LOC(i32, i32),
    MOVE(String, i32, i32),
    MID(String, String)
}

fn main() {

    let input_file = read_input_bufreader("day7.txt");
    let mut registry: HashMap<String, Vec<Step>> = HashMap::new();
    for line in input_file.lines() {
        let input_string= match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };
        
        let (id, step) = parse_input(input_string);

        let entry = registry.entry(id).or_insert(Vec::new());
        (*entry).push(step);
    }
    //println!("inputs ready");

    let entry = registry.get("SHOVEL").expect("missing entry");
    let (x, y, found) = dfs_solve(&entry[0], &registry);

    println!("{} {} {}", x, y, found);
}

fn parse_input(str: String) -> (String, Step) {
    if str.contains("is at") {
        let vec= str.split(|c| c==' ' || c==',').collect::<Vec<&str>>();
        let id0 = vec[0];
        let x = vec[3].parse::<i32>().unwrap();
        let y = vec[4].parse::<i32>().unwrap();
        (String::from(id0), Step::LOC(x, y))
    } else if str.contains("from"){
        let vec= str.split(|c| c==' ' || c==',').collect::<Vec<&str>>();
        let id0 = vec[0];
        let id1 = vec[5];
        let delta_x = vec[2].parse::<i32>().unwrap();
        let delta_y = vec[3].parse::<i32>().unwrap();
        (String::from(id0), Step::MOVE(String::from(id1), delta_x, delta_y))
    } else if str.contains("between"){
        let vec= str.split(|c| c==' ' || c==',').collect::<Vec<&str>>();
        let id0 = vec[0];
        let id1 = vec[3];
        let id2 = vec[5];
        (String::from(id0), Step::MID(String::from(id1), String::from(id2)))
    } else {
        panic!("weird input");
    }
}

fn dfs_solve(step: &Step, registry: &HashMap<String, Vec<Step>>) -> (i32, i32, bool) {
    match step {
        Step::LOC(x, y) => {
            // println!("Lucky! Found Loc({}, {})", x, y);
            (*x, *y, true)
        },
        Step::MOVE(id1,x1 ,y1 ) => {
            // println!("Processing Move({},{},{})", id1, x1, y1);
            match registry.get(id1) {
                Some(vec) => {
                    for next_step in vec {
                        // println!("found a step to follow");
                        let (x2, y2, found) = dfs_solve(next_step, registry);
                        if found {
                            // println!("that step worked. x2,y2 = {},{}", x2, y2); 
                            return (x1+x2, y1+y2, true);
                        }
                    }
                    // println!("none of the steps worked");
                    return (0, 0, false);
                },
                None => {
                    // println!("found no steps to follow");
                    return (0, 0, false); 
                },
            }
        },
        Step::MID(id1, id2 ) => {
            // println!("Processing Mid({},{})", id1, id2);
            let (mut x1, mut x2, mut y1, mut y2, mut found) = (0,0,0,0, false);
            // println!("trying to resolve {}", id1);
            match registry.get(id1) {
                Some(vec) => {
                    for next_step in vec {
                        // println!("found a step to follow");
                        (x1, y1, found) = dfs_solve(next_step, registry);
                        if found {
                            // println!("that step worked. x1,y1 = {},{}", x1, y1);  
                            break;
                        }
                    }
                    if !found {
                        // println!("none of the steps worked");
                        return (0, 0, false);
                    }                    
                },
                None => { 
                    // println!("found no steps to follow");
                    return (0, 0, false); 
                },
            }

            // println!("trying to resolve {}", id2);
            match registry.get(id2) {
                Some(vec) => {
                    for next_step in vec {
                        // println!("found a step to follow");
                        (x2, y2, found) = dfs_solve(next_step, registry);
                        if found {
                            // println!("that step worked. x2,y2 = {},{}", x2, y2); 
                            break;
                        }
                    }
                    if !found {
                        // println!("none of the steps worked");
                        return (0, 0, false);
                    }
                },
                None => { 
                    // println!("found no steps to follow");
                    return (0, 0, false);
                },
            }

            return ((x1+x2)/2, (y1+y2)/2, true);
        },
    }
}

