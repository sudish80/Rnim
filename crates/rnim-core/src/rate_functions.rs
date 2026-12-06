//! Rate functions mirroring `manim.utils.rate_functions` (Manim CE 0.19.1).
//!
//! Every function maps `t` in `[0, 1]` to a progress value. Like Manim's `@unit_interval`
//! decorator, inputs outside `[0, 1]` are clamped (`t < 0` gives 0, `t > 1` gives 1) except for
//! the `@zero` family (`there_and_back`, `wiggle`, ...), which return 0 outside the interval.
//!
//! [`RateFunc`] wraps any rate function (including parameterized ones) in a cheaply clonable
//! handle.
//!
//! ```
//! use rnim_core::rate_functions::*;
//! assert_eq!(linear(0.25), 0.25);
//! assert!((smooth(0.5) - 0.5).abs() < 1e-12);
//! assert_eq!(smooth(-1.0), 0.0);
//! let r = RateFunc::new(there_and_back);
//! assert!((r.call(0.5) - 1.0).abs() < 1e-12);
//! ```

use std::f64::consts::PI;
use std::sync::Arc;

/// A clonable, thread-safe rate function handle.
#[derive(Clone)]
pub struct RateFunc(Arc<dyn Fn(f64) -> f64 + Send + Sync>);

impl RateFunc {
    /// Wrap a function or closure.
    pub fn new(f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        RateFunc(Arc::new(f))
    }

    /// Evaluate at `t`.
    pub fn call(&self, t: f64) -> f64 {
        (self.0)(t)
    }

    /// Values at 17 evenly spaced points; identifies the function for cache keys.
    pub fn fingerprint(&self) -> Vec<u64> {
        (0..=16)
            .map(|i| self.call(i as f64 / 16.0).to_bits())
            .collect()
    }
}

impl std::fmt::Debug for RateFunc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RateFunc(..)")
    }
}

/// `@unit_interval`: clamp out-of-range input to the end values.
fn unit(t: f64, f: impl Fn(f64) -> f64) -> f64 {
    if (0.0..=1.0).contains(&t) {
        f(t)
    } else if t < 0.0 {
        0.0
    } else {
        1.0
    }
}

/// `@zero`: return 0 outside `[0, 1]`.
fn zero(t: f64, f: impl Fn(f64) -> f64) -> f64 {
    if (0.0..=1.0).contains(&t) {
        f(t)
    } else {
        0.0
    }
}

/// Logistic function `1 / (1 + e^-x)`.
pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// `linear`: `t`.
pub fn linear(t: f64) -> f64 {
    unit(t, |t| t)
}

/// `smooth` with Manim's default inflection (10).
pub fn smooth(t: f64) -> f64 {
    smooth_with(t, 10.0)
}

/// `smooth(t, inflection)`.
pub fn smooth_with(t: f64, inflection: f64) -> f64 {
    unit(t, |t| {
        let error = sigmoid(-inflection / 2.0);
        ((sigmoid(inflection * (t - 0.5)) - error) / (1.0 - 2.0 * error)).clamp(0.0, 1.0)
    })
}

/// `smoothstep`: `3t^2 - 2t^3`.
pub fn smoothstep(t: f64) -> f64 {
    unit(t, |t| 3.0 * t * t - 2.0 * t * t * t)
}

/// `smootherstep`: `6t^5 - 15t^4 + 10t^3`.
pub fn smootherstep(t: f64) -> f64 {
    unit(t, |t| 6.0 * t.powi(5) - 15.0 * t.powi(4) + 10.0 * t.powi(3))
}

/// `smoothererstep`: `35t^4 - 84t^5 + 70t^6 - 20t^7`.
pub fn smoothererstep(t: f64) -> f64 {
    unit(t, |t| {
        35.0 * t.powi(4) - 84.0 * t.powi(5) + 70.0 * t.powi(6) - 20.0 * t.powi(7)
    })
}

/// `rush_into` (inflection 10).
pub fn rush_into(t: f64) -> f64 {
    rush_into_with(t, 10.0)
}

/// `rush_into(t, inflection)`.
pub fn rush_into_with(t: f64, inflection: f64) -> f64 {
    unit(t, |t| 2.0 * smooth_with(t / 2.0, inflection))
}

/// `rush_from` (inflection 10).
pub fn rush_from(t: f64) -> f64 {
    rush_from_with(t, 10.0)
}

/// `rush_from(t, inflection)`.
pub fn rush_from_with(t: f64, inflection: f64) -> f64 {
    unit(t, |t| 2.0 * smooth_with(t / 2.0 + 0.5, inflection) - 1.0)
}

/// `slow_into`: `sqrt(1 - (1 - t)^2)`.
pub fn slow_into(t: f64) -> f64 {
    unit(t, |t| (1.0 - (1.0 - t) * (1.0 - t)).sqrt())
}

/// `double_smooth`.
pub fn double_smooth(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            0.5 * smooth(2.0 * t)
        } else {
            0.5 * (1.0 + smooth(2.0 * t - 1.0))
        }
    })
}

/// `there_and_back` (inflection 10).
pub fn there_and_back(t: f64) -> f64 {
    there_and_back_with(t, 10.0)
}

/// `there_and_back(t, inflection)`.
pub fn there_and_back_with(t: f64, inflection: f64) -> f64 {
    zero(t, |t| {
        smooth_with(if t < 0.5 { 2.0 * t } else { 2.0 * (1.0 - t) }, inflection)
    })
}

/// `there_and_back_with_pause` (pause ratio 1/3).
pub fn there_and_back_with_pause(t: f64) -> f64 {
    there_and_back_with_pause_ratio(t, 1.0 / 3.0)
}

/// `there_and_back_with_pause(t, pause_ratio)`.
pub fn there_and_back_with_pause_ratio(t: f64, pause_ratio: f64) -> f64 {
    zero(t, |t| {
        let a = 2.0 / (1.0 - pause_ratio);
        if t < 0.5 - pause_ratio / 2.0 {
            smooth(a * t)
        } else if t < 0.5 + pause_ratio / 2.0 {
            1.0
        } else {
            smooth(a - a * t)
        }
    })
}

/// `running_start` (pull factor -0.5).
pub fn running_start(t: f64) -> f64 {
    running_start_with(t, -0.5)
}

/// `running_start(t, pull_factor)`.
pub fn running_start_with(t: f64, pull_factor: f64) -> f64 {
    unit(t, |t| {
        let (t2, t3, t4, t5, t6) = (t * t, t.powi(3), t.powi(4), t.powi(5), t.powi(6));
        let mt = 1.0 - t;
        let (mt2, mt3, mt4) = (mt * mt, mt.powi(3), mt.powi(4));
        15.0 * t2 * mt4 * pull_factor
            + 20.0 * t3 * mt3 * pull_factor
            + 15.0 * t4 * mt2
            + 6.0 * t5 * mt
            + t6
    })
}

/// `not_quite_there(func, proportion)`: scale another rate function.
pub fn not_quite_there(func: RateFunc, proportion: f64) -> RateFunc {
    RateFunc::new(move |t| proportion * func.call(t))
}

/// `wiggle` (2 wiggles).
pub fn wiggle(t: f64) -> f64 {
    wiggle_with(t, 2.0)
}

/// `wiggle(t, wiggles)`.
pub fn wiggle_with(t: f64, wiggles: f64) -> f64 {
    zero(t, |t| there_and_back(t) * (wiggles * PI * t).sin())
}

/// `squish_rate_func(func, a, b)`: run `func` only between `a` and `b`.
pub fn squish_rate_func(func: RateFunc, a: f64, b: f64) -> RateFunc {
    RateFunc::new(move |t| {
        if a == b {
            return a;
        }
        let new_t = if t < a {
            0.0
        } else if t > b {
            1.0
        } else {
            (t - a) / (b - a)
        };
        func.call(new_t)
    })
}

/// `lingering`: linear over the first 80% then holds.
pub fn lingering(t: f64) -> f64 {
    unit(t, |t| {
        squish_rate_func(RateFunc::new(|x| x), 0.0, 0.8).call(t)
    })
}

/// `exponential_decay` (half life 0.1).
pub fn exponential_decay(t: f64) -> f64 {
    exponential_decay_with(t, 0.1)
}

/// `exponential_decay(t, half_life)`.
pub fn exponential_decay_with(t: f64, half_life: f64) -> f64 {
    unit(t, |t| 1.0 - (-t / half_life).exp())
}

/// `ease_in_sine`.
pub fn ease_in_sine(t: f64) -> f64 {
    unit(t, |t| 1.0 - (t * PI / 2.0).cos())
}
/// `ease_out_sine`.
pub fn ease_out_sine(t: f64) -> f64 {
    unit(t, |t| (t * PI / 2.0).sin())
}
/// `ease_in_out_sine`.
pub fn ease_in_out_sine(t: f64) -> f64 {
    unit(t, |t| -((PI * t).cos() - 1.0) / 2.0)
}
/// `ease_in_quad`.
pub fn ease_in_quad(t: f64) -> f64 {
    unit(t, |t| t * t)
}
/// `ease_out_quad`.
pub fn ease_out_quad(t: f64) -> f64 {
    unit(t, |t| 1.0 - (1.0 - t) * (1.0 - t))
}
/// `ease_in_out_quad`.
pub fn ease_in_out_quad(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
        }
    })
}
/// `ease_in_cubic`.
pub fn ease_in_cubic(t: f64) -> f64 {
    unit(t, |t| t * t * t)
}
/// `ease_out_cubic`.
pub fn ease_out_cubic(t: f64) -> f64 {
    unit(t, |t| 1.0 - (1.0 - t).powi(3))
}
/// `ease_in_out_cubic`.
pub fn ease_in_out_cubic(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        }
    })
}
/// `ease_in_quart`.
pub fn ease_in_quart(t: f64) -> f64 {
    unit(t, |t| t.powi(4))
}
/// `ease_out_quart`.
pub fn ease_out_quart(t: f64) -> f64 {
    unit(t, |t| 1.0 - (1.0 - t).powi(4))
}
/// `ease_in_out_quart`.
pub fn ease_in_out_quart(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            8.0 * t.powi(4)
        } else {
            1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
        }
    })
}
/// `ease_in_quint`.
pub fn ease_in_quint(t: f64) -> f64 {
    unit(t, |t| t.powi(5))
}
/// `ease_out_quint`.
pub fn ease_out_quint(t: f64) -> f64 {
    unit(t, |t| 1.0 - (1.0 - t).powi(5))
}
/// `ease_in_out_quint`.
pub fn ease_in_out_quint(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            16.0 * t.powi(5)
        } else {
            1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
        }
    })
}
/// `ease_in_expo`.
pub fn ease_in_expo(t: f64) -> f64 {
    unit(t, |t| {
        if t == 0.0 {
            0.0
        } else {
            2f64.powf(10.0 * t - 10.0)
        }
    })
}
/// `ease_out_expo`.
pub fn ease_out_expo(t: f64) -> f64 {
    unit(t, |t| {
        if t == 1.0 {
            1.0
        } else {
            1.0 - 2f64.powf(-10.0 * t)
        }
    })
}
/// `ease_in_out_expo`.
pub fn ease_in_out_expo(t: f64) -> f64 {
    unit(t, |t| {
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else if t < 0.5 {
            2f64.powf(20.0 * t - 10.0) / 2.0
        } else {
            (2.0 - 2f64.powf(-20.0 * t + 10.0)) / 2.0
        }
    })
}
/// `ease_in_circ`.
pub fn ease_in_circ(t: f64) -> f64 {
    unit(t, |t| 1.0 - (1.0 - t.powi(2)).sqrt())
}
/// `ease_out_circ`.
pub fn ease_out_circ(t: f64) -> f64 {
    unit(t, |t| (1.0 - (t - 1.0).powi(2)).sqrt())
}
/// `ease_in_out_circ`.
pub fn ease_in_out_circ(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
        } else {
            ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
        }
    })
}
/// `ease_in_back`.
pub fn ease_in_back(t: f64) -> f64 {
    unit(t, |t| {
        let c1 = 1.70158;
        let c3 = c1 + 1.0;
        c3 * t * t * t - c1 * t * t
    })
}
/// `ease_out_back`.
pub fn ease_out_back(t: f64) -> f64 {
    unit(t, |t| {
        let c1 = 1.70158;
        let c3 = c1 + 1.0;
        1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
    })
}
/// `ease_in_out_back`.
pub fn ease_in_out_back(t: f64) -> f64 {
    unit(t, |t| {
        let c1 = 1.70158;
        let c2 = c1 * 1.525;
        if t < 0.5 {
            (2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2) / 2.0
        } else {
            ((2.0 * t - 2.0).powi(2) * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0
        }
    })
}
/// `ease_in_elastic`.
pub fn ease_in_elastic(t: f64) -> f64 {
    unit(t, |t| {
        let c4 = 2.0 * PI / 3.0;
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else {
            -(2f64.powf(10.0 * t - 10.0)) * ((t * 10.0 - 10.75) * c4).sin()
        }
    })
}
/// `ease_out_elastic`.
pub fn ease_out_elastic(t: f64) -> f64 {
    unit(t, |t| {
        let c4 = 2.0 * PI / 3.0;
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else {
            2f64.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
        }
    })
}
/// `ease_in_out_elastic`.
pub fn ease_in_out_elastic(t: f64) -> f64 {
    unit(t, |t| {
        let c5 = 2.0 * PI / 4.5;
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else if t < 0.5 {
            -(2f64.powf(20.0 * t - 10.0) * ((20.0 * t - 11.125) * c5).sin()) / 2.0
        } else {
            2f64.powf(-20.0 * t + 10.0) * ((20.0 * t - 11.125) * c5).sin() / 2.0 + 1.0
        }
    })
}
/// `ease_out_bounce`.
pub fn ease_out_bounce(t: f64) -> f64 {
    unit(t, |t| {
        let (n1, d1) = (7.5625, 2.75);
        if t < 1.0 / d1 {
            n1 * t * t
        } else if t < 2.0 / d1 {
            n1 * (t - 1.5 / d1) * (t - 1.5 / d1) + 0.75
        } else if t < 2.5 / d1 {
            n1 * (t - 2.25 / d1) * (t - 2.25 / d1) + 0.9375
        } else {
            n1 * (t - 2.625 / d1) * (t - 2.625 / d1) + 0.984375
        }
    })
}
/// `ease_in_bounce`.
pub fn ease_in_bounce(t: f64) -> f64 {
    unit(t, |t| 1.0 - ease_out_bounce(1.0 - t))
}
/// `ease_in_out_bounce`.
pub fn ease_in_out_bounce(t: f64) -> f64 {
    unit(t, |t| {
        if t < 0.5 {
            (1.0 - ease_out_bounce(1.0 - 2.0 * t)) / 2.0
        } else {
            (1.0 + ease_out_bounce(2.0 * t - 1.0)) / 2.0
        }
    })
}

/// A named rate function: `(Manim name, function)`.
pub type NamedRateFn = (&'static str, fn(f64) -> f64);

/// Every named rate function with its Manim name (for galleries and tests).
pub const ALL: &[NamedRateFn] = &[
    ("linear", linear),
    ("smooth", smooth),
    ("smoothstep", smoothstep),
    ("smootherstep", smootherstep),
    ("smoothererstep", smoothererstep),
    ("rush_into", rush_into),
    ("rush_from", rush_from),
    ("slow_into", slow_into),
    ("double_smooth", double_smooth),
    ("there_and_back", there_and_back),
    ("there_and_back_with_pause", there_and_back_with_pause),
    ("running_start", running_start),
    ("wiggle", wiggle),
    ("lingering", lingering),
    ("exponential_decay", exponential_decay),
    ("ease_in_sine", ease_in_sine),
    ("ease_out_sine", ease_out_sine),
    ("ease_in_out_sine", ease_in_out_sine),
    ("ease_in_quad", ease_in_quad),
    ("ease_out_quad", ease_out_quad),
    ("ease_in_out_quad", ease_in_out_quad),
    ("ease_in_cubic", ease_in_cubic),
    ("ease_out_cubic", ease_out_cubic),
    ("ease_in_out_cubic", ease_in_out_cubic),
    ("ease_in_quart", ease_in_quart),
    ("ease_out_quart", ease_out_quart),
    ("ease_in_out_quart", ease_in_out_quart),
    ("ease_in_quint", ease_in_quint),
    ("ease_out_quint", ease_out_quint),
    ("ease_in_out_quint", ease_in_out_quint),
    ("ease_in_expo", ease_in_expo),
    ("ease_out_expo", ease_out_expo),
    ("ease_in_out_expo", ease_in_out_expo),
    ("ease_in_circ", ease_in_circ),
    ("ease_out_circ", ease_out_circ),
    ("ease_in_out_circ", ease_in_out_circ),
    ("ease_in_back", ease_in_back),
    ("ease_out_back", ease_out_back),
    ("ease_in_out_back", ease_in_out_back),
    ("ease_in_elastic", ease_in_elastic),
    ("ease_out_elastic", ease_out_elastic),
    ("ease_in_out_elastic", ease_in_out_elastic),
    ("ease_in_bounce", ease_in_bounce),
    ("ease_out_bounce", ease_out_bounce),
    ("ease_in_out_bounce", ease_in_out_bounce),
];
