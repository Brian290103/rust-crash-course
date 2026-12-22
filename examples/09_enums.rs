// Topic: Enums - variants, data-carrying variants, match

use std::f64::consts::PI;

enum TrafficLights {
    // an enum is exactly one of these variants at a time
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
    // a single function handles both instances
    match shape {
        Shape::Circle(radius) => PI * radius * radius,
        Shape::Rectangle(width, height) => width * height,
        _ => 0.0,
    }
}

fn main() {
    let light = TrafficLights::Red; // single variable with only the above values

    let c = Shape::Circle(3.4);
    let r = Shape::Rectangle(34.5, 45.3);
    let t = Shape::Trapezoid(1.0, 1.2, 1.3);

    println!("circle area: {}", area(&c));
    println!("rectable area: {}", area(&r));
    println!("trapezoid area: {}", area(&t));

    println!("{:?}", c);

    match light {
        // match compares the value against each available pattern
        TrafficLights::Red => println!("Stop"), // true
        TrafficLights::Yellow => println!("Slow Down"), // false
        TrafficLights::Green => println!("Go"), // must account for all conditions; compiler won't let you forget
    };
}
