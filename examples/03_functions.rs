// Topic: Functions

fn main() {
    greet("Brian");
    println!("{}", add(32, 45));
}

fn greet(name: &str) {
    // name must be typed
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b // no return keyword; expression becomes the return value (no trailing semicolon)
}
