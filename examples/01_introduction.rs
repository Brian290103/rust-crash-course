// Topic: Introduction - constants, mutability, shadowing
// MAX_POINTS is always immutable; type is required for constants.
// Use underscores in numeric literals for readability (e.g. 100_000).

const MAX_POINTS: u32 = 100_000;

fn main() {
    let mut x = 10; // mutable variable - can be changed
    println!("The value of x is {}", x); // {} curly braces are placeholders

    // reassigning
    x = 6;
    println!("the new value of x is {}", x);

    // SHADOWING
    let y = 5;
    // if we declare a variable and don't use it, Rust will warn us (not an error)

    println!("y is : {}", y); // remember the semicolon after statements

    let y = y + 1; // reassign without 'mut' by shadowing
    let y = y * 3; // each y is a completely new value - transform step by step
    println!("y now is : {}", y);

    println!("MAX_POINTS = {}", MAX_POINTS);
}
