//! Text animation demo: demonstrates Write, Typewriter, Unwrite animations.
//! Run: `cargo run --example text_animation_demo -- -pql`

use rnim::prelude::*;
use rnim_core::config::Quality;
use rnim_core::error::Result;
use rnim_text::prelude::*;

fn build(scene: &mut Scene) -> Result<()> {
    // Demo 1: Write animation - character by character
    let text1 = Text::new(
        "Hello, rnim!",
        &TextOptions {
            font_size: 48.0,
            color: YELLOW,
            ..Default::default()
        },
    );
    let text1_id = scene.add(text1);
    scene.play(Write::new(text1_id).run_time(2.0))?;

    // Move text up for next demo
    scene.play(text1_id.animate().shift(UP * 2.0).run_time(0.5))?;

    // Demo 2: Typewriter - faster character appearance
    let text2 = Text::new(
        "Typewriter mode...",
        &TextOptions {
            font_size: 36.0,
            color: GREEN,
            ..Default::default()
        },
    );
    let text2_id = scene.add(text2);
    scene.play(Typewriter::new(text2_id).run_time(2.0))?;

    // Demo 3: Write with word-by-word mode (simulated via lag_ratio)
    let text3 = Text::new(
        "Write word by word",
        &TextOptions {
            font_size: 36.0,
            color: BLUE_C,
            ..Default::default()
        },
    );
    let text3_id = scene.add(text3);
    scene.play(
        Write::with(
            text3_id,
            WriteOptions {
                mode: WriteMode::Word,
                group_delay: 0.15,
                ..Default::default()
            },
        ).run_time(2.0),
    )?;

    // Demo 4: Unwrite - reverse animation
    scene.play(Unwrite::new(text3_id).run_time(1.5))?;

    // Demo 5: Mathematical equation with Write
    let equation = MathTex::new(&[r"\int_{-\infty}^{\infty} e^{-x^2} dx = \sqrt{\pi}"],
        &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq_id = scene.insert(equation);
    scene.play(Write::new(eq_id).run_time(3.0))?;
    scene.play(eq_id.animate().shift(DOWN * 1.5).run_time(0.5))?;

    // Demo 6: Multiple equations with Typewriter
    let eq2 = MathTex::new(&[r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}"],
        &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq2_id = scene.insert(eq2);
    scene.play(Typewriter::new(eq2_id).run_time(2.0))?;

    scene.wait(1.0)?;
    Ok(())
}

struct TextAnimationDemo;

impl Construct for TextAnimationDemo {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        build(scene)
    }
}

rnim::main!(TextAnimationDemo);