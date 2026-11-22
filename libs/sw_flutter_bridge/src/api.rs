#[flutter_rust_bridge::frb(sync)]
pub fn greet3(name: String) -> String {
    format!("Hello, {name}!")
}

pub fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}
