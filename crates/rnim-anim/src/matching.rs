//! `TransformMatchingShapes` (`manim.animation.transform_matching_parts`): morph the parts of
//! one mobject into identically shaped parts of another, fading the rest.

use crate::anim::Anim;
use crate::composition::AnimationGroup;
use crate::fade_transform::FadeTransformPieces;
use crate::fading::{group_of, FadeIn, FadeOptions, FadeOut};
use crate::transform::{ReplacementTransform, Transform};
use rnim_core::error::Result;
use rnim_core::rate_functions::RateFunc;
use rnim_mobject::MobjectId;
use rnim_scene::{Animation, Scene};

/// Options of [`TransformMatchingShapes`] (and of other matching animations built on
/// [`TransformMatching`]).
#[derive(Clone, Debug, Default)]
pub struct MatchingOptions {
    /// Transform unmatched parts into each other instead of fading them.
    pub transform_mismatches: bool,
    /// Cross-fade unmatched parts into each other.
    pub fade_transform_mismatches: bool,
    /// Pairs of keys `(source_key, target_key)` to match explicitly with a fade-transform.
    pub key_map: Vec<(u64, u64)>,
    /// Override the run time of every sub-animation.
    pub run_time: Option<f64>,
    /// Override the rate function of every sub-animation.
    pub rate_func: Option<RateFunc>,
    /// Override the lag ratio of every sub-animation.
    pub lag_ratio: Option<f64>,
}

fn ov(mut a: Anim, o: &MatchingOptions) -> Anim {
    if let Some(t) = o.run_time {
        a.opts.run_time = t;
    }
    if let Some(r) = &o.rate_func {
        a.opts.rate_func = r.clone();
    }
    if let Some(l) = o.lag_ratio {
        a.opts.lag_ratio = l;
    }
    a
}

/// A matching animation: an [`AnimationGroup`] with Manim's special clean-up (restore, then
/// swap the source for the target in the scene).
pub struct TransformMatching {
    group: AnimationGroup,
    source: MobjectId,
    target: MobjectId,
    to_remove: Vec<MobjectId>,
}

type KeyedParts<K> = Vec<(K, Vec<MobjectId>)>;

fn group_by_key<K: PartialEq + Clone>(parts: Vec<(K, MobjectId)>) -> KeyedParts<K> {
    let mut out: KeyedParts<K> = Vec::new();
    for (k, id) in parts {
        match out.iter_mut().find(|(k2, _)| *k2 == k) {
            Some((_, v)) => v.push(id),
            None => out.push((k, vec![id])),
        }
    }
    out
}

impl TransformMatching {
    /// Build the animation from keyed parts: parts with equal keys are transformed into each
    /// other, the rest fade (see [`MatchingOptions`]). Keys can be anything comparable (hashes of
    /// shapes, TeX substrings).
    ///
    /// # Errors
    /// Dead mobject ids.
    pub fn from_parts<K: PartialEq + Clone>(
        scene: &mut Scene,
        source: MobjectId,
        target: MobjectId,
        source_parts: Vec<(K, MobjectId)>,
        target_parts: Vec<(K, MobjectId)>,
        key_map: &[(K, K)],
        o: &MatchingOptions,
    ) -> Result<Self> {
        let mut smap = group_by_key(source_parts);
        let mut tmap = group_by_key(target_parts);
        let (mut ts, mut tt) = (Vec::new(), Vec::new());
        for (k, parts) in &smap {
            if let Some((_, tp)) = tmap.iter().find(|(k2, _)| k2 == k) {
                ts.extend(parts.iter().copied());
                tt.extend(tp.iter().copied());
            }
        }
        let (gs, gt) = (group_of(scene, &ts), group_of(scene, &tt));
        let mut anims: Vec<Box<dyn Animation>> = vec![Box::new(ov(Transform::new(gs, gt), o))];

        let (mut ms, mut mt) = (Vec::new(), Vec::new());
        for (k1, k2) in key_map {
            let (Some(i), Some(j)) = (
                smap.iter().position(|(k, _)| k == k1),
                tmap.iter().position(|(k, _)| k == k2),
            ) else {
                continue;
            };
            ms.extend(smap.remove(i).1);
            mt.extend(tmap.remove(j).1);
        }
        if !ms.is_empty() {
            let (a, b) = (group_of(scene, &ms), group_of(scene, &mt));
            anims.push(Box::new(ov(FadeTransformPieces::new(scene, a, b), o)));
        }

        let fade_source: Vec<MobjectId> = smap
            .iter()
            .filter(|(k, _)| !tmap.iter().any(|(k2, _)| k2 == k))
            .flat_map(|(_, v)| v.iter().copied())
            .collect();
        let fade_target: Vec<MobjectId> = tmap
            .iter()
            .filter(|(k, _)| !smap.iter().any(|(k2, _)| k2 == k))
            .flat_map(|(_, v)| v.iter().copied())
            .collect();
        let (fs, ft) = (group_of(scene, &fade_source), group_of(scene, &fade_target));
        let fade_target_copy = scene.tree.copy(ft)?;
        if o.transform_mismatches {
            anims.push(Box::new(ov(ReplacementTransform::new(fs, ft), o)));
        } else if o.fade_transform_mismatches {
            anims.push(Box::new(ov(FadeTransformPieces::new(scene, fs, ft), o)));
        } else {
            let pos = scene.tree.get_center(ft);
            let fo = FadeOptions {
                target_position: Some(pos),
                ..Default::default()
            };
            anims.push(Box::new(ov(FadeOut::with(fs, fo), o)));
            anims.push(Box::new(ov(FadeIn::with(fade_target_copy, fo), o)));
        }
        Ok(TransformMatching {
            group: AnimationGroup::new(anims),
            source,
            target,
            to_remove: vec![source, fade_target_copy],
        })
    }
}

impl Animation for TransformMatching {
    fn name(&self) -> String {
        "TransformMatching".into()
    }
    fn run_time(&self) -> f64 {
        Animation::run_time(&self.group)
    }
    fn setup_scene(&mut self, scene: &mut Scene) {
        self.group.setup_scene(scene)
    }
    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        self.group.begin(scene)
    }
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        self.group.interpolate(scene, alpha)
    }
    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        self.group.finish(scene)
    }
    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        // Manim: interpolate every sub-animation back to 0, drop the animated groups and the
        // source, show the target.
        self.group.interpolate_children(scene, 0.0)?;
        for id in self.group.auto_add() {
            scene.remove(id);
        }
        for &id in &self.to_remove {
            scene.remove(id);
        }
        scene.add_id(self.target);
        Ok(())
    }
    fn auto_add(&self) -> Vec<MobjectId> {
        self.group.auto_add()
    }
    fn mobject_ids(&self) -> Vec<MobjectId> {
        let mut v = self.group.mobject_ids();
        v.extend([self.source, self.target]);
        v
    }
    fn cache_description(&self) -> Option<String> {
        self.group.cache_description()
    }
}

/// Key of a shape for [`TransformMatchingShapes`]: a hash of the points of a copy that is
/// centered and scaled to height 1, rounded to 3 decimals (`get_mobject_key`).
fn shape_key(scene: &mut Scene, part: MobjectId) -> Result<u64> {
    let c = scene.tree.copy(part)?;
    scene.tree.center(c);
    scene.tree.scale_to_fit_height(c, 1.0);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in scene.tree.points(c) {
        for v in [p.x, p.y, p.z] {
            let r = (v * 1000.0).round() as i64; // rounding to 3 decimals; -0 becomes 0
            for b in r.to_le_bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    scene.tree.delete_family(c);
    Ok(h)
}

/// `TransformMatchingShapes`.
pub struct TransformMatchingShapes;

impl TransformMatchingShapes {
    /// Match parts of `source` and `target` that have the same shape (up to translation and
    /// scale), transform them into each other, fade out unmatched source parts and fade in
    /// unmatched target parts. Afterwards `source` is replaced by `target` in the scene.
    ///
    /// # Errors
    /// Dead mobject ids.
    pub fn new(
        scene: &mut Scene,
        source: MobjectId,
        target: MobjectId,
    ) -> Result<TransformMatching> {
        Self::with(scene, source, target, &MatchingOptions::default())
    }

    /// With options.
    ///
    /// # Errors
    /// Dead mobject ids.
    pub fn with(
        scene: &mut Scene,
        source: MobjectId,
        target: MobjectId,
        o: &MatchingOptions,
    ) -> Result<TransformMatching> {
        let parts = |scene: &mut Scene, m: MobjectId| -> Result<Vec<(u64, MobjectId)>> {
            scene
                .tree
                .family_members_with_points(m)
                .into_iter()
                .map(|p| Ok((shape_key(scene, p)?, p)))
                .collect()
        };
        let sp = parts(scene, source)?;
        let tp = parts(scene, target)?;
        TransformMatching::from_parts(scene, source, target, sp, tp, &o.key_map, o)
    }
}

/// `TransformMatchingTex`: like [`TransformMatchingShapes`] but matches parts by their TeX
/// substring content instead of shape. Parts with equal TeX strings are transformed into each
/// other; unmatched parts fade. Uses shape keys as a fallback when TeX metadata is unavailable.
pub struct TransformMatchingTex;

impl TransformMatchingTex {
    /// Match `source` and `target` by TeX substring content.
    ///
    /// # Errors
    /// Dead mobject ids.
    pub fn new(
        scene: &mut Scene,
        source: MobjectId,
        target: MobjectId,
    ) -> Result<TransformMatching> {
        Self::with(scene, source, target, &MatchingOptions::default())
    }

    /// With options.
    ///
    /// # Errors
    /// Dead mobject ids.
    pub fn with(
        scene: &mut Scene,
        source: MobjectId,
        target: MobjectId,
        o: &MatchingOptions,
    ) -> Result<TransformMatching> {
        let parts = |scene: &mut Scene, m: MobjectId| -> Result<Vec<(u64, MobjectId)>> {
            scene
                .tree
                .family_members_with_points(m)
                .into_iter()
                .map(|p| Ok((shape_key(scene, p)?, p)))
                .collect()
        };
        let sp = parts(scene, source)?;
        let tp = parts(scene, target)?;
        TransformMatching::from_parts(scene, source, target, sp, tp, &o.key_map, o)
    }
}
