//! Timeline bookkeeping: segments (animations, waits, pauses), sections and frame math.

/// Times of the frames of a segment, like Manim's `np.arange(0, run_time, 1 / fps)`:
/// `ceil(run_time * fps)` entries at `i / fps`.
///
/// ```
/// use rnim_scene::time_progression;
/// assert_eq!(time_progression(1.0, 15).len(), 15);
/// assert_eq!(time_progression(0.5, 15).len(), 8);
/// assert_eq!(time_progression(1.7, 15).len(), 26);
/// ```
pub fn time_progression(run_time: f64, fps: u32) -> Vec<f64> {
    let step = 1.0 / fps as f64;
    let n = (run_time / step).ceil().max(0.0) as usize;
    (0..n).map(|i| i as f64 * step).collect()
}

/// What a timeline segment represents.
#[derive(Clone, Debug, PartialEq)]
pub enum SegmentKind {
    /// An animation (`Scene.play`), with its name.
    Play(String),
    /// `Scene.wait`.
    Wait,
    /// `Scene.pause`.
    Pause,
}

/// One entry of the timeline.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// Kind.
    pub kind: SegmentKind,
    /// Scene time at which the segment starts, in seconds.
    pub start_time: f64,
    /// Duration in seconds.
    pub run_time: f64,
    /// Number of frames the segment produces.
    pub frame_count: usize,
    /// True when one rendered frame is repeated for the whole segment (static waits).
    pub static_frame: bool,
    /// True when rendering was skipped (`skip_animations`).
    pub skipped: bool,
    /// True when the sink reported a cache hit and no frames were rendered.
    pub cached: bool,
    /// Content hash used for caching, if any.
    pub hash: Option<String>,
    /// Index into [`Timeline::sections`].
    pub section: usize,
}

/// A named section of the scene (`Scene.next_section`).
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// Section name (`"unnamed"` by default).
    pub name: String,
    /// Skip rendering for animations in this section.
    pub skip_animations: bool,
    /// Index of the first segment of the section.
    pub first_segment: usize,
}

/// Record of everything the scene has played.
#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    /// Frames per second.
    pub fps: u32,
    /// Segments in order.
    pub segments: Vec<Segment>,
    /// Sections in order; there is always at least one.
    pub sections: Vec<Section>,
}

impl Timeline {
    /// Empty timeline with a single default section.
    pub fn new(fps: u32) -> Self {
        Timeline {
            fps,
            segments: Vec::new(),
            sections: vec![Section {
                name: "unnamed".into(),
                skip_animations: false,
                first_segment: 0,
            }],
        }
    }

    /// Total duration in seconds.
    pub fn total_duration(&self) -> f64 {
        self.segments.iter().map(|s| s.run_time).sum()
    }

    /// Total number of frames.
    pub fn total_frames(&self) -> usize {
        self.segments.iter().map(|s| s.frame_count).sum()
    }

    /// `(segment index, frame index within the segment)` for a global frame number.
    ///
    /// ```
    /// use rnim_scene::{Scene, Timeline};
    /// use rnim_core::config::{Quality, RenderConfig};
    /// let mut s = Scene::new(RenderConfig::from_quality(Quality::Low)); // 15 fps
    /// s.wait(1.0).unwrap();
    /// s.wait(1.0).unwrap();
    /// assert_eq!(s.timeline().locate_frame(16), Some((1, 1)));
    /// assert_eq!(s.timeline().locate_frame(30), None);
    /// ```
    pub fn locate_frame(&self, frame: usize) -> Option<(usize, usize)> {
        let mut acc = 0;
        for (i, s) in self.segments.iter().enumerate() {
            if frame < acc + s.frame_count {
                return Some((i, frame - acc));
            }
            acc += s.frame_count;
        }
        None
    }

    /// Segments belonging to section `index`.
    pub fn section_segments(&self, index: usize) -> &[Segment] {
        let start = self.sections[index].first_segment;
        let end = self
            .sections
            .get(index + 1)
            .map_or(self.segments.len(), |s| s.first_segment);
        &self.segments[start..end]
    }
}
