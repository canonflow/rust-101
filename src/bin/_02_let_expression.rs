fn main() {
    let x = {
        let y = 1;
        let z = 2;

        y + z //* Note the lack of semicolon here, which makes this expression return a value
    };

    println!("The value of x is: {}", x);

    // Another example
    let a = { 0 }; // This block evaluates to 0
    println!("The value of a is: {}", a);
}