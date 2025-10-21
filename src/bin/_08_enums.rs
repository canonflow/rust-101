/*
    * Enums in Rust are like sealed class in Kotlin. They are certain types that we can define in an enclosure.
    * The following example is coupled with Generics.
    * Option is also defined in the Standard Library.

    enum Option<T> {
        None,
        Some(T)
        }

    impl Option<T> {
        unwrap() -> T {
            match self {
            Self::None -> panic!("unwrap called on an Option None"),
            Self::Some -> T,
            }
        }
    }

    * The most popular enum Rust provides us with is Result.
    enum Result<T, E> {
        Ok(T),
        Err(E)
    } 

    * If we have a function that returns a result, we can safely handle it.
    fn main() {
        { 
            let result = do_something(); // returns result

            match result {
                Ok(data) => proceed(data),
                Err(error) => panic!("There has been an error!"),
            }

            // continue program execution
        }
    }

    * The reason I have used this code within a scope block is if we wish to propagate the error up somewhere, we could replace the code with:
    fn main() {
        { 
            let result = do_something(); // returns result

            match result {
                Ok(data) => proceed(data),
                Err(error) => return error,
            }

            // continue program execution
        }
    }

    * There is a shorthand to do this operation:
    fn main() {
        { 
            let data = do_something()?; // returns result

            // work with data directly
        }
    }
    * Now if result returns an Ok(data), then the question mark will return the data object to us.
*/

fn main() {}