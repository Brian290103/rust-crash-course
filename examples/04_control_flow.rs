// Topic: Control flow - if/else and if expressions

fn main() {
    let number = 7;

    if number % 2 == 0 {
        // no parentheses in the if statement
        println!("The number is even!");
    } else {
        println!("The number is odd!");
    }

    let label = if number % 2 == 0 { "even" } else { "odd" };
    println!("{}", label);
}
