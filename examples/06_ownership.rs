// Topic: Ownership - move vs clone

fn main() {
    let s1 = String::from("hello"); // heap-allocated growable string (different from &str)
    // let s2 = s1; // value moved, s1 can no longer be accessed
    //
    let s2 = s1.clone(); // duplicates the heap data

    println!("{}", s1);
    println!("{}", s2);
}
