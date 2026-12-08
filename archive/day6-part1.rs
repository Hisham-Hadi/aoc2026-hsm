mod read_input;

use std::{collections::HashMap, io::BufRead};

use read_input::read_input_bufreader;

fn main() {

    let input_file = read_input_bufreader("day6.txt");
    let mut inputs: Vec<Vec<u32>> = Vec::new();

    for line in input_file.lines() {
        let input_string= match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };

        let input_vec: Vec<u32> = input_string.split(|c| c==',' || c=='-')
                                                .map(|s| s.parse::<u32>().unwrap())
                                                .collect();
        inputs.push(input_vec);
    }

    let mut edgecount: HashMap<u32, usize> = HashMap::new();
    compute_edgecount(&inputs, &mut edgecount);
    let mut middle = 0;
    
    loop {

        let mut edge_ids = Vec::new();
        for (key, value) in &edgecount {
            if *value<5 {
                edge_ids.push(*key);
            }
        }

        // adjust edge counts
        for id in &edge_ids {

            let ec = edgecount.get_mut(id).expect("Node not found");
            *ec = 0;

            for vec in &inputs {
                if (*vec).contains(id) {
                    if (*vec)[0]==*id {
                        for neighbour in &(*vec)[1..] {
                            let ec = edgecount.get_mut(&neighbour).expect("Node not found");
                            if *ec == 0 {continue;}
                            *ec -= 1;
                        }
                    } else {
                        let ec = edgecount.get_mut(&(*vec)[0]).expect("Node not found");
                        if *ec == 0 {continue;}
                        *ec -= 1;
                    }
                }
            }
        }

        let mut egde_sum = 0;
        
        for (key, value) in &edgecount {
            egde_sum += value;
            if *value == 1 {
                middle = *key;
            }
        }
        
        if egde_sum==1 {
            break;
        }

    }

    println!("middle: {}", middle);

}

fn compute_edgecount(inputs: &Vec<Vec<u32>>, edgecount: &mut HashMap<u32, usize>) {
    for input_vec in inputs {
        let ec = edgecount.entry(input_vec[0]).or_insert(1);
        *ec += input_vec.len()-1;

        for id in &input_vec[1..] {
            let ec = edgecount.entry(*id).or_insert(1);
            *ec += 1;
        }
    }
}