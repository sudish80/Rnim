//! The arena itself: allocation, family traversal and copying.

use crate::node::{MobjectKind, Node};
use rnim_core::error::{Result, RnimError};
use slotmap::{new_key_type, SlotMap};

new_key_type! {
    /// Copyable handle to a mobject in a [`MobjectTree`].
    pub struct MobjectId;
}

/// Arena holding mobjects and their family structure.
#[derive(Clone, Debug, Default)]
pub struct MobjectTree {
    pub(crate) nodes: SlotMap<MobjectId, Node>,
}

impl MobjectTree {
    /// Empty tree.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a node, returning its id.
    pub fn insert(&mut self, node: Node) -> MobjectId {
        self.nodes.insert(node)
    }

    /// Borrow a node.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] if `id` is not in this tree.
    pub fn get(&self, id: MobjectId) -> Result<&Node> {
        self.nodes.get(id).ok_or(RnimError::UnknownMobject)
    }

    /// Mutably borrow a node.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] if `id` is not in this tree.
    pub fn get_mut(&mut self, id: MobjectId) -> Result<&mut Node> {
        self.nodes.get_mut(id).ok_or(RnimError::UnknownMobject)
    }

    /// Whether `id` is live in this tree.
    pub fn contains(&self, id: MobjectId) -> bool {
        self.nodes.contains_key(id)
    }

    /// Number of live nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// True if there are no nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Borrow a node without a `Result`: a dead id yields an empty placeholder node named
    /// `<removed>` instead of panicking. Use [`MobjectTree::get`] to detect dead ids.
    pub fn node(&self, id: MobjectId) -> &Node {
        static EMPTY: std::sync::OnceLock<Node> = std::sync::OnceLock::new();
        self.nodes
            .get(id)
            .unwrap_or_else(|| EMPTY.get_or_init(|| Node::new(MobjectKind::Mobject, "<removed>")))
    }

    pub(crate) fn node_mut_opt(&mut self, id: MobjectId) -> Option<&mut Node> {
        self.nodes.get_mut(id)
    }

    /// Append `child` to `parent`'s submobjects (`Mobject.add`). Duplicates are ignored.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids; [`RnimError::InvalidArgument`] when adding a
    /// mobject to itself or to its own descendant.
    pub fn add(&mut self, parent: MobjectId, child: MobjectId) -> Result<()> {
        if !self.contains(child) {
            return Err(RnimError::UnknownMobject);
        }
        if parent == child || self.family(child).contains(&parent) {
            return Err(RnimError::InvalidArgument(
                "cannot add a mobject to itself or to one of its own submobjects".into(),
            ));
        }
        let p = self.get_mut(parent)?;
        if !p.children.contains(&child) {
            p.children.push(child);
        }
        Ok(())
    }

    /// Remove `child` from `parent`'s submobjects (it stays in the arena).
    pub fn remove_child(&mut self, parent: MobjectId, child: MobjectId) -> Result<()> {
        let p = self.get_mut(parent)?;
        if let Some(i) = p.children.iter().position(|&c| c == child) {
            p.children.remove(i);
            if p.kind == MobjectKind::VDict && i < p.keys.len() {
                p.keys.remove(i);
            }
        }
        Ok(())
    }

    /// Submobjects of `id`.
    pub fn children(&self, id: MobjectId) -> &[MobjectId] {
        &self.node(id).children
    }

    /// `id` followed by all descendants, depth first, without duplicates (`get_family`).
    pub fn family(&self, id: MobjectId) -> Vec<MobjectId> {
        let mut out = Vec::new();
        self.collect_family(id, &mut out);
        out
    }

    fn collect_family(&self, id: MobjectId, out: &mut Vec<MobjectId>) {
        if out.contains(&id) || !self.contains(id) {
            return;
        }
        out.push(id);
        for &c in &self.node(id).children {
            self.collect_family(c, out);
        }
    }

    /// Family members that have at least one point (`family_members_with_points`).
    pub fn family_members_with_points(&self, id: MobjectId) -> Vec<MobjectId> {
        self.family(id)
            .into_iter()
            .filter(|&m| !self.node(m).points.is_empty())
            .collect()
    }

    /// Delete `id` and all its descendants from the arena.
    pub fn delete_family(&mut self, id: MobjectId) {
        for m in self.family(id) {
            self.nodes.remove(m);
        }
    }

    /// Deep-copy `id` and its family inside this tree (`Mobject.copy`). The copy has no parent.
    /// Tip references are remapped to the copied tips; `target` and `saved_state` keep pointing
    /// at the originals, as Manim's shallow attribute copy does.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn copy(&mut self, id: MobjectId) -> Result<MobjectId> {
        let node = self.get(id)?.clone();
        let mut map: Vec<(MobjectId, MobjectId)> = Vec::new();
        let mut new_children = Vec::with_capacity(node.children.len());
        for &c in &node.children {
            let nc = self.copy(c)?;
            map.push((c, nc));
            new_children.push(nc);
        }
        let mut new = Node {
            children: new_children,
            ..node
        };
        remap_tips(&mut new, &map);
        Ok(self.insert(new))
    }

    /// Copy the family rooted at `src_id` of tree `src` into `self`, returning the new root.
    /// Ids that are only meaningful inside `src` (`target`, `saved_state`) are dropped.
    ///
    /// This is how builders are moved into a scene.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids in `src`.
    pub fn graft(&mut self, src: &MobjectTree, src_id: MobjectId) -> Result<MobjectId> {
        let node = src.get(src_id)?.clone();
        let mut map: Vec<(MobjectId, MobjectId)> = Vec::new();
        let mut new_children = Vec::with_capacity(node.children.len());
        for &c in &node.children {
            let nc = self.graft(src, c)?;
            map.push((c, nc));
            new_children.push(nc);
        }
        let mut new = Node {
            children: new_children,
            target: None,
            saved_state: None,
            ..node
        };
        remap_tips(&mut new, &map);
        Ok(self.insert(new))
    }

    /// The family of `roots` in draw order: stable-sorted by z-index (lower first), where a
    /// parent is drawn before its children, like Manim's `Camera.get_mobjects_to_display`.
    pub fn render_order(&self, roots: &[MobjectId]) -> Vec<MobjectId> {
        let mut all: Vec<MobjectId> = Vec::new();
        for &r in roots {
            for m in self.family(r) {
                if !all.contains(&m) {
                    all.push(m);
                }
            }
        }
        all.sort_by_key(|&m| self.node(m).z_index);
        all
    }
}

/// Point `tip`/`start_tip` at the copies of the tips after a family copy.
fn remap_tips(node: &mut Node, map: &[(MobjectId, MobjectId)]) {
    if let Some(t) = node.tipable.as_mut() {
        let find = |old: Option<MobjectId>| {
            old.and_then(|o| map.iter().find(|(a, _)| *a == o).map(|(_, b)| *b))
        };
        t.tip = find(t.tip);
        t.start_tip = find(t.start_tip);
    }
}
