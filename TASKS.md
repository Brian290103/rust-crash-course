INTRODUCTION

const MAX_POINS: u32 = 100_000; // always immutable - type is required, use underscore in the variable names for constants,
// types i.e. u32 -  means unsigned value

fn main() {
    let mut x = 10; // Imutable varible by default cannot be changed
    println!("The value of x is {}", x); // {} curly braces are placeholders

    // try reassigning
    x = 6; // cannot assign twice to immutable variable

    println!("the new value of x is {}", x);

    // SHADOWING
    let y = 5;
    // if we all a variable and we dont use it in our code rust will defitelt warn us but this is not a error

    println!("y is : {}", y); // make sure to add semicolon after all your statements

    let y = y + 1; // we can reassign without making the initial y mutable using the 'mut' keyword
    let y = y * 3; // each y value is a compleltely new value for y - we can  transform each vaue step by step without using mut
    println!("y now is : {}", y);
}

DATA TYPES

fn main() {
    // scalars
    let age: u32 = 18; // non negative 32 big integer
    let num: i32 = -100; //default for numbers if you dont specify type
    let n1 = -100;
    let temp: f64 = 36.6; // 64 bit floating point numer for decimals
    let is_active: bool = true; // true or false
    let grade: char = 'A'; // a single character to rep anything

    //define variables with keyword let = give types
    //

    println!(
        "age: {}, num: {}, temp: {}, is_active: {}, grade: {}",
        age, num, temp, is_active, grade
    );

    // compound types - lets you mix different types
    // tuple

    let person: (&str, u32, u32) = ("Maya", 29, 5000); //denote with small round brackets

    println!(
        "{} is {} years old, has a salary of {}",
        person.0, person.1, person.2
    );

    // Unsigned means the bits have no sign - 0 r positive only
    // Signed means the type supports negative numbers as well as zero and positive numbers, -ve, +ve, 0
    // array
    let scores: [i32; 3] = [45, -56, 34]; // provide the type and the size - signed 32 bit value with a size of 3
    // take note the tuple and the array style they both have
    println!("first score: {}", scores[0]);
    println!("second score: {}", scores[1]);
}


FUNCTIONS


fn main() {
    greet("Brian");
    println!("{}", add(32, 45));
}

fn greet(name: &str) {
    // the name must be typed needs to have a type defined
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b // no need for return keyword define te retrun type at the top, its an expereision its value bauto becoems the reurn value if you dont add a semi colon turns it into a stetemnt other ise an expession
}


CONTROL FLOW

fn main() {
    let number = 7;

    if number % 2 == 0 {
        // no parenthes in the if statement
        println!("The number is even!");
    } else {
        println!("The number is odd!");
    }

    let label = if number % 2 == 0 { "even" } else { "odd" };
    println!("{}", label);
}


LOOPS
fn main() {
    let number = 6;

    // loop - loop keyword - this is like a for loop

    let mut counter = 0;

    let result = loop {
        counter += 1; // increasing the valueof counter until it is 5

        if counter == 5 {
            // if it is 5 we break the counter and multiply the value 5 by 2
            // break statement auto returns the value inside of it
            break counter * 2; // breaks carries a value out of the loop
        }
    };

    println!("loop result is {}", result);

    // while loop - like runs in reverse
    let mut n = 3;
    while n != 0 {
        println!("while loop 'n': {}", n);
        n -= 1
    }

    println!("\n");
    // loop over range and array
    println!("=============");
    println!("LOOP OVER RANGE");
    println!("=============");
    for i in 1..4 {
        // prints everthing in better 1 and 4 including 1 but excludes 4 like less than 4 -- alomost like in python
        println!("{}", i);
    }

    // loop  array
    println!("\n");
    println!("=============");
    println!("LOOP OVER AN ARRAY");
    println!("=============");

    let scores = [90, 45, 43, 34, 23];
    for score in scores {
        println!("score is: {}", score);
    }
}

OWNERSHIPS


fn main() {
    let s1 = String::from("hello"); // crates a heap allocated growable string differnt from &str
    // let s2 = s1; // value moved soo cant be accessed soo create a colne isntead
    //
    let s2 = s1.clone(); // duplicates the heap data

    println!("{}", s1);
    println!("{}", s2);
}


REFERENCES
fn main() {
    let s1 = String::from("hello "); //owned string, created in main
    let len = calculate_length(&s1);

    // use & to avoid moving?? if you just need borrow for jsut a while
    
    println!("The length of '{}' is {}", s1, len)
}

fn calculate_length(s: &String) -> usize {
    s.len()
}


fn main() {
    let mut s = String::from("hello");
    // let r1 = &mut s;
    // let r2 = &mut s; // rust stops a data race - this is a mistake
    // println!("{} {}", r1, r2);

    add_exclamation(&mut s);
    println!("{}!", s)
}

fn add_exclamation(text: &mut String) {
    text.push_str("!"); // jsut a teporary exclusive write access
}






STRUCTS
use std::fmt::format;

#[derive(Debug)] // auto generate bedug printing support

// similar to other programming languages yo can create a classa nd create objects and attach the methods
struct User {
    // data grouped under one type and nam fields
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

    println!("{:?}", user1); // debug format needed since rust doent print {} by default

    println!(
        "{} is {} years old and their account is {}",
        user1.username,
        user1.age,
        if user1.active { "ACTIVE" } else { "NOT-ACTIVE" }
    ); // debug format needed since rust doent print {} by default

    println!("{}", user1.describe()); // no need to pass the self helps
}

//attach a method to a struct using impl

impl User {
    fn describe(self) -> String {
        format!("{} (active: {})", self.username, self.active)
    }
}


ENUMS

use std::f64::consts::PI;

enum TrafficLights {
    //an enum exaclty one of these variants at a time
    Red, // variants without any data
    Yellow,
    Green,
}

// enums with variants
#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Trapezoid(f64, f64, f64),
}

fn area(shape: &Shape) -> f64 {
    // a single function can handle noth instaces
    match shape {
        Shape::Circle(radius) => PI * radius * radius,
        Shape::Rectangle(width, height) => width * height,
        _ => 0.0,
    }
}

fn main() {
    let light = TrafficLights::Red; // create a single variable only having the above values

    let c = Shape::Circle(3.4);
    let r = Shape::Rectangle(34.5, 45.3);
    let t = Shape::Trapezoid(1.0, 1.2, 1.3);

    println!("circle area: {}", area(&c));
    println!("rectable area: {}", area(&r));
    println!("trapezoid area: {}", area(&t));

    println!("{:?}", c);

    match light {
        // match compares the value against each avable pattern until what matched is found
        TrafficLights::Red => println!("Stop"), // True
        TrafficLights::Yellow => println!("Slow Down"), // False
        TrafficLights::Green => println!("Go"), // False -- if we dont account the last optio  if we arenot checking for that condiiton we will ge tan error if the light accidentaly eocmes green soo you have do define all the condions tobe met the compiler wount let you foget soo no forget
    };
}




OPTIONS, RESULTS AND ERROR HANDLING

fn divide(a: f64, b: f64) -> Result<f64, String> {
    // here you set two things where one must be the error
    if b == 0.0 {
        Err(String::from("Cannot divice by zero"))
    } else {
        Ok(a / b)
    }
}

fn find_user(id: u32) -> Option<String> {
    // Option<String> has two outcomes either SOme or None
    if id == 1 {
        Some(String::from("Brian")) // if its i1 you are going to ge soemthing in return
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
        // forces you write code for both possibilities
        Some(name) => println!("Found {}", name),
        None => println!("No user found!"),
    }
}

fn main() {
    let mut scores: Vec<i32> = Vec::new(); // this is a growable lsit
    let mut arr: [i32; 3] = [23, 34, 45]; // what we did ealier o create an array but this is fixed.

    (&mut scores).push(89);
    (&mut scores).push(69);

    for score in &scores {
        println!("Score is {}", score);
    }

    println!("first score: {}", scores[0]);

    //
    let owned: String = String::from("hello"); //htis is owned grobale and lives in theheap memory
    let borrowed: &str = "world";// backed right into the program itself

    println!("{}, {}", owned, borrowed);
}


HASHMAPS
use std::collections::HashMap;

fn main() {
    let mut ages: HashMap<String, u32> = HashMap::new();

    (&mut ages).insert(String::from("Brian"), 23);
    (&mut ages).insert(String::from("Saitah"), 34);

    if let Some(age) = ages.get("Brian") {
        println!("Brian is {}", age);
    }
    println!("======================");

    for (name, age) in &ages {
        println!("{} is {}", name, age)
    }
}




fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list {
        if item > largest {
            largest = item
        }
    }
    largest
}

fn main() {
    let numbers = vec![12, 23, 34, 45, 23, 23, 12];
    println!("largest {}", largest(&numbers));
    println!("===============");
    let chars = vec!['a', 's', 'w', 't'];
    println!("largest {}", largest(&chars));
}
