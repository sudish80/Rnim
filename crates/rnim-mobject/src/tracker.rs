//! [`ValueTracker`]: a mobject wrapping a shared numeric value, updated in
//! place; its value is readable/writable from updaters (Manim `ValueTracker`).

use std::sync::{Arc, RwLock};

use crate::builder::Mobject;
use crate::node::{MobjectKind, Node};

/// A shared numeric value with a mobject identity (Manim `ValueTracker`).
///
/// Create with [`ValueTracker::new`]; read with [`ValueTracker::get_value`],
/// write with [`ValueTracker::set_value`] / [`ValueTracker::increment_value`]
/// from [`crate::prelude::Scene::add_updater`] closures (the value handle is
/// `Arc`-shared, so updaters can borrow the tracker directly).
pub struct ValueTracker {
    /// The backing mobject (invisible).
    pub mo: Mobject,
    value: Arc<RwLock<f64>>,
}

impl ValueTracker {
    /// A tracker holding `value`.
    pub fn new(value: f64) -> Self {
        let mo = Mobject::from_node(Node::new(MobjectKind::VMobject, "ValueTracker"));
        ValueTracker { mo, value: Arc::new(RwLock::new(value)) }
    }

    /// The current value.
    pub fn get_value(&self) -> f64 {
        *self.value.read().expect("value tracker lock")
    }

    /// Set the value.
    pub fn set_value(&mut self, v: f64) {
        *self.value.write().expect("value tracker lock") = v;
    }

    /// Add `delta` to the value.
    pub fn increment_value(&mut self, delta: f64) {
        let mut v = self.value.write().expect("value tracker lock");
        *v += delta;
    }

    /// A shared handle to the value (for `'static` updater closures).
    pub fn handle(&self) -> Arc<RwLock<f64>> {
        Arc::clone(&self.value)
    }
}

impl Clone for ValueTracker {
    fn clone(&self) -> Self {
        ValueTracker { mo: self.mo.clone(), value: Arc::clone(&self.value) }
    }
}
