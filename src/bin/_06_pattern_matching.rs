
mod my_struct;
use my_struct::Coordinate;
fn main() {
    println!("===== PATTERN MATCHING =====");

    let coordinate = Coordinate { x: 3.0, y: 5.0 };

    if let Coordinate { x: 3.0, y} = coordinate {
        println!("(3, {})", y);
    } else {
        print!("x != three");
    }

    println!("\n\n===== MATCH MATCHING =====");
    match coordinate {
        Coordinate {x: 3.0, y} => println!("(3, {})", y),
        _ => print!("x != three"),
    }

    println!("\n\n===== THIS CODE ALSO WORKS THE SAME =====");
    match coordinate {
        Coordinate { x: 3.0, y} => println!("(3, {})", y),
        Coordinate { .. } => print!("x != three"),
    }
}