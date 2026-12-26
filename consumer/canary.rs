//! Fresh-consumer canary: use the public API as a new dependant would.

fn main() {
    assert_eq!(
        kumadori::greet(),
        "Hello from kumadori!",
        "the library must return its greeting"
    );
}
