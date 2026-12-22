// Topic: Generics - largest function

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list {
        if item > largest {
            largest = item;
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
