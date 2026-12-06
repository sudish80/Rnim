# Technical Improvement Plan: Professional Graphing and 3D Engine

## Executive Summary

The rnim engine has basic graphing (Axes, NumberPlane, FunctionGraph) and 3D (Surface, primitives, PerspectiveCamera) capabilities, but they fall short of Manim CE's professional quality. This plan addresses both systems to achieve parity.

---

## Part 1: Professional Mathematical Graphing Engine

### Current State Analysis

**Existing (`graph.rs`):**
- `Axes`: x/y axes, basic ticks, optional tips, `c2p`/`p2c` coordinate mapping
- `NumberPlane`: grid lines + axes, major/minor steps
- `FunctionGraph`: uniform sampling plot (no adaptive sampling)
- `ThreeDAxes`: box-based 3D axes with dot ticks

**Major Gaps vs Manim CE:**
| Feature | Manim CE | rnim | Status |
|---------|----------|------|--------|
| Axis labels (`x_label`, `y_label`) | ✅ | ❌ | Missing |
| Tick labels (numbers) | ✅ | ❌ | Missing |
| Adaptive sampling | ✅ | ❌ | Missing |
| Discontinuity detection | ✅ | ❌ | Missing |
| Parametric curves | ✅ | ❌ | Missing |
| Polar graphs | ✅ | ❌ | Missing |
| Piecewise functions | ✅ | ❌ | Missing |
| Tangent/normal lines | ✅ | ❌ | Missing |
| Integral shading | ✅ | ❌ | Missing |
| Riemann sums | ✅ | ❌ | Missing |
| Derivative visualization | ✅ | ❌ | Missing |
| Vector fields | ✅ | ❌ | Missing |
| 3D function graphs (z=f(x,y)) | ✅ | ❌ | Missing |

---

### Phase 1A: Enhanced Axes with Labels (High Priority)

**Files to modify:** `crates/rnim-mobject/src/geometry/graph.rs`

**New AxesOptions fields:**
```rust
pub struct AxesOptions {
    // ... existing fields ...
    // Axis labels
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub x_label_direction: Vec3,  // DOWN by default
    pub y_label_direction: Vec3,  // LEFT by default
    pub label_font_size: f64,
    pub label_color: ManimColor,
    // Tick labels
    pub include_tick_labels: bool,
    pub tick_label_font_size: f64,
    pub tick_label_color: ManimColor,
    pub x_tick_label_format: Option<Box<dyn Fn(f64) -> String>>,
    pub y_tick_label_format: Option<Box<dyn Fn(f64) -> String>>,
    // Arrow tips
    pub tip_shape: Option<TipShape>,
    pub tip_size: f64,
}
```

**Implementation:**
1. Add label creation using `Text` mobject (from rnim-text)
2. Position labels at axis ends with configurable offset
3. Add tick labels at each major tick mark
4. Support custom formatting functions for tick labels
5. Add proper arrow tips using existing `TipShape` system

---

### Phase 1B: Adaptive Sampling for FunctionGraph (High Priority)

**Current:** `Axes::plot` uses uniform sampling with fixed `n` points.

**New Approach:**
```rust
pub struct PlotOptions {
    pub n_samples: usize,           // minimum samples
    pub max_samples: usize,         // maximum samples for adaptive
    pub tolerance: f64,             // max deviation from true curve
    pub adaptive: bool,             // enable adaptive sampling
    pub discontinuity_threshold: f64, // y-jump to detect discontinuity
    pub use_bezier: bool,           // use cubic bezier for smooth curves
}
```

**Algorithm:**
1. Start with `n_samples` uniform samples
2. For each segment, check curvature deviation from straight line
3. If deviation > `tolerance` and samples < `max_samples`, subdivide
4. Detect discontinuities: if `|y[i+1] - y[i]| > discontinuity_threshold * range`, split curve
5. Optionally fit cubic Bezier curves through points for smoother rendering

---

### Phase 1C: Discontinuous Function Handling (High Priority)

**Features:**
- Detect vertical asymptotes (y → ±∞)
- Detect removable discontinuities
- Detect jump discontinuities
- Split curve into continuous segments
- Optionally draw asymptote indicators (dashed lines)

---

### Phase 1D: Parametric and Polar Graphs (High Priority)

**New Types:**
```rust
// Parametric curve: (x(t), y(t)) for t in [t_min, t_max]
pub struct ParametricCurve { ... }

// Polar graph: r(θ) for θ in [θ_min, θ_max]
pub struct PolarGraph { ... }
```

**Implementation:**
- Similar adaptive sampling to FunctionGraph
- Parametric: sample t uniformly, map to (x,y)
- Polar: sample θ uniformly, compute r(θ), convert to (x,y) = (r*cosθ, r*sinθ)

---

### Phase 1E: Advanced Graph Elements (High Priority)

**Tangent/Normal Lines:**
```rust
impl Axes {
    pub fn tangent_line(&self, f: impl Fn(f64)->f64, x: f64, ...) -> Line { ... }
    pub fn normal_line(&self, f: impl Fn(f64)->f64, x: f64, ...) -> Line { ... }
}
```

**Integral Shading:**
```rust
pub fn area_under_curve(&self, f: impl Fn(f64)->f64, x_range: (f64,f64), ...) -> Mobject { ... }
pub fn area_between_curves(&self, f1, f2, x_range, ...) -> Mobject { ... }
```

**Riemann Sums:**
```rust
pub fn riemann_rectangles(&self, f: impl Fn(f64)->f64, x_range, n: usize, 
    sample_type: RiemannSampleType) -> Mobject { ... }

enum RiemannSampleType { Left, Right, Midpoint, Trapezoid }
```

**Derivative Visualization:**
```rust
pub fn derivative_graph(&self, f: impl Fn(f64)->f64, ...) -> FunctionGraph { ... }
```

---

### Phase 1F: NumberPlane Axis Labels (Medium Priority)

- Add x/y axis labels to NumberPlane
- Add coordinate labels at origin and major ticks
- Integrate with Axes label system

---

## Part 2: Advanced 3D Graphics and Camera System

### Current State Analysis

**Existing:**
- `surface.rs`: Surface, Sphere, Cube, Cylinder, Cone, Torus
- `simple_3d.rs`: Triangle rasterizer with z-buffer, basic lighting
- `camera.rs`: PerspectiveCamera, CameraOrientation (spherical coords)
- `scene.rs`: ThreeDScene, MoveCamera, ambient rotation, fixed-in-frame

**Major Gaps vs Manim CE:**
| Feature | Manim CE | rnim | Status |
|---------|----------|------|--------|
| Orthographic camera | ✅ | ❌ | Missing |
| Camera keyframes | ✅ | ❌ | Missing |
| Point/Spot lights | ✅ | ❌ | Missing |
| Materials (PBR) | ⚠️ | ❌ | Missing |
| Shadows | ✅ | ❌ | Missing |
| 3D curves (ParametricCurve3D) | ✅ | ❌ | Missing |
| 3D function graphs (z=f(x,y)) | ✅ | ❌ | Missing |
| Vector fields (3D) | ✅ | ❌ | Missing |
| Surface normals (smooth) | ✅ | ⚠️ | Basic per-face |
| Camera following/tracking | ✅ | ❌ | Missing |
| Depth of field | ⚠️ | ❌ | Missing |
| Camera frustum culling | ✅ | ❌ | Missing |
| Mesh tessellation quality | ✅ | ⚠️ | Fixed resolution |

---

### Phase 2A: Enhanced Camera System (High Priority)

**New Camera Types:**
```rust
pub enum CameraType {
    Perspective { fov: f64, ... },
    Orthographic { scale: f64, ... },
}
```

**Camera Keyframe Animation:**
```rust
pub struct CameraPath {
    keyframes: Vec<CameraKeyframe>,
    easing: RateFunc,
}

pub struct CameraKeyframe {
    time: f64,
    position: Vec3,
    target: Vec3,
    up: Vec3,
    fov: Option<f64>,
}
```

**Camera Controls:**
- `follow(target: MobjectId)` - camera follows object
- `track_point(point: Vec3)` - camera looks at point
- `orbit(target, radius, phi_rate, theta_rate)`
- `dolly(distance)` - zoom in/out
- `truck(dx, dy)` - lateral movement
- `pedestal(dz)` - vertical movement

---

### Phase 2B: Improved 3D Lighting and Materials (High Priority)

**Light Types:**
```rust
pub enum Light {
    Directional { direction: Vec3, color: ManimColor, intensity: f64 },
    Point { position: Vec3, color: ManimColor, intensity: f64, falloff: f64 },
    Spot { position: Vec3, direction: Vec3, angle: f64, color: ManimColor, intensity: f64 },
    Ambient { color: ManimColor, intensity: f64 },
}
```

**Material System:**
```rust
pub struct Material {
    pub albedo: ManimColor,
    pub metallic: f64,
    pub roughness: f64,
    pub emission: ManimColor,
    pub transparency: f64,
    pub ior: f64,  // index of refraction
}
```

**Shading Improvements:**
- Compute per-vertex normals for smooth shading
- Implement Blinn-Phong or basic PBR shading
- Add shadow mapping (optional, for quality)

---

### Phase 2C: 3D Curves and Advanced Surfaces (High Priority)

**3D Parametric Curves:**
```rust
pub struct ParametricCurve3D {
    func: Box<dyn Fn(f64) -> Vec3>,
    t_range: (f64, f64),
    resolution: usize,
}
```

**3D Function Graphs (z = f(x, y)):**
```rust
pub struct FunctionGraph3D {
    func: Box<dyn Fn(f64, f64) -> f64>,
    x_range: (f64, f64),
    y_range: (f64, f64),
    resolution: usize,
}
```

**Vector Fields:**
```rust
pub struct VectorField3D {
    func: Box<dyn Fn(Vec3) -> Vec3>,
    bounds: BoundingBox,
    density: f64,
}
```

---

### Phase 2D: Enhanced 3D Rendering Quality (High Priority)

**Mesh Improvements:**
- Adaptive tessellation for parametric surfaces
- Proper vertex normal computation (average of face normals)
- Subdivision for curved surfaces
- UV coordinate generation for texturing

**Rendering Pipeline:**
- Frustum culling
- Backface culling (optional)
- Multi-sample anti-aliasing (MSAA) for 3D
- Support supersampling in 3D renderer

---

### Phase 2E: Camera Animation and Cinematic Controls (Medium Priority)

**MoveCamera Enhancements:**
```rust
impl MoveCamera {
    pub fn with_path(self, path: CameraPath) -> Self { ... }
    pub fn follow(self, target: MobjectId) -> Self { ... }
    pub fn track_point(self, point: Vec3) -> Self { ... }
    pub fn with_easing(self, rate_func: RateFunc) -> Self { ... }
}
```

**Camera Transitions:**
- Smooth interpolation between camera states
- Support for 2D ↔ 3D transitions
- Configurable transition easing

---

## Implementation Order

### Priority 1 (Immediate - Core Graphing)
1. Enhanced Axes with labels and tick formatting
2. Adaptive sampling for FunctionGraph
3. Discontinuous function detection
4. NumberPlane axis labels

### Priority 2 (High - Advanced Graphing)
5. Parametric and polar graphs
6. Tangent/normal lines, integral shading, Riemann sums
7. Derivative visualization

### Priority 3 (High - 3D Camera & Lighting)
8. Orthographic camera + camera keyframes
9. Point/spot lights + material system
10. Smooth vertex normals for 3D objects

### Priority 4 (High - 3D Math Objects)
11. 3D parametric curves
12. 3D function graphs (z=f(x,y))
13. 3D vector fields

### Priority 5 (Medium - Polish)
14. Camera path animations
15. 3D rendering quality improvements
16. Comprehensive test scenes

---

## Test Scenes to Create

### Graphing Tests
1. `graphs_basic.rs` - lines, parabolas, trig functions
2. `graphs_adaptive.rs` - adaptive sampling demo
3. `graphs_discontinuous.rs` - 1/x, tan(x), piecewise
4. `graphs_parametric.rs` - circles, spirals, Lissajous
5. `graphs_polar.rs` - roses, cardioids, spirals
6. `graphs_calculus.rs` - tangents, integrals, Riemann sums
7. `graphs_derivatives.rs` - function + derivative overlay

### 3D Tests
1. `three_d_basic.rs` - solids, camera, lighting
2. `three_d_camera.rs` - orbit, follow, keyframes
3. `three_d_surfaces.rs` - parametric surfaces, z=f(x,y)
4. `three_d_curves.rs` - helices, torus knots
5. `three_d_vector_fields.rs` - 3D vector fields
6. `three_d_mixed.rs` - 2D labels in 3D scene
7. `three_d_cinematic.rs` - camera path animation

---

## File Structure Changes

```
crates/rnim-mobject/src/geometry/
├── graph.rs          # Enhanced with labels, adaptive sampling
├── graph_parametric.rs    # NEW: ParametricCurve, PolarGraph
├── graph_calculus.rs      # NEW: Tangent, Integral, Riemann
├── surface.rs        # Enhanced with normals, materials
├── curve3d.rs        # NEW: ParametricCurve3D
├── graph3d.rs        # NEW: FunctionGraph3D, VectorField3D
├── light.rs          # NEW: Light types
├── material.rs       # NEW: Material system
└── camera.rs         # Enhanced: CameraPath, keyframes

crates/rnim-render/src/
├── simple_3d.rs      # Enhanced with lighting, materials
└── camera3d.rs       # NEW: Advanced camera types

crates/rnim-scene/src/
├── scene.rs          # Enhanced camera controls
└── camera_animation.rs # NEW: MoveCamera enhancements

crates/rnim/examples/
├── graphs_*.rs       # NEW test scenes
└── three_d_*.rs      # NEW test scenes
```

---

## Success Criteria

| Metric | Target |
|--------|--------|
| Graph visual quality | Match Manim CE at 1080p |
| Adaptive sampling accuracy | < 0.5px deviation from true curve |
| Discontinuity detection | 100% for standard functions |
| 3D rendering quality | Smooth shading, correct lighting |
| Camera animation smoothness | No visible jumps, configurable easing |
| Test coverage | All graph/3D features tested |
| Performance | 60fps at 1080p for typical scenes |