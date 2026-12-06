//! Lighting system for 3D rendering.

use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::Vec3;

/// Light types supported by the renderer.
#[derive(Clone, Debug, PartialEq)]
pub enum Light {
    /// Directional light (like the sun) - parallel rays from a direction.
    Directional {
        /// Direction the light is coming FROM (opposite to the direction it points to).
        direction: Vec3,
        /// Light color.
        color: ManimColor,
        /// Light intensity (1.0 = normal).
        intensity: f64,
    },
    /// Point light (like a light bulb) - radiates in all directions from a position.
    Point {
        /// Position of the light in scene space.
        position: Vec3,
        /// Light color.
        color: ManimColor,
        /// Light intensity (1.0 = normal).
        intensity: f64,
        /// Attenuation factors: constant, linear, quadratic.
        attenuation: (f64, f64, f64),
    },
    /// Spot light - cone of light from a position in a direction.
    Spot {
        /// Position of the light.
        position: Vec3,
        /// Direction the light points.
        direction: Vec3,
        /// Inner cone angle (cosine) - full intensity within this angle.
        inner_cutoff: f64,
        /// Outer cone angle (cosine) - zero intensity outside this angle.
        outer_cutoff: f64,
        /// Light color.
        color: ManimColor,
        /// Light intensity (1.0 = normal).
        intensity: f64,
        /// Attenuation factors.
        attenuation: (f64, f64, f64),
    },
    /// Ambient light - uniform illumination from all directions.
    Ambient {
        /// Light color.
        color: ManimColor,
        /// Light intensity (1.0 = normal).
        intensity: f64,
    },
}

impl Light {
    /// Create a directional light.
    pub fn directional(direction: Vec3, color: ManimColor, intensity: f64) -> Self {
        Light::Directional { direction: direction.normalize(), color, intensity }
    }

    /// Create a point light.
    pub fn point(position: Vec3, color: ManimColor, intensity: f64) -> Self {
        Light::Point { position, color, intensity, attenuation: (1.0, 0.09, 0.032) }
    }

    /// Create a spot light.
    pub fn spot(
        position: Vec3,
        direction: Vec3,
        inner_angle: f64,
        outer_angle: f64,
        color: ManimColor,
        intensity: f64,
    ) -> Self {
        Light::Spot {
            position,
            direction: direction.normalize(),
            inner_cutoff: inner_angle.cos(),
            outer_cutoff: outer_angle.cos(),
            color,
            intensity,
            attenuation: (1.0, 0.09, 0.032),
        }
    }

    /// Create an ambient light.
    pub fn ambient(color: ManimColor, intensity: f64) -> Self {
        Light::Ambient { color, intensity }
    }

    /// Calculate the light contribution at a point with given normal.
    /// Returns (color, intensity) multiplier.
    pub fn evaluate(&self, point: Vec3, normal: Vec3, view_dir: Vec3, material: &Material) -> (ManimColor, f64) {
        match self {
            Light::Directional { direction, color, intensity } => {
                let n_dot_l = normal.dot(*direction).max(0.0);
                let diffuse = n_dot_l * material.diffuse * intensity;
                let specular = if n_dot_l > 0.0 {
                    let reflect_dir = (2.0 * n_dot_l * normal - *direction).normalize();
                    let spec = reflect_dir.dot(view_dir).max(0.0).powf(material.shininess);
                    spec * material.specular * intensity
                } else {
                    0.0
                };
                let total = (diffuse + specular).min(1.0);
                (*color, total)
            }
            Light::Point { position, color, intensity, attenuation } => {
                let light_dir = (*position - point).normalize();
                let distance = (*position - point).length();
                let n_dot_l = normal.dot(light_dir).max(0.0);
                
                // Attenuation: 1 / (constant + linear*d + quadratic*d^2)
                let att = 1.0 / (attenuation.0 + attenuation.1 * distance + attenuation.2 * distance * distance);
                
                let diffuse = n_dot_l * material.diffuse * intensity * att;
                let specular = if n_dot_l > 0.0 {
                    let reflect_dir = (2.0 * n_dot_l * normal - light_dir).normalize();
                    let spec = reflect_dir.dot(view_dir).max(0.0).powf(material.shininess);
                    spec * material.specular * intensity * att
                } else {
                    0.0
                };
                let total = (diffuse + specular).min(1.0);
                (*color, total)
            }
            Light::Spot { position, direction, inner_cutoff, outer_cutoff, color, intensity, attenuation } => {
                let light_dir = (*position - point).normalize();
                let distance = (*position - point).length();
                let spot_dir = -light_dir; // direction from light to point
                let theta = spot_dir.dot(*direction);
                
                if theta < *outer_cutoff {
                    return (BLACK, 0.0);
                }
                
                // Smooth falloff between inner and outer cone
                let epsilon = *inner_cutoff - *outer_cutoff;
                let spot_factor = if epsilon > 0.0 {
                    ((theta - *outer_cutoff) / epsilon).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                
                let n_dot_l = normal.dot(light_dir).max(0.0);
                let distance = (*position - point).length();
                let att = 1.0 / (attenuation.0 + attenuation.1 * distance + attenuation.2 * distance * distance);
                
                let diffuse = n_dot_l * material.diffuse * intensity * att * spot_factor;
                let specular = if n_dot_l > 0.0 {
                    let reflect_dir = (2.0 * n_dot_l * normal - light_dir).normalize();
                    let spec = reflect_dir.dot(view_dir).max(0.0).powf(material.shininess);
                    spec * material.specular * intensity * att * spot_factor
                } else {
                    0.0
                };
                let total = (diffuse + specular).min(1.0);
                (*color, total)
            }
            Light::Ambient { color, intensity } => {
                (*color, material.ambient * intensity)
            }
        }
    }
}

/// Material properties for 3D objects.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    /// Base color of the material.
    pub albedo: ManimColor,
    /// Ambient reflection coefficient (0.0 to 1.0).
    pub ambient: f64,
    /// Diffuse reflection coefficient (0.0 to 1.0).
    pub diffuse: f64,
    /// Specular reflection coefficient (0.0 to 1.0).
    pub specular: f64,
    /// Shininess exponent for specular highlights.
    pub shininess: f64,
    /// Metallic factor (0.0 = dielectric, 1.0 = metal).
    pub metallic: f64,
    /// Roughness factor (0.0 = smooth, 1.0 = rough).
    pub roughness: f64,
    /// Transparency (0.0 = opaque, 1.0 = fully transparent).
    pub transparency: f64,
    /// Index of refraction for transparent materials.
    pub ior: f64,
    /// Emission color.
    pub emission: ManimColor,
}

impl Default for Material {
    fn default() -> Self {
        Material {
            albedo: WHITE,
            ambient: 0.1,
            diffuse: 0.7,
            specular: 0.3,
            shininess: 32.0,
            metallic: 0.0,
            roughness: 0.5,
            transparency: 0.0,
            ior: 1.5,
            emission: BLACK,
        }
    }
}

impl Material {
    /// Create a matte material.
    pub fn matte(color: ManimColor) -> Self {
        Material {
            albedo: color,
            diffuse: 0.8,
            specular: 0.05,
            ..Default::default()
        }
    }

    /// Create a shiny plastic material.
    pub fn plastic(color: ManimColor) -> Self {
        Material {
            albedo: color,
            diffuse: 0.6,
            specular: 0.4,
            shininess: 64.0,
            ..Default::default()
        }
    }

    /// Create a metallic material.
    pub fn metal(color: ManimColor, roughness: f64) -> Self {
        Material {
            albedo: color,
            diffuse: 0.0,
            specular: 1.0,
            metallic: 1.0,
            roughness,
            ..Default::default()
        }
    }

    /// Create a glass/transparent material.
    pub fn glass(ior: f64) -> Self {
        Material {
            albedo: WHITE,
            transparency: 0.9,
            ior,
            diffuse: 0.1,
            specular: 0.9,
            shininess: 128.0,
            ..Default::default()
        }
    }

    /// Create an emissive (glowing) material.
    pub fn emissive(color: ManimColor, intensity: f64) -> Self {
        Material {
            albedo: BLACK,
            emission: ManimColor::from_rgba(
                color.r * intensity,
                color.g * intensity,
                color.b * intensity,
                1.0,
            ),
            ..Default::default()
        }
    }
}

/// A collection of lights in a scene.
#[derive(Clone, Debug, Default)]
pub struct Lighting {
    lights: Vec<Light>,
    ambient_color: ManimColor,
    ambient_intensity: f64,
}

impl Lighting {
    /// Create a new empty lighting setup.
    pub fn new() -> Self {
        Lighting {
            lights: Vec::new(),
            ambient_color: WHITE,
            ambient_intensity: 0.2,
        }
    }

    /// Add a light to the scene.
    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    /// Set the ambient light.
    pub fn set_ambient(&mut self, color: ManimColor, intensity: f64) {
        self.ambient_color = color;
        self.ambient_intensity = intensity;
    }

    /// Evaluate all lights at a point.
    pub fn evaluate(&self, point: Vec3, normal: Vec3, view_dir: Vec3, material: &Material) -> (ManimColor, f64) {
        let mut total_color = BLACK;
        let mut total_intensity = 0.0;

        // Ambient
        if self.ambient_intensity > 0.0 {
            let (color, intensity) = Light::Ambient {
                color: self.ambient_color,
                intensity: self.ambient_intensity,
            }.evaluate(point, normal, view_dir, material);
            total_color = add_color(total_color, mul_color(color, intensity));
            total_intensity += intensity;
        }

        // All other lights
        for light in &self.lights {
            let (color, intensity) = light.evaluate(point, normal, view_dir, material);
            total_color = add_color(total_color, mul_color(color, intensity));
            total_intensity += intensity;
        }

        (total_color, total_intensity.min(1.0))
    }
}

// Helper for color multiplication
fn mul_color(color: ManimColor, factor: f64) -> ManimColor {
    ManimColor::from_rgba(
        (color.r * factor).clamp(0.0, 1.0),
        (color.g * factor).clamp(0.0, 1.0),
        (color.b * factor).clamp(0.0, 1.0),
        color.a,
    )
}

/// Add two colors.
fn add_color(a: ManimColor, b: ManimColor) -> ManimColor {
    ManimColor::from_rgba(
        (a.r + b.r).clamp(0.0, 1.0),
        (a.g + b.g).clamp(0.0, 1.0),
        (a.b + b.b).clamp(0.0, 1.0),
        a.a.max(b.a),
    )
}