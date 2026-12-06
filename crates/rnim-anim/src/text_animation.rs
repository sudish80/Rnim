//! Text and mathematical writing animations (`manim.animation.writing` subset).
//!
//! Progressive text and equation rendering: [`Write`], [`Typewriter`], [`Unwrite`],
//! and supporting utilities for character/word/line-level animation.

use crate::anim::{Anim, Behavior, Ctx, Options};
use rnim_core::config::Quality;
use rnim_core::error::{Result, RnimError};
use rnim_core::rate_functions::{self, RateFunc};
use rnim_mobject::{MobjectId, MobjectTree};
use rnim_scene::{Animation, Scene};
use rnim_text::{Text, TextOptions};

/// How text is progressively revealed during writing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteMode {
    /// Character by character (default).
    Character,
    /// Word by word (space-delimited).
    Word,
    /// Line by line (newline-delimited).
    Line,
    /// By glyph cluster (grapheme clusters).
    Cluster,
}

/// How the writing progresses through submobjects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteDirection {
    /// Left to right, top to bottom.
    Forward,
    /// Right to left, bottom to top.
    Reverse,
    /// From center outward.
    FromCenter,
    /// Random order.
    Random,
}

/// Options for [`Write`] and related animations.
#[derive(Clone, Debug)]
pub struct WriteOptions {
    /// How to group text for progressive appearance.
    pub mode: WriteMode,
    /// Direction of writing.
    pub direction: WriteDirection,
    /// Delay between groups (chars/words/lines) as fraction of run_time.
    pub group_delay: f64,
    /// Minimum opacity for "hidden" state (0.0 = fully invisible).
    pub min_opacity: f64,
    /// Maximum opacity for "visible" state (1.0 = fully visible).
    pub max_opacity: f64,
    /// Whether to use stroke-based animation (Write) vs opacity (FadeIn-style).
    pub stroke_based: bool,
    /// Whether to reverse the rate function.
    pub reverse: bool,
}

impl Default for WriteOptions {
    fn default() -> Self {
        WriteOptions {
            mode: WriteMode::Character,
            direction: WriteDirection::Forward,
            group_delay: 0.05,
            min_opacity: 0.0,
            max_opacity: 1.0,
            stroke_based: true,
            reverse: false,
        }
    }
}

/// Write animation: progressively reveals submobjects (glyphs, words, lines)
/// to create a writing effect.
pub struct Write;

impl Write {
    /// Create a Write animation with default options.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, WriteOptions::default())
    }

    /// Create a Write animation with custom options.
    pub fn with(mobject: MobjectId, opts: WriteOptions) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 2.0,
                lag_ratio: opts.group_delay,
                introducer: true,
                suspend_mobject_updating: false,
                ..Default::default()
            },
            WriteB {
                mobject,
                opts,
                submobjects: Vec::new(),
                start_time: 0.0,
            },
        )
    }
}

/// Typewriter animation: character-by-character with optional cursor.
pub struct Typewriter;

impl Typewriter {
    /// Typewriter animation with default options.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, WriteOptions {
            mode: WriteMode::Character,
            group_delay: 0.03,
            ..Default::default()
        })
    }

    /// Typewriter with custom options.
    pub fn with(mobject: MobjectId, opts: WriteOptions) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 3.0,
                lag_ratio: opts.group_delay,
                introducer: true,
                suspend_mobject_updating: false,
                ..Default::default()
            },
            WriteB {
                mobject,
                opts,
                submobjects: Vec::new(),
                start_time: 0.0,
            },
        )
    }
}

/// Unwrite: reverse of Write - progressively hides text.
pub struct Unwrite;

impl Unwrite {
    /// Unwrite animation with default options.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, WriteOptions {
            reverse: true,
            ..Default::default()
        })
    }

    /// Unwrite with custom options.
    pub fn with(mobject: MobjectId, opts: WriteOptions) -> Anim {
        let mut opts = opts;
        opts.reverse = true;
        Anim::new(
            mobject,
            Options {
                run_time: 2.0,
                lag_ratio: opts.group_delay,
                remover: true,
                suspend_mobject_updating: false,
                ..Default::default()
            },
            WriteB {
                mobject,
                opts,
                submobjects: Vec::new(),
                start_time: 0.0,
            },
        )
    }
}

/// Write animation behavior.
struct WriteB {
    mobject: MobjectId,
    opts: WriteOptions,
    submobjects: Vec<MobjectId>,
    start_time: f64,
}

impl WriteB {
    /// Collect submobjects based on write mode.
    fn collect_submobjects(&self, tree: &MobjectTree, mobject: MobjectId) -> Vec<MobjectId> {
        let family = tree.family(mobject);
        if family.len() <= 1 {
            return family;
        }

        let mode = self.opts.mode;
        let mut result = Vec::new();

        // The root mobject's children are the glyphs (for Text) or parts
        for child in tree.children(mobject) {
            self.collect_by_mode(tree, *child, mode, &mut result);
        }
        result
    }

    fn collect_by_mode(&self, tree: &MobjectTree, id: MobjectId, mode: WriteMode, out: &mut Vec<MobjectId>) {
        let children = tree.children(id);
        if children.is_empty() {
            out.push(id);
            return;
        }

        match mode {
            WriteMode::Character | WriteMode::Cluster => {
                // Each child is a glyph/character
                for child in children {
                    out.push(*child);
                }
            }
            WriteMode::Word => {
                // Group by words (children separated by spaces)
                self.collect_words(tree, children, out);
            }
            WriteMode::Line => {
                // Group by lines (children separated by newlines)
                self.collect_lines(tree, children, out);
            }
        }
    }

    fn collect_words(&self, tree: &MobjectTree, children: &[MobjectId], out: &mut Vec<MobjectId>) {
        // For Text, words are typically separate submobjects
        // We'll treat consecutive non-space glyphs as words
        // This is a simplification - proper word detection would need layout info
        let mut current_word = Vec::new();
        for child in children {
            // In practice, Text creates one submobject per glyph
            // Words would need to be pre-grouped during Text construction
            current_word.push(child);
            // For now, treat each as separate - proper implementation needs text layout info
        }
        if !current_word.is_empty() {
            out.extend(current_word);
        }
    }

    fn collect_lines(&self, tree: &MobjectTree, children: &[MobjectId], out: &mut Vec<MobjectId>) {
        // Similar to words, but grouping by lines
        // For now, just add all
        out.extend(children.iter().copied());
    }

    /// Get the ordered list of submobjects to animate.
    fn get_ordered_submobjects(&self, tree: &MobjectTree) -> Vec<MobjectId> {
        let mut subs = self.collect_submobjects(tree, self.mobject);

        match self.opts.direction {
            WriteDirection::Forward => {}
            WriteDirection::Reverse => subs.reverse(),
            WriteDirection::FromCenter => {
                let len = subs.len();
                let mid = len / 2;
                let mut reordered = Vec::with_capacity(len);
                reordered.push(subs[mid]);
                for i in 1..=(len - 1) / 2 {
                    if mid >= i { reordered.push(subs[mid - i]); }
                    if mid + i < len { reordered.push(subs[mid + i]); }
                }
                subs = reordered;
            }
            WriteDirection::Random => {
                use rand::seq::SliceRandom;
                let mut rng = rand::thread_rng();
                subs.shuffle(&mut rng);
            }
        }
        subs
    }
}

impl Behavior for WriteB {
    fn class(&self) -> &'static str {
        "Write"
    }

    fn describe(&self) -> Option<String> {
        Some(format!("{:?}|{:?}", self.opts.mode, self.opts.direction))
    }

    fn validate(&self, tree: &MobjectTree, m: MobjectId) -> Result<()> {
        if !tree.node(m).kind.is_vectorized() {
            return Err(RnimError::InvalidArgument(
                "Write only works on vectorized mobjects (Text, MathTex, etc.)".into(),
            ));
        }
        Ok(())
    }

    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, _opts: &Options) -> Result<()> {
        self.submobjects = self.get_ordered_submobjects(&scene.tree);
        self.start_time = scene.time();

        // Initialize all submobjects to min_opacity
        for &sub in &self.submobjects {
            scene.tree.set_opacity(sub, self.opts.min_opacity, true);
        }

        // The main mobject should be visible (introducer)
        scene.tree.set_opacity(mobject, 1.0, false);

        Ok(())
    }

    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        // Animate the main mobject + all submobjects
        let mut v = vec![ctx.mobject];
        v.extend(self.submobjects.iter().copied());
        v
    }

    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let alpha = if self.opts.reverse { 1.0 - alpha } else { alpha };
        let rate = ctx.opts.rate_func.call(alpha);

        let n = self.submobjects.len();
        if n == 0 {
            return Ok(());
        }

        // Calculate how many submobjects should be visible
        // Use the rate function to control overall progress
        let progress = rate;

        // Each submobject gets revealed based on its index
        // The lag_ratio in Options controls the overlap between submobjects
        let lag = ctx.opts.lag_ratio;
        let full_cycle = 1.0 + (self.submobjects.len() as f64 - 1.0) * lag;

        for (i, &sub) in self.submobjects.iter().enumerate() {
            let sub_start = i as f64 * lag / full_cycle;
            let sub_end = sub_start + 1.0 / full_cycle;
            let sub_progress = ((progress - sub_start) / (sub_end - sub_start)).clamp(0.0, 1.0);

            let opacity = self.opts.min_opacity
                + (self.opts.max_opacity - self.opts.min_opacity) * sub_progress;

            scene.tree.set_opacity(sub, opacity, true);
        }

        Ok(())
    }

    fn extra_ids(&self) -> Vec<MobjectId> {
        self.submobjects.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnim_core::config::Quality;
    use rnim_mobject::prelude::*;
    use rnim_scene::Scene;
    use rnim_text::prelude::*;

    #[test]
    fn write_animation_creates_valid_anim() {
        let m = Text::new("Hello", &TextOptions::default());
        let scene_config = RenderConfig::from_quality(Quality::Low);
        let mut scene = Scene::new(scene_config);
        let id = scene.add(m);
        let anim = Write::new(id);
        let rt = Animation::run_time(&anim);
        assert_eq!(rt, 2.0);
    }

    #[test]
    fn typewriter_animation() {
        let m = Text::new("Hello", &TextOptions::default());
        let scene_config = RenderConfig::from_quality(Quality::Low);
        let mut scene = Scene::new(scene_config);
        let id = scene.add(m);
        let anim = Typewriter::new(id);
        let rt = Animation::run_time(&anim);
        assert_eq!(rt, 3.0);
    }

    #[test]
    fn unwrite_animation() {
        let m = Text::new("Hello", &TextOptions::default());
        let scene_config = RenderConfig::from_quality(Quality::Low);
        let mut scene = Scene::new(scene_config);
        let id = scene.add(m);
        let anim = Unwrite::new(id);
        assert!(anim.options().remover);
    }
}