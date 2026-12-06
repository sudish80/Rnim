//! List helpers mirroring `manim.utils.iterables`.

use crate::bezier::interpolate;

/// Pairs `(p[i], p[i+1])`, wrapping around so the last pair is `(p[n-1], p[0])`.
///
/// ```
/// use rnim_core::iterables::adjacent_pairs;
/// assert_eq!(adjacent_pairs(&[1, 2, 3]), vec![(1, 2), (2, 3), (3, 1)]);
/// ```
pub fn adjacent_pairs<T: Clone>(items: &[T]) -> Vec<(T, T)> {
    let n = items.len();
    (0..n)
        .map(|i| (items[i].clone(), items[(i + 1) % n].clone()))
        .collect()
}

/// Windows of `n` consecutive items, wrapping around.
pub fn adjacent_n_tuples<T: Clone>(items: &[T], n: usize) -> Vec<Vec<T>> {
    let len = items.len();
    (0..len)
        .map(|i| (0..n).map(|k| items[(i + k) % len].clone()).collect())
        .collect()
}

/// Cycle the shorter list so both have the same length (`make_even`).
pub fn make_even<A: Clone, B: Clone>(a: &[A], b: &[B]) -> (Vec<A>, Vec<B>) {
    let n = a.len().max(b.len());
    if a.is_empty() || b.is_empty() {
        return (a.to_vec(), b.to_vec());
    }
    (
        (0..n).map(|i| a[i * a.len() / n].clone()).collect(),
        (0..n).map(|i| b[i * b.len() / n].clone()).collect(),
    )
}

/// Stretch a list to `length` by repeating elements proportionally
/// (`stretch_array_to_length`): index `i` maps to `i * len / length`.
///
/// ```
/// use rnim_core::iterables::stretch_array_to_length;
/// assert_eq!(stretch_array_to_length(&[1, 2], 4), vec![1, 1, 2, 2]);
/// ```
pub fn stretch_array_to_length<T: Clone>(items: &[T], length: usize) -> Vec<T> {
    if items.is_empty() {
        return Vec::new();
    }
    (0..length)
        .map(|i| items[i * items.len() / length].clone())
        .collect()
}

/// Resize with linear interpolation between neighbors (`resize_with_interpolation`).
pub fn resize_with_interpolation(values: &[f64], length: usize) -> Vec<f64> {
    if values.is_empty() || length == 0 {
        return Vec::new();
    }
    if values.len() == 1 {
        return vec![values[0]; length];
    }
    let n = values.len();
    (0..length)
        .map(|i| {
            let t = if length > 1 {
                i as f64 * (n - 1) as f64 / (length - 1) as f64
            } else {
                0.0
            };
            let lo = (t.floor() as usize).min(n - 1);
            let hi = (lo + 1).min(n - 1);
            interpolate(values[lo], values[hi], t - lo as f64)
        })
        .collect()
}

/// Remove duplicates while preserving first-seen order.
pub fn remove_list_redundancies<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for it in items {
        if !out.contains(it) {
            out.push(it.clone());
        }
    }
    out
}
