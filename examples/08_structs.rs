// Topic: Structs - grouping data, impl methods

// similar to classes in other languages: create objects and attach methods
#[derive(Debug)] // auto-generate debug printing support

struct User {
    // data grouped under one type with named fields
    username: String,
    age: u32,
    active: bool,
}

fn main() {
    let user1 = User {
        username: String::from("Brian Saitabau"),
        active: true,
        age: 23,
    };

    println!("{:?}", user1); // debug format; Rust doesn't print {} by default

    println!(
        "{} is {} years old and their account is {}",
        user1.username,
        user1.age,
        if user1.active { "ACTIVE" } else { "NOT-ACTIVE" }
    );

    println!("{}", user1.describe()); // no need to pass self
}

// attach a method to a struct using impl
impl User {
    fn describe(self) -> String {
        format!("{} (active: {})", self.username, self.active)
    }
}
