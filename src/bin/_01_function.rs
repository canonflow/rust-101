fn main() {
    let result = is_divisible(10, 2);
    println!("Is 10 divisible by 2? {}", result);
}

fn is_divisible(num: i32, dividend: i32) -> bool {
    num % dividend == 0
}