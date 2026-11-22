mod frb_generated; /* AUTO INJECTED BY flutter_rust_bridge. This line may not be accurate, and you can change it according to your needs. */
pub fn greet2(name: String) -> String {
    format!("Hello, {name}!")
}

pub fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}

pub mod api;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = rust_add(2, 2);
        assert_eq!(result, 4);
    }
}
