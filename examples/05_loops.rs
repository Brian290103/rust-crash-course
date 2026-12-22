// Topic: Loops - loop, while, for, ranges, arrays

fn main() {
    let number = 6;

    // loop keyword - like a for loop
    let mut counter = 0;

    let result = loop {
        counter += 1; // increase until it is 5

        if counter == 5 {
            // break carries a value out of the loop
            break counter * 2;
        }
    };

    println!("loop result is {}", result);

    // while loop
    let mut n = 3;
    while n != 0 {
        println!("while loop 'n': {}", n);
        n -= 1;
    }

    println!("\n");
    println!("=============");
    println!("LOOP OVER RANGE");
    println!("=============");
    for i in 1..4 {
        // prints 1,2,3 (includes 1, excludes 4) - like Python range
        println!("{}", i);
    }

    println!("\n");
    println!("=============");
    println!("LOOP OVER AN ARRAY");
    println!("=============");

    let scores = [90, 45, 43, 34, 23];
    for score in scores {
        println!("score is: {}", score);
    }

    let _ = number;
}
