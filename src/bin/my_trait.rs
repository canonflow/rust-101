struct Number {
    value: isize,
    prime: bool
}

trait Parity {
    fn is_even(&self) -> bool;
}

//* Implement Parity trait for Number struct
impl Parity for Number {
    fn is_even(&self) -> bool { // ← take &self instead of self (prevent taking ownership)
        self.value % 2 == 0
    }
}

//* Implement traits for foreign types as well
// Using our trait for foreign type i32
impl Parity for i32 {
    fn is_even(&self) -> bool {
        *self % 2 == 0 // ← dereference self because it's &i32
    }
}

// Using foriegn trait for our struct
impl std::ops::Neg for Number {
    type Output = Number;
    fn neg(self) -> Self::Output {
        Number {
            value: -self.value,
            prime: self.prime
        }
    }
}

// * WILL NOT COMPILE 
// impl<T> std::ops::Neg for Vec<T> {
//   type Output = isize;

//   fn neg(self) -> Self::Output {
//     -self.len()
//   }
// }

fn main(){
    let number = Number { value: 7, prime: true };
    println!("Is {} even? {}", number.value, number.is_even()); // Is 7 even? false

    let num: i32 = 10;
    println!("Is {} even? {}", num, num.is_even()); // Is 10 even

    let neg_number = -number;
    println!("Negated number is {}", neg_number.value); // Negated number is -7
}