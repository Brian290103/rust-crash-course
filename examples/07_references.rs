// Topic: References - borrowing, mutable references

fn main() {
    // immutable borrow
    let s1 = String::from("hello "); // owned string created in main
    let len = calculate_length(&s1); // & to borrow instead of move

    println!("The length of '{}' is {}", s1, len);

    // mutable borrow
    let mut s = String::from("hello");
    add_exclamation(&mut s);
    println!("{}!", s);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn add_exclamation(text: &mut String) {
    text.push_str("!"); // temporary exclusive write access
}
