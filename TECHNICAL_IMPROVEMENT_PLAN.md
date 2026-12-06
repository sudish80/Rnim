# Technical Improvement Plan: rnim Quality Upgrade

## Executive Summary

The rnim engine is a functional Rust reimplementation of Manim CE with core features implemented. However, visual quality falls short of professional Manim output due to:
1. No supersampling/multisampled anti-aliasing
2. DejaVu fonts instead of Computer Modern for math
3. Separate text/math engines without unified layout
4. Single-threaded rendering
5. Fixed video encoding quality

## Phase 1: Rendering Pipeline Quality (Highest Priority)

### 1.1 Supersampling Anti-Aliasing (SSAA)
**Problem**: tiny-skia renders at native resolution only. Jagged edges on curves, text, and diagonal lines.

**Solution**: 
- Add configurable supersampling factor (2x, 4x) to `CpuRenderer`
- Render to supersized pixmap, then downsample with high-quality filter
- Use tiny-skia's built-in transform for render-at-scale then scale down

**Files to modify**:
- `crates/rnim-render/src/cpu.rs` - Add supersampling support
- `crates/rnim-render/src/lib.rs` - Add config to Renderer trait
- `crates/rnim-core/src/config.rs` - Add supersampling to RenderConfig

### 1.2 Subpixel Positioning
**Problem**: Objects snap to pixel boundaries causing jitter in slow animations.

**Solution**:
- Ensure camera `point_to_pixel` returns `f64` (already done)
- Ensure path building uses `f32` coordinates without rounding (already done)
- Verify stroke alignment uses subpixel precision

### 1.3 High-Quality Downsampling
**Problem**: Simple box filter when downscaling supersampled frames.

**Solution**:
- Implement Lanczos or Mitchell-Netravali filter for downsampling
- Or use tiny-skia's `Pixmap::resize` with high-quality filter

## Phase 2: Mathematical Typography (High Priority)

### 2.1 Computer Modern Font Support
**Problem**: DejaVu metrics differ from Computer Modern, causing visual differences from Manim.

**Solution**:
- Add `bundled-cm` feature flag with Computer Modern fonts (cmsy, cmr, cmex)
- Download and bundle: cmr10, cmmi10, cmsy10, cmex10, cmti10, cmbx10, cmbsy10
- Font data from CTAN or Knuth's original METAFONT sources converted to TTF

**Files to modify**:
- `crates/rnim-text/src/font.rs` - Add CM fonts
- `crates/rnim-tex/src/font.rs` - Use CM fonts for math
- `Cargo.toml` - Add `bundled-cm` feature

### 2.2 Unified Text + Math Layout
**Problem**: `Text` (rnim-text) and `MathTex`/`Tex` (rnim-tex) use separate layout engines.

**Solution**:
- Make `Text` use the same HarfBuzz shaping pipeline
- Allow `Text` to embed `MathTex` inline via escape sequences
- Shared glyph cache and font resolution

### 2.3 Math Typography Enhancements
**Problem**: Missing advanced math layout features.

**Implement**:
- Proper `\left`/\`\right` delimiter sizing (partially done)
- Extensible brackets from CM fonts
- Better radical (square root) rendering with proper overbar
- Matrix environments with proper column alignment
- `\overbrace`/`\underbrace` with actual brace glyphs (currently approximated)

## Phase 3: Performance Optimization (Medium Priority)

### 3.1 Parallel Frame Rendering
**Problem**: Single-threaded frame rendering limits throughput.

**Solution**:
- Add `rayon` dependency for parallel frame processing
- Render independent frames in parallel during `Scene::wait` and static segments
- Cache rendered frames for repeated content

### 3.2 Glyph/Path Caching
**Problem**: Re-building paths and glyph outlines every frame.

**Solution**:
- Cache built `sk::Path` objects keyed by (mobject_id, camera_transform_hash)
- Cache shaped glyph runs for text
- Invalidate cache on transform/style changes

### 3.3 Font Atlas / Glyph Texture Cache
**Problem**: Re-rasterizing glyphs every frame.

**Solution**:
- Implement glyph atlas for frequently used characters
- Use for `Text` mobjects at small sizes

## Phase 4: Video Encoding Quality (High Priority)

### 4.1 Configurable Encoding Presets
**Problem**: Fixed CRF 18 for H.264, no quality tiers.

**Solution**:
- Add encoding quality presets: `low`, `medium`, `high`, `lossless`
- Map to CRF values: 28, 23, 18, 0 (lossless)
- Add `--encoding_quality` CLI flag

### 4.2 Better Default Encoder Settings
**Problem**: Current settings not optimized for animation content.

**Solution**:
- Add `-preset slow` for better compression
- Add `-tune animation` for H.264
- Use `-movflags +faststart` for web playback
- Add `-pix_fmt yuv420p` for compatibility (already done)

### 4.3 Audio Support
**Problem**: Basic audio mixing only.

**Solution**:
- Support multiple audio tracks
- Add fade in/out for sounds
- Sync audio with video precisely

## Phase 5: Visual Regression Testing (High Priority)

### 5.1 Automated Test Framework
**Problem**: Manual golden image comparison only.

**Solution**:
- Create `rnim-test` crate for visual regression
- Render test scenes at multiple resolutions
- Compare against reference images with perceptual metrics (SSIM, LPIPS)
- Generate HTML report with side-by-side diffs

### 5.2 Manim CE Parity Tests
**Problem**: Only unit-level parity tests.

**Solution**:
- Create end-to-end scene tests matching Manim CE examples
- Compare frame-by-frame with Manim CE renders
- CI integration with automated comparison

### 5.3 Test Scene Coverage
**Scenes to implement**:
1. Basic text rendering (Latin, Greek, symbols)
2. Complex math equations (integrals, fractions, matrices)
3. Nested fractions and scripts
4. Geometric constructions
5. Graph plotting (FunctionGraph, Axes)
6. Transform animations (morphing, rotation, scaling)
7. Camera movements (zoom, pan, 3D rotation)
8. Multi-object scenes with layering
9. High-resolution rendering (4K)
10. Transparent background rendering

## Phase 6: Color and Visual Design (Medium Priority)

### 6.1 Color Management
**Problem**: No color space handling.

**Solution**:
- Implement sRGB linear workflow
- Add color space metadata to output
- Support wide gamut (P3, Rec.2020) for future

### 6.2 Gradient and Shader Quality
**Problem**: Linear gradients only, no mesh gradients.

**Solution**:
- Implement mesh gradients for complex fills
- Add radial/conical gradient support
- Improve sheen rendering

## Implementation Order

1. **Supersampling AA** (immediate visual improvement)
2. **Computer Modern fonts** (math typography parity)
3. **Unified text/math layout** (architectural improvement)
4. **Parallel rendering** (performance)
5. **Video encoding presets** (output quality)
6. **Visual regression tests** (quality assurance)
7. **Manim CE benchmarking** (gap analysis)
8. **Documentation update** (knowledge transfer)

## Success Metrics

| Metric | Target |
|--------|--------|
| Edge AA quality (visual) | Match Manim CE at 1080p |
| Math equation rendering | Pixel-perfect parity with Manim CE for CM fonts |
| Frame render time (1080p60) | < 16ms/frame (60fps) |
| Video encoding quality (CRF 18) | Indistinguishable from Manim MP4 |
| Visual regression pass rate | 100% for core test suite |
| Font metric accuracy | < 1% deviation from CM TFM |

## Risks and Mitigations

| Risk | Mitigation |
|------|------------|
| CM font licensing | Use SIL Open Font License CM variants (Latin Modern) |
| Supersampling memory | Limit to 2x for 4K (16MP → 64MP = 256MB RGBA) |
| Parallel rendering complexity | Start with wait/static frames only |
| FFmpeg version differences | Pin minimum FFmpeg version, test on CI |