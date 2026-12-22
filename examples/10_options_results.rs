// Topic: Option, Result and error handling; Vec; owned vs borrowed str

fn divide(a: f64, b: f64) -> Result<f64, String> {
    // two outcomes, one must be the error
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn find_user(id: u32) -> Option<String> {
    // Option<String> has two outcomes: Some or None
    if id == 1 {
        Some(String::from("Brian")) // returns something
    } else {
        None
    }
}

fn main() {
    let result = find_user(1);

    match divide(10.0, 2.0) {
        Ok(value) => println!("The result is: {}", value),
        Err(e) => println!("Error {}", e),
    }

    match divide(10.0, 0.0) {
        Ok(value) => println!("The result is: {}", value),
        Err(e) => println!("Error {}", e),
    }

    match result {
        // forces you to write code for both possibilities
        Some(name) => println!("Found {}", name),
        None => println!("No user found!"),
    }

    // Vec - growable list
    let mut scores: Vec<i32> = Vec::new();
    let arr: [i32; 3] = [23, 34, 45]; // fixed-size array

    (&mut scores).push(89);
    (&mut scores).push(69);

    for score in &scores {
        println!("Score is {}", score);
    }

    println!("first score: {}", scores[0]);

    let owned: String = String::from("hello"); // owned, lives on the heap
    let borrowed: &str = "world"; // baked into the program itself

    println!("{}, {}", owned, borrowed);

    let _ = arr;
}
