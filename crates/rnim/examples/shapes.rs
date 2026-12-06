//! A square, circle, line, polygon and dot.
use rnim::prelude::*;

struct Shapes;

impl Construct for Shapes {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        scene.add(Circle::new().set_fill(PINK, 0.5).shift(LEFT * 3.0));
        scene.add(Square::new().rotate(PI / 4.0).set_color(BLUE));
        scene.add(Polygon::new(&[ORIGIN, RIGHT, UP]).shift(RIGHT * 3.0 + DOWN));
        scene.add(Line::new(LEFT * 4.0 + DOWN * 3.0, RIGHT * 4.0 + DOWN * 3.0));
        scene.add(Dot::at(UP * 3.0));
        scene.wait(1.0)
    }
}

rnim::main!(Shapes);
