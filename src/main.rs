fn main() {
    // TODO: 01 - Define Variables
    println!("===== DEFINE VARIABLES =====");
    // *Add underscore to the beginning of variable names to avoid "unused variable" warnings
    let _my_name = "Nathan"; // Rust infers type to be String
    let _age = 19; // Rust infers type to be i32 (signed 32-bit integer)
    
    let coins: u32 = 4; // Explicit type, usigned 32-bit integer
    foobar(coins); 

    // TODO: 02 - More Primitive Types (f32, f64, char, bool)
    let _temperature: f32 = 6.34;
    let _circumference: f64 = 19.99;
    let _grade: char = 'A';
    let _pass: bool = true;

    // TODO: 03 - Compound Types (tuples, arrays)
    println!("\n\n===== COMPOUND TYPES=====");
    let tuple_pair = ('A', 65);

    println!("First element: {}", tuple_pair.0); // Access first element of the tuple
    println!("Second element: {}", tuple_pair.1); // Access second element of the tuple

    //* Destructing a tuple
    let (letter, number) = tuple_pair;
    println!("Destructured - Letter: {}, Number: {}", letter, number);

    let array_of_numbers = [1, 2, 3, 4, 5];
    println!("Length of array: {}", array_of_numbers.len());

    //* Quick way to initialize an array with the same value
    let array_of_zeros = [0; 3];
    for i in array_of_zeros {
        println!("{i}")
    }
}

fn foobar(num: u32) {
    println!("The number is: {}", num);
}
