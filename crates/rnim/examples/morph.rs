//! Circle to square to star and back: checks that transforms interpolate without popping.
//!
//! ```sh
//! cargo run -p rnim --example morph -- -pql
//! ```
use rnim::prelude::*;

struct Morph;

impl Construct for Morph {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        let circle = scene.add(Circle::new().set_color(BLUE).set_fill(BLUE, 0.4));
        let square = scene.insert(Square::new().set_color(GREEN).set_fill(GREEN, 0.4));
        let star = scene.insert(
            Star::new(5)?
                .set_color(YELLOW)
                .set_fill(YELLOW, 0.4)
                .scale(1.4),
        );
        scene.play(Transform::new(circle, square))?;
        scene.play(Transform::new(circle, star))?;
        scene.play(Indicate::new(circle))?;
        let back = scene.insert(Circle::new().set_color(BLUE).set_fill(BLUE, 0.4));
        scene.play(ClockwiseTransform::new(circle, back))?;
        scene.play_with(|s| Circumscribe::new(s, circle))?;
        scene.wait(0.5)
    }
}

rnim::main!(Morph);
