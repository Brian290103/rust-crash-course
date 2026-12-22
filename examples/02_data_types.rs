// Topic: Data types - scalars and compound types

fn main() {
    // scalars
    let age: u32 = 18; // non-negative 32-bit integer
    let num: i32 = -100; // default for numbers if you don't specify type
    let n1 = -100;
    let temp: f64 = 36.6; // 64-bit floating point for decimals
    let is_active: bool = true; // true or false
    let grade: char = 'A'; // a single character

    println!(
        "age: {}, num: {}, temp: {}, is_active: {}, grade: {}",
        age, num, temp, is_active, grade
    );

    // compound types - mix different types
    // tuple
    let person: (&str, u32, u32) = ("Maya", 29, 5000); // small round brackets

    println!(
        "{} is {} years old, has a salary of {}",
        person.0, person.1, person.2
    );

    // Unsigned = bits have no sign (0 or positive only)
    // Signed = supports negative, zero and positive
    // array
    let scores: [i32; 3] = [45, -56, 34]; // type and size: signed 32-bit, size 3
    println!("first score: {}", scores[0]);
    println!("second score: {}", scores[1]);

    let _ = n1;
}
