// Topic: HashMaps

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
        println!("{} is {}", name, age);
    }
}
