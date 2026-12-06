#!/bin/bash
# Dump rnim public API: prelude exports + key trait/impl signatures
CRATES=/home/sudish/rnim/crates
OUT=report/data/rnim_api.txt
{
echo "# rnim 0.1.0 public API"
echo "## Prelude exports"
grep -h 'pub use\|pub type\|pub struct\|pub enum\|pub fn' $CRATES/rnim/src/lib.rs
echo
echo "## Geometry constructors"
grep -rh '    pub fn new' $CRATES/rnim-mobject/src/geometry/*.rs
echo
echo "## Animation constructors"
grep -rh '    pub fn new' $CRATES/rnim-anim/src/anim.rs
echo
echo "## Scene methods"
grep -h '    pub fn' $CRATES/rnim-scene/src/scene.rs
echo
echo "## Encode formats"
grep -h 'pub enum\|pub fn' $CRATES/rnim-encode/src/lib.rs | head -30
} > $OUT
wc -l $OUT
