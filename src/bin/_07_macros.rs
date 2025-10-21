
/*
    * Macros are a part of meta-programming. Macros can be considered as little programs that other programs can use.
    * All macros end with a bang (!) and can be defined as either of the following:

    - macro_name!()
    - macro_name!{}
    - macro_name![]

    * println! is a macro that uses std::io to write something to the console.
    * Similarly, vec![] defines a vector, which is an array with steroids.

    * panic! is also a macro that terminates a program (actually a Thread if u know about concurrency) with an error message.
    * panic! is one of the only places in out program that can crash.
*/
fn main() {
    let vec1 = vec![1, 2, 3];
    for number in vec1 {
        println!("{}", number);
    }
}