//! Exercise the private coordinate types without exporting a library API.
#[path = "../../src/index.rs"]
mod index;

use index::{Byte, Offset, Point, Scalar};

fn main() {
    let _ = Point {
        scalar: Byte(1),
        units: Scalar(2),
        ..Point::default()
    };
    let _ = Offset::Scalar(Byte(3));
}
