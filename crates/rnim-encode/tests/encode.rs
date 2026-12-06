//! End-to-end encoding tests. They need FFmpeg and are skipped (with a note) when it is absent.

use rnim_anim::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_encode::*;
use rnim_mobject::prelude::*;
use rnim_scene::Scene;
use std::path::{Path, PathBuf};
use std::process::Command;

fn have_ffmpeg() -> bool {
    let ok = find_ffmpeg().is_ok();
    if !ok {
        eprintln!("skipping: FFmpeg not found");
    }
    ok
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rnim-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn layout(dir: &Path, scene: &str) -> OutputLayout {
    OutputLayout {
        media_dir: dir.to_path_buf(),
        module: "t".into(),
        quality_dir: "144p15".into(),
        scene: scene.into(),
    }
}

fn config(dir: &Path, format: OutputFormat, transparent: bool) -> WriterConfig {
    WriterConfig {
        layout: layout(dir, "S"),
        format,
        fps: 15,
        width: 256,
        height: 144,
        transparent,
        caching: true,
        save_sections: false,
        output_name: None,
        encoding_quality: EncodingQuality::High,
    }
}

fn render(
    dir: &Path,
    format: OutputFormat,
    transparent: bool,
    shift: f64,
    sections: bool,
) -> (Scene, MovieWriter, Option<PathBuf>) {
    let mut cfg = config(dir, format, transparent);
    cfg.save_sections = sections;
    let mut w = MovieWriter::new(cfg).unwrap();
    let mut cfg = RenderConfig::from_quality(Quality::Low);
    cfg.pixel_width = 256;
    cfg.pixel_height = 144;
    if transparent {
        cfg.background_color = cfg.background_color.opacity(0.0);
    }
    let mut s = Scene::new(cfg);
    let sq = s
        .tree
        .graft(&Square::new().set_fill(BLUE, 0.7).tree, Square::new().root)
        .unwrap();
    s.tree.set_fill(sq, Some(BLUE), Some(0.7), true);
    // Move the writer into the scene via a shared handle.
    let handle = std::rc::Rc::new(std::cell::RefCell::new(Some(w)));
    struct Shared(std::rc::Rc<std::cell::RefCell<Option<MovieWriter>>>);
    impl rnim_scene::FrameSink for Shared {
        fn begin_segment(
            &mut self,
            i: &rnim_scene::SegmentInfo,
        ) -> rnim_core::error::Result<rnim_scene::SegmentAction> {
            self.0.borrow_mut().as_mut().unwrap().begin_segment(i)
        }
        fn write_frame(&mut self, f: &rnim_render::Frame) -> rnim_core::error::Result<()> {
            self.0.borrow_mut().as_mut().unwrap().write_frame(f)
        }
        fn end_segment(&mut self) -> rnim_core::error::Result<()> {
            self.0.borrow_mut().as_mut().unwrap().end_segment()
        }
    }
    s.set_sink(Box::new(Shared(handle.clone())));
    s.play(FadeIn::new(sq).run_time(0.4)).unwrap();
    s.wait(0.5).unwrap();
    s.play(sq.animate().shift(RIGHT * shift).run_time(0.4))
        .unwrap();
    w = handle.borrow_mut().take().unwrap();
    let out = w.finish(s.timeline()).unwrap();
    (s, w, out)
}

fn probe(file: &Path, entry: &str) -> String {
    let o = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-select_streams",
            "v:0",
            "-show_entries",
            &format!("stream={entry}"),
            "-of",
            "csv=p=0",
        ])
        .arg(file)
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

// 0.4 s -> 6 frames, 0.5 s -> 8 frames, 0.4 s -> 6 frames at 15 fps.
const TOTAL_FRAMES: &str = "20";

#[test]
fn mp4_has_exact_frame_count_and_layout() {
    if !have_ffmpeg() {
        return;
    }
    let dir = tmp("mp4");
    let (s, w, out) = render(&dir, OutputFormat::Mp4, false, 1.0, false);
    let out = out.unwrap();
    assert!(out.ends_with("videos/t/144p15/S.mp4"), "{out:?}");
    assert_eq!(probe(&out, "nb_read_frames"), TOTAL_FRAMES);
    assert_eq!(probe(&out, "width,height"), "256,144");
    assert_eq!(s.timeline().total_frames(), 20);
    assert_eq!((w.segments_encoded, w.segments_cached), (3, 0));
    // `wait` renders every frame (updaters advance each frame)
    assert_eq!(s.frames_rendered(), 6 + 8 + 6);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn second_render_hits_the_cache_and_matches() {
    if !have_ffmpeg() {
        return;
    }
    let dir = tmp("cache");
    let (_, w1, out1) = render(&dir, OutputFormat::Mp4, false, 1.0, false);
    let bytes1 = std::fs::read(out1.as_ref().unwrap()).unwrap();
    assert_eq!(w1.segments_cached, 0);
    let (s2, w2, out2) = render(&dir, OutputFormat::Mp4, false, 1.0, false);
    assert_eq!((w2.segments_encoded, w2.segments_cached), (0, 3));
    assert!(s2.timeline().segments.iter().all(|s| s.cached));
    assert_eq!(s2.frames_rendered(), 0, "cache hits render nothing");
    assert_eq!(std::fs::read(out2.unwrap()).unwrap(), bytes1);
    // changing the last animation only invalidates the last segment
    let (_, w3, out3) = render(&dir, OutputFormat::Mp4, false, 2.0, false);
    assert_eq!((w3.segments_encoded, w3.segments_cached), (1, 2));
    assert_eq!(probe(&out3.unwrap(), "nb_read_frames"), TOTAL_FRAMES);
    // flushing removes the partials
    MovieWriter::flush_cache(&layout(&dir, "S")).unwrap();
    assert!(!layout(&dir, "S").partial_dir().exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn gif_webm_mov_png_outputs() {
    if !have_ffmpeg() {
        return;
    }
    let dir = tmp("formats");
    let (_, _, gif) = render(&dir, OutputFormat::Gif, false, 1.0, false);
    let gif = gif.unwrap();
    assert!(gif.extension().unwrap() == "gif");
    assert_eq!(probe(&gif, "nb_read_frames"), TOTAL_FRAMES);

    let (_, _, webm) = render(&dir, OutputFormat::WebM, false, 1.0, false);
    assert_eq!(probe(&webm.unwrap(), "nb_read_frames"), TOTAL_FRAMES);

    let (_, _, mov) = render(&dir, OutputFormat::Mov, true, 1.0, false);
    let mov = mov.unwrap();
    assert_eq!(probe(&mov, "nb_read_frames"), TOTAL_FRAMES);
    assert!(
        probe(&mov, "pix_fmt").starts_with("yuva"),
        "transparent MOV keeps alpha: {}",
        probe(&mov, "pix_fmt")
    );

    let (_, _, png) = render(&dir, OutputFormat::Png, false, 1.0, false);
    let n = std::fs::read_dir(png.unwrap())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "png")
        })
        .count();
    assert_eq!(n, 20);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn sections_write_videos_and_index() {
    if !have_ffmpeg() {
        return;
    }
    let dir = tmp("sections");
    let mut cfg = config(&dir, OutputFormat::Mp4, false);
    cfg.save_sections = true;
    let handle = std::rc::Rc::new(std::cell::RefCell::new(MovieWriter::new(cfg).unwrap()));
    struct Shared(std::rc::Rc<std::cell::RefCell<MovieWriter>>);
    impl rnim_scene::FrameSink for Shared {
        fn begin_segment(
            &mut self,
            i: &rnim_scene::SegmentInfo,
        ) -> rnim_core::error::Result<rnim_scene::SegmentAction> {
            self.0.borrow_mut().begin_segment(i)
        }
        fn write_frame(&mut self, f: &rnim_render::Frame) -> rnim_core::error::Result<()> {
            self.0.borrow_mut().write_frame(f)
        }
        fn end_segment(&mut self) -> rnim_core::error::Result<()> {
            self.0.borrow_mut().end_segment()
        }
    }
    let mut c = RenderConfig::from_quality(Quality::Low);
    c.pixel_width = 256;
    c.pixel_height = 144;
    let mut s = Scene::new(c);
    s.set_sink(Box::new(Shared(handle.clone())));
    let d = s.add(Dot::new());
    s.wait(0.4).unwrap();
    s.next_section("move", false);
    s.play(d.animate().shift(RIGHT).run_time(0.4)).unwrap();
    s.wait(0.4).unwrap();
    handle.borrow_mut().finish(s.timeline()).unwrap();
    let sec = layout(&dir, "S").sections_dir();
    assert!(sec.join("S_0000.mp4").exists() && sec.join("S_0001.mp4").exists());
    assert_eq!(probe(&sec.join("S_0000.mp4"), "nb_read_frames"), "6");
    assert_eq!(probe(&sec.join("S_0001.mp4"), "nb_read_frames"), "12");
    let json = std::fs::read_to_string(sec.join("S.json")).unwrap();
    assert!(
        json.contains("\"name\": \"unnamed\"") && json.contains("\"name\": \"move\""),
        "{json}"
    );
    assert!(json.contains("\"duration\": \"0.800000\""), "{json}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_ffmpeg_gives_install_hint() {
    let err = find_ffmpeg_at(PathBuf::from("/definitely/not/ffmpeg"))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("FFmpeg not found") && err.contains("RNIM_FFMPEG"),
        "{err}"
    );
}

#[test]
fn frame_size_mismatch_is_reported() {
    if !have_ffmpeg() {
        return;
    }
    let dir = tmp("mismatch");
    let mut w = MovieWriter::new(config(&dir, OutputFormat::Mp4, false)).unwrap();
    let info = rnim_scene::SegmentInfo {
        index: 0,
        name: "x".into(),
        run_time: 1.0,
        frame_count: 1,
        static_frame: false,
        hash: None,
    };
    use rnim_scene::FrameSink;
    w.begin_segment(&info).unwrap();
    let bad = rnim_render::Frame {
        width: 10,
        height: 10,
        rgba: vec![0; 400],
    };
    assert!(w
        .write_frame(&bad)
        .unwrap_err()
        .to_string()
        .contains("256x144"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn format_parsing() {
    assert_eq!(OutputFormat::parse("MP4").unwrap(), OutputFormat::Mp4);
    assert!(OutputFormat::parse("avi").is_err());
    assert_eq!(OutputFormat::Gif.partial_extension(false), "mp4");
    assert_eq!(OutputFormat::Gif.partial_extension(true), "mov");
}
