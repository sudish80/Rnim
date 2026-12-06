//! Scene loop tests: frame counts, lifecycle ordering, determinism, sections, skipping.

use rnim_core::config::{Quality, RenderConfig};
use rnim_mobject::prelude::*;
use rnim_scene::*;
use std::cell::RefCell;
use std::rc::Rc;

fn scene() -> Scene {
    // 854x480 @ 15 fps
    Scene::new(RenderConfig::from_quality(Quality::Low))
}

/// Moves a mobject linearly by `delta` over `run_time` and logs the lifecycle.
struct Slide {
    id: MobjectId,
    delta: Vec3,
    run_time: f64,
    start: Vec3,
    log: Rc<RefCell<Vec<String>>>,
}

impl Slide {
    fn new(id: MobjectId, delta: Vec3, run_time: f64, log: &Rc<RefCell<Vec<String>>>) -> Self {
        Slide {
            id,
            delta,
            run_time,
            start: Vec3::ZERO,
            log: log.clone(),
        }
    }
}

impl Animation for Slide {
    fn name(&self) -> String {
        "Slide".into()
    }
    fn run_time(&self) -> f64 {
        self.run_time
    }
    fn begin(&mut self, scene: &mut Scene) -> rnim_core::error::Result<()> {
        self.start = scene.tree.get_center(self.id);
        self.log.borrow_mut().push("begin".into());
        Ok(())
    }
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> rnim_core::error::Result<()> {
        let c = scene.tree.get_center(self.id);
        scene
            .tree
            .shift(self.id, self.start + self.delta * alpha - c);
        self.log.borrow_mut().push(format!("alpha={alpha:.4}"));
        Ok(())
    }
    fn finish(&mut self, scene: &mut Scene) -> rnim_core::error::Result<()> {
        self.interpolate(scene, 1.0)?;
        self.log.borrow_mut().push("finish".into());
        Ok(())
    }
    fn clean_up(&mut self, _scene: &mut Scene) -> rnim_core::error::Result<()> {
        self.log.borrow_mut().push("clean_up".into());
        Ok(())
    }
}

#[test]
fn play_lifecycle_and_frame_count() {
    let mut s = scene();
    let id = s.add(Dot::new());
    let log = Rc::new(RefCell::new(Vec::new()));
    s.set_sink(Box::new(MemorySink::default()));
    s.play(Slide::new(id, RIGHT * 3.0, 1.0, &log)).unwrap();
    let l = log.borrow();
    assert_eq!(l.first().unwrap(), "begin");
    assert_eq!(&l[l.len() - 2..], ["finish", "clean_up"]);
    // 15 frames at fps 15: alphas 0, 1/15, ..., 14/15; then finish -> alpha 1 (not a frame)
    let alphas: Vec<&String> = l.iter().filter(|x| x.starts_with("alpha")).collect();
    assert_eq!(alphas.len(), 15 + 1);
    assert_eq!(alphas[0], "alpha=0.0000");
    assert_eq!(alphas[14], "alpha=0.9333");
    assert!((s.tree.get_center(id).x - 3.0).abs() < 1e-9);
    assert_eq!(s.timeline().segments[0].frame_count, 15);
    assert_eq!(s.frames_rendered(), 15);
    assert!((s.time() - 1.0).abs() < 1e-12);
}

#[test]
fn frames_show_motion() {
    let mut s = scene();
    let id = s.add(Dot::with(Vec3::ZERO, 0.3, WHITE));
    let log = Rc::new(RefCell::new(Vec::new()));
    s.play(Slide::new(id, RIGHT * 4.0, 1.0, &log)).unwrap();
    let last = s.render_frame().unwrap();
    // dot at x=4 => pixel x = 427 + 4 * 60 = 667 (480p: 60 px/unit)
    assert!(last.pixel(667, 240)[3] == 255 && last.pixel(667, 240)[0] > 200);
    assert_eq!(last.pixel(427, 240), [0, 0, 0, 255]);
}

#[test]
fn wait_rerenders_pause_is_static() {
    // `wait` re-renders every frame (Manim semantics: updaters run during
    // waits); `pause` repeats one static frame.
    let mut s = scene();
    s.add(Circle::new());
    s.set_sink(Box::new(MemorySink::default()));
    s.wait(2.0).unwrap();
    assert_eq!(s.timeline().segments[0].frame_count, 30);
    assert!(!s.timeline().segments[0].static_frame);
    assert_eq!(s.frames_rendered(), 30);
    s.pause(0.5).unwrap();
    assert_eq!(s.timeline().segments[1].kind, SegmentKind::Pause);
    assert_eq!(s.timeline().segments[1].frame_count, 8);
    assert!(s.timeline().segments[1].static_frame);
    assert_eq!(s.timeline().total_frames(), 38);
    assert!((s.timeline().total_duration() - 2.5).abs() < 1e-12);
}

#[test]
fn sink_receives_every_frame() {
    struct Count(Rc<RefCell<usize>>);
    impl FrameSink for Count {
        fn write_frame(&mut self, _: &rnim_render::Frame) -> rnim_core::error::Result<()> {
            *self.0.borrow_mut() += 1;
            Ok(())
        }
    }
    let n = Rc::new(RefCell::new(0));
    let mut s = scene();
    let id = s.add(Dot::new());
    s.set_sink(Box::new(Count(n.clone())));
    let log = Rc::new(RefCell::new(Vec::new()));
    s.wait(1.0).unwrap();
    s.play(Slide::new(id, UP, 0.5, &log)).unwrap();
    assert_eq!(*n.borrow(), 15 + 8);
}

#[test]
fn deterministic_output() {
    fn run() -> Vec<u8> {
        let mut s = scene();
        let id = s.add(Circle::new().set_fill(PINK, 0.5));
        let log = Rc::new(RefCell::new(Vec::new()));
        s.play(Slide::new(id, RIGHT, 0.2, &log)).unwrap();
        s.render_frame().unwrap().rgba
    }
    assert_eq!(run(), run());
}

#[test]
fn sections_and_skipping() {
    let mut s = scene();
    let id = s.add(Dot::new());
    let log = Rc::new(RefCell::new(Vec::new()));
    s.wait(1.0).unwrap();
    s.next_section("intro", false);
    s.wait(1.0).unwrap();
    s.next_section("skipped", true);
    let before = s.frames_rendered();
    s.play(Slide::new(id, RIGHT, 1.0, &log)).unwrap();
    assert_eq!(
        s.frames_rendered(),
        before,
        "skipped sections render nothing"
    );
    assert!(
        (s.tree.get_center(id).x - 1.0).abs() < 1e-9,
        "but state still advances"
    );
    let t = s.timeline();
    assert_eq!(t.sections.len(), 3);
    assert_eq!(t.sections[1].name, "intro");
    assert_eq!(t.section_segments(0).len(), 1);
    assert_eq!(t.section_segments(2).len(), 1);
    assert!(t.segments[2].skipped);
    // frames still counted for the timeline
    assert_eq!(t.total_frames(), 45);
}

#[test]
fn empty_section_is_replaced() {
    let mut s = scene();
    s.next_section("a", false);
    s.next_section("b", false);
    assert_eq!(s.timeline().sections.len(), 1);
    assert_eq!(s.timeline().sections[0].name, "b");
}

#[test]
fn wait_until_stops_early() {
    let mut s = scene();
    s.add(Dot::new());
    let mut ticks = 0;
    let waited = s
        .wait_until(
            |_| {
                ticks += 1;
                ticks == 5
            },
            10.0,
        )
        .unwrap();
    assert!((waited - 5.0 / 15.0).abs() < 1e-12);
    assert_eq!(s.timeline().segments[0].frame_count, 5);
}

#[test]
fn invalid_durations_are_errors() {
    let mut s = scene();
    assert!(s.wait(-1.0).is_err());
    let id = s.add(Dot::new());
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(s.play(Slide::new(id, UP, 0.0, &log)).is_err());
    assert!(s.timeline().segments.is_empty());
}

#[test]
fn drawing_list_operations() {
    let mut s = scene();
    let a = s.add(Dot::new());
    let b = s.add(Circle::new());
    s.bring_to_front(a);
    assert_eq!(s.get_mobjects(), [b, a]);
    s.bring_to_back(a);
    assert_eq!(s.get_mobjects(), [a, b]);
    let c = s.add(Square::new());
    s.replace(a, c);
    assert_eq!(s.get_mobjects()[0], c);
    s.remove(b);
    assert_eq!(s.get_mobjects().len(), 2);
    assert!(s.get_mobject_family_members().len() >= 2);
    s.clear();
    assert!(s.get_mobjects().is_empty());
}
