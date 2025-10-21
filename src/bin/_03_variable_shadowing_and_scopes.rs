fn main() {
    println!("===== VARIABLE SHADOWING =====");
    /*
        *First, we initialize x to 0.
        *Then, I'm re-initializing it to be 10. This is a valid program and useful in many ways when we couple it with scopes.
    */
    let x = 0;
    let x = { 10 }; // Shadowed the previous value of x

    println!("The value of x is: {}", x);

    println!("\n\n===== SCOPES =====");
    /*
        *Scope are just block of code where shadowed variables DONT AFFECT the value of the variable outside the scope.
    */

    let x = 4;

    {
        let x = "Shadowing x";
        println!("The value of x inside the scope is: {}", x); // prints "Shadowing x"
    }

    println!("The value of x outside the scope is: {}", x); // prints 4
}