//! The classic Manim quickstart scene.
//!
//! ```sh
//! cargo run -p rnim --example square_to_circle -- -pql
//! ```
use rnim::prelude::*;

struct SquareToCircle;

impl Construct for SquareToCircle {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        let circle = scene.insert(Circle::new().set_fill(PINK, 0.5));
        let square = scene.insert(Square::new().rotate(PI / 4.0));
        scene.play(Create::new(square))?;
        scene.play(Transform::new(square, circle))?;
        scene.play(square.animate().set_fill(PINK, 0.5))?;
        scene.play(FadeOut::new(square))?;
        scene.wait(1.0)
    }
}

rnim::main!(SquareToCircle);
