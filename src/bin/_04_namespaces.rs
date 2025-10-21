use std::cmp::min;

//* If u want to bring every function inside std::cmp into scope, use std::cmp::*

fn main() {
    // let least  = std::cmp::min(3, 8);
    let least = min(3, 8);
    println!("The least number is: {}", least);
}