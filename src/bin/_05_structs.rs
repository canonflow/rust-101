mod my_struct;
use my_struct::Coordinate;

fn main() {
    println!("===== STRUCTS =====");
    let somewhere = Coordinate { x: 23.0, y: 45.5 };
    println!("somewhere is at ({}, {})", somewhere.x, somewhere.y); // somewhere is at (23, 45.5)

    println!("\n\n===== SPEADING STRUCTS =====");
    //* Spreading the values of somewhere and updating x to 56.97
    //* Make sure that ..somewhere is at the end
    let elsewhere = Coordinate { x: 56.97, ..somewhere };
    println!("elsewhere is at ({}, {})", elsewhere.x, elsewhere.y); // elsewhere is at (56.97, 45.5)

    println!("\n\n===== DESTRUCTING COORDINATE =====");
    let Coordinate {
    x, y
    } = elsewhere;
    println!("Destructing Elsewhere at ({}, {})", x, y); // Destructing Elsewhere at (56.97, 45.5)

    println!("\n\n===== IMPLEMENT FUNCTION TO STRUCT=====");
    let new_coord = somewhere.add(elsewhere);
    println!("New Coordinate at ({}, {})", new_coord.x, new_coord.y); // New Coordinate at (79.97, 91)
    
}