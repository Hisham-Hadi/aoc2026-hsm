mod read_input;

use read_input::read_lines;

fn main() {

    let lines = read_lines("day3.txt");
    let matrix: Vec<Vec<char>> = lines
        .into_iter()
        .map(|s: String| s.chars().collect())
        .collect();

    let num_rows = matrix.len();
    let num_cols = matrix[0].len();
    let mut num_squares = 0;

    for row1 in 0..num_rows-1 {
        for col1 in 0..num_cols-1 {
            if matrix[row1][col1] == '#' {
                for col2 in (col1+1)..num_rows {
                    if matrix[row1][col2] == '#' {
                        let side_length = col2-col1;
                        if row1+side_length < num_rows {
                            if matrix[row1+side_length][col1] == '#' && matrix[row1+side_length][col2] == '#' {
                                num_squares += 1;
                            }
                        } 
                    }
                }
            }
        }
    }

    let mut num_all_squares = 0;
    for row1 in 0..num_rows-1 {                               // loop 1
        for col1 in 0..num_cols-1 {                           // loop 2
            if matrix[row1][col1] == '#' {
                //println!("#1 at {},{}", row1, col1);
                for row2 in row1..num_rows {                // loop 3      
                    for col2 in col1+1..num_cols {            // loop 4
                        if matrix[row2][col2] == '#' {
                            //println!("#2 at {},{}", row2, col2);
                            let row_diff = row2-row1;
                            //println!("row_diff: {}", row_diff);
                            let col_diff = col2-col1;
                            //println!("col_diff: {}", col_diff);

                            if col1<row_diff {continue;}
                            if col2<row_diff {continue;}

                            let x3 = row2+col_diff;
                            //println!("x3: {}", x3);
                            let y3 = col2-row_diff;
                            //println!("y3: {}", y3);
                            let x4 = row1+col_diff;
                            //println!("x4: {}", x4);
                            let y4 = col1-row_diff;
                            //println!("y4: {}", y4);

                            if x3 >= num_rows {continue;}
                            if y3 >= num_cols {continue;}
                            if x4 >= num_rows {continue;}
                            if y4 >= num_cols {continue;}

                            //println!("checking {},{} and {},{}", x3, y3, x4, y4);

                            if matrix[x3][y3] == '#' && matrix[x4][y4] == '#' {
                                num_all_squares += 1;
                                //println!("found!");
                            }
                            //println!("if done");
                        }
                    }
                    //println!("loop 4 done;");
                }
                //println!("loop 3 done;");
            }
        }
        //println!("loop 2 done;");
    }
    //println!("loop 1 done;");

    println!("part 1: {}", num_squares);
    println!("part 2: {}", num_all_squares);

}
