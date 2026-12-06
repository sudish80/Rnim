//! Phase 5 acceptance scene: text, a text-to-shape transform, and a labeled dot.

use rnim::prelude::*;

struct TextScene;

impl Construct for TextScene {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        let title = Text::new("Text engine", &TextOptions { font_size: 64.0, ..Default::default() })
            .set_color(BLUE);
        let t = scene.insert(title);
        let c = scene.insert(Circle::new().set_fill(PINK, 1.0));
        scene.play(Create::new(t))?;
        scene.wait(0.5)?;
        scene.play(Transform::new(t, c))?;
        scene.play(FadeOut::new(c))?;
        let label = LabeledDot::with_label_text("Hi!", &TextOptions::default());
        let l = scene.insert(label);
        scene.play(GrowFromCenter::new(l))?;
        scene.wait(1.0)
    }
}

rnim::main!(TextScene);
