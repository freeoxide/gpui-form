//! Dense touched-field bitset keyed by declaration-order field index.
//! Form-agnostic: the caller (generated `<Name>FormState` facade or
//! application code) supplies the path-to-index mapping and the size.

/// Dense bitset of touched/visited fields, keyed by declaration-order
/// index, plus a set of fully-qualified nested [`FieldPath`]s for
/// per-item paths (e.g. `contacts.1.email`) that have no declaration-order
/// index. Unknown indices are a no-op on every mutator and `false` on
/// every query.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TouchedFields {
    bits: Box<[u64]>,
    field_count: usize,
    nested_paths: std::collections::BTreeSet<crate::FieldPath>,
}

impl TouchedFields {
    /// Create a bitset sized for `field_count` fields, all untouched.
    ///
    /// Typically called with `<Name>FormPath::FIELD_COUNT`.
    pub fn new(field_count: usize) -> Self {
        let words = field_count.div_ceil(u64::BITS as usize);
        Self {
            bits: vec![0u64; words].into_boxed_slice(),
            field_count,
            nested_paths: std::collections::BTreeSet::new(),
        }
    }

    pub fn field_count(&self) -> usize {
        self.field_count
    }

    /// Mark the field at `index` as touched. Unknown indices are a no-op.
    pub fn touch_index(&mut self, index: usize) {
        if let Some(bit) = self.bit_mask(index) {
            self.bits[index / u64::BITS as usize] |= bit;
        }
    }

    /// Whether the field at `index` is touched. Unknown indices are `false`.
    pub fn is_touched_index(&self, index: usize) -> bool {
        match self.bit_mask(index) {
            Some(bit) => self.bits[index / u64::BITS as usize] & bit != 0,
            None => false,
        }
    }

    /// Clear the touched flag for `index`. Unknown indices are a no-op.
    pub fn clear_index(&mut self, index: usize) {
        if let Some(bit) = self.bit_mask(index) {
            self.bits[index / u64::BITS as usize] &= !bit;
        }
    }

    pub fn clear_all(&mut self) {
        for word in self.bits.iter_mut() {
            *word = 0;
        }
        self.nested_paths.clear();
    }

    /// Iterate touched indices in ascending order.
    pub fn touched_indices(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.field_count).filter(|&index| self.is_touched_index(index))
    }

    /// Number of touched entries: root indices plus nested/item paths.
    ///
    /// This matches `touched_indices().count() + nested_paths.len()`
    /// (and the facade's `touched_fields().len()`), so a nested-only
    /// touch reports 1, consistent with `is_any_touched()`.
    pub fn touched_count(&self) -> usize {
        let roots: usize = self
            .bits
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum();
        roots + self.nested_paths.len()
    }

    pub fn is_any_touched(&self) -> bool {
        self.bits.iter().any(|word| *word != 0) || !self.nested_paths.is_empty()
    }

    /// Mark a nested [`crate::FieldPath`] (e.g. `contacts.1.email`) as
    /// touched.
    pub fn touch_path(&mut self, path: crate::FieldPath) {
        self.nested_paths.insert(path);
    }

    /// Clear a nested path; returns whether the path was present.
    pub fn clear_path(&mut self, path: &crate::FieldPath) -> bool {
        self.nested_paths.remove(path)
    }

    /// Whether a nested path is touched.
    pub fn is_touched_path(&self, path: &crate::FieldPath) -> bool {
        self.nested_paths.contains(path)
    }

    /// Iterate touched nested paths in sorted order.
    pub fn touched_paths(&self) -> impl Iterator<Item = &crate::FieldPath> + '_ {
        self.nested_paths.iter()
    }

    /// Remove every nested path whose first segment is
    /// `PathSegment::Name(field_name)`.
    pub fn clear_paths_with_prefix(&mut self, field_name: &str) {
        self.nested_paths.retain(|path| {
            path.segments()
                .first()
                .and_then(crate::PathSegment::as_name)
                != Some(field_name)
        });
    }

    /// A list item was inserted at `index` for `field_name`: nested paths
    /// at `index` or later shift up by one.
    ///
    /// Only top-level `[Name(field_name), Index(i), ...]` paths are
    /// remapped (the generated facade's paths have this shape); an
    /// out-of-range index saturates at `usize::MAX` instead of overflowing.
    pub fn on_list_insert(&mut self, field_name: &str, index: usize) {
        self.remap_list_index(field_name, |idx| {
            if idx >= index {
                Some(idx.saturating_add(1))
            } else {
                Some(idx)
            }
        });
    }

    /// A list item was removed at `index` for `field_name`: nested paths
    /// at `index` are dropped, later indices shift down by one.
    pub fn on_list_remove(&mut self, field_name: &str, index: usize) {
        self.remap_list_index(field_name, |idx| {
            if idx == index {
                None
            } else if idx > index {
                Some(idx - 1)
            } else {
                Some(idx)
            }
        });
    }

    /// A list item moved `from` -> `to` for `field_name`, matching
    /// `Vec::remove(from)` then `Vec::insert(to, elem)`.
    pub fn on_list_move(&mut self, field_name: &str, from: usize, to: usize) {
        self.remap_list_index(field_name, |idx| {
            if from == to {
                Some(idx)
            } else if idx == from {
                Some(to)
            } else if from < to && (from + 1..=to).contains(&idx) {
                Some(idx - 1)
            } else if from > to && (to..from).contains(&idx) {
                Some(idx + 1)
            } else {
                Some(idx)
            }
        });
    }

    /// Two list items were swapped for `field_name`.
    pub fn on_list_swap(&mut self, field_name: &str, a: usize, b: usize) {
        self.remap_list_index(field_name, |idx| {
            if a == b {
                Some(idx)
            } else if idx == a {
                Some(b)
            } else if idx == b {
                Some(a)
            } else {
                Some(idx)
            }
        });
    }

    fn remap_list_index(&mut self, field_name: &str, remap: impl Fn(usize) -> Option<usize>) {
        let old = std::mem::take(&mut self.nested_paths);
        self.nested_paths = old
            .into_iter()
            .filter_map(|path| remapped_list_path(path, field_name, &remap))
            .collect();
    }

    fn bit_mask(&self, index: usize) -> Option<u64> {
        if index >= self.field_count {
            return None;
        }
        Some(1u64 << (index % u64::BITS as usize))
    }
}

/// Rewrite the second segment of `path` when it is
/// `[Name(field_name), Index(idx), ..]`; `remap` returning `None` drops
/// the path. Paths that do not match are returned unchanged.
fn remapped_list_path(
    path: crate::FieldPath,
    field_name: &str,
    remap: &impl Fn(usize) -> Option<usize>,
) -> Option<crate::FieldPath> {
    let segments = path.segments();
    let [first, crate::PathSegment::Index(idx), ..] = segments else {
        return Some(path);
    };
    if first.as_name() != Some(field_name) {
        return Some(path);
    }
    let new_idx = remap(*idx)?;
    let mut rewritten: Vec<crate::PathSegment> = segments.to_vec();
    rewritten[1] = crate::PathSegment::Index(new_idx);
    Some(crate::FieldPath::from_segments(&rewritten))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_starts_untouched() {
        let touched = TouchedFields::new(4);
        assert_eq!(touched.field_count(), 4);
        assert!(!touched.is_any_touched());
        assert_eq!(touched.touched_count(), 0);
        assert_eq!(touched.touched_indices().count(), 0);
    }

    #[test]
    fn touch_and_query_single_index() {
        let mut touched = TouchedFields::new(4);
        touched.touch_index(2);
        assert!(touched.is_touched_index(2));
        assert!(!touched.is_touched_index(0));
        assert!(!touched.is_touched_index(1));
        assert!(!touched.is_touched_index(3));
        assert!(touched.is_any_touched());
        assert_eq!(touched.touched_count(), 1);
    }

    #[test]
    fn clear_index_removes_only_that_index() {
        let mut touched = TouchedFields::new(4);
        touched.touch_index(0);
        touched.touch_index(3);
        touched.clear_index(0);
        assert!(!touched.is_touched_index(0));
        assert!(touched.is_touched_index(3));
    }

    #[test]
    fn clear_all_removes_every_index() {
        let mut touched = TouchedFields::new(9);
        touched.touch_index(0);
        touched.touch_index(5);
        touched.touch_index(8);
        touched.clear_all();
        assert!(!touched.is_any_touched());
        assert_eq!(touched.touched_count(), 0);
    }

    #[test]
    fn touched_indices_iterate_in_ascending_order() {
        let mut touched = TouchedFields::new(70);
        touched.touch_index(69);
        touched.touch_index(0);
        touched.touch_index(33);
        assert_eq!(
            touched.touched_indices().collect::<Vec<_>>(),
            vec![0, 33, 69]
        );
        assert_eq!(touched.touched_count(), 3);
    }

    #[test]
    fn indices_span_word_boundaries() {
        let mut touched = TouchedFields::new(130);
        touched.touch_index(63);
        touched.touch_index(64);
        touched.touch_index(129);
        assert!(touched.is_touched_index(63));
        assert!(touched.is_touched_index(64));
        assert!(touched.is_touched_index(129));
        assert_eq!(touched.touched_count(), 3);
    }

    #[test]
    fn unknown_indices_are_no_ops() {
        let mut touched = TouchedFields::new(3);
        touched.touch_index(3);
        touched.touch_index(100);
        assert!(!touched.is_any_touched());
        assert!(!touched.is_touched_index(3));
        assert!(!touched.is_touched_index(100));
        touched.clear_index(9);
    }

    #[test]
    fn zero_fields_is_valid_and_inert() {
        let mut touched = TouchedFields::new(0);
        assert_eq!(touched.field_count(), 0);
        assert!(!touched.is_any_touched());
        touched.touch_index(0);
        assert!(!touched.is_touched_index(0));
        touched.clear_all();
        assert!(!touched.is_any_touched());
    }

    #[test]
    fn default_is_empty_and_untouched() {
        let touched = TouchedFields::default();
        assert_eq!(touched.field_count(), 0);
        assert!(!touched.is_any_touched());
    }

    #[test]
    fn clones_are_independent() {
        let mut touched = TouchedFields::new(2);
        touched.touch_index(1);
        let mut copy = touched.clone();
        copy.clear_index(1);
        assert!(touched.is_touched_index(1));
        assert!(!copy.is_touched_index(1));
        copy.touch_index(0);
        assert!(!touched.is_touched_index(0));
    }

    fn nested(field: &'static str, idx: usize, leaf: &'static str) -> crate::FieldPath {
        crate::FieldPath::from_segments(&[
            crate::PathSegment::Name(field),
            crate::PathSegment::Index(idx),
            crate::PathSegment::Name(leaf),
        ])
    }

    fn rendered(touched: &TouchedFields) -> Vec<String> {
        touched.touched_paths().map(ToString::to_string).collect()
    }

    #[test]
    fn touch_path_marks_nested_path_touched() {
        let mut touched = TouchedFields::new(2);
        let path = nested("contacts", 1, "email");
        assert!(!touched.is_touched_path(&path));
        touched.touch_path(path.clone());
        assert!(touched.is_touched_path(&path));
        assert!(touched.is_any_touched());
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
        assert!(touched.clear_path(&path));
        assert!(!touched.is_touched_path(&path));
        assert!(!touched.clear_path(&path));
        assert!(!touched.is_any_touched());
    }

    #[test]
    fn touched_paths_iterate_in_sorted_order() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 2, "email"));
        touched.touch_path(nested("contacts", 0, "name"));
        touched.touch_path(nested("contacts", 1, "email"));
        touched.touch_path(nested("contacts", 1, "email"));
        assert_eq!(
            rendered(&touched),
            vec!["contacts.0.name", "contacts.1.email", "contacts.2.email"]
        );
    }

    #[test]
    fn clear_all_clears_bits_and_nested_paths() {
        let mut touched = TouchedFields::new(4);
        touched.touch_index(1);
        touched.touch_path(nested("contacts", 0, "email"));
        touched.clear_all();
        assert!(!touched.is_any_touched());
        assert_eq!(touched.touched_count(), 0);
        assert_eq!(rendered(&touched), Vec::<String>::new());
    }

    #[test]
    fn clear_paths_with_prefix_removes_only_matching_field() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 0, "email"));
        touched.touch_path(nested("contacts", 3, "name"));
        touched.touch_path(nested("tags", 0, "label"));
        touched.touch_path(crate::FieldPath::new(&["contacts"]));
        touched.clear_paths_with_prefix("contacts");
        assert_eq!(rendered(&touched), vec!["tags.0.label"]);
        touched.clear_paths_with_prefix("missing");
        assert_eq!(rendered(&touched), vec!["tags.0.label"]);
    }

    #[test]
    fn on_list_insert_shifts_indices_at_and_after_insertion() {
        let mut touched = TouchedFields::new(0);
        for idx in [0usize, 1, 2] {
            touched.touch_path(nested("contacts", idx, "email"));
        }
        touched.touch_path(nested("tags", 1, "label"));
        touched.on_list_insert("contacts", 1);
        assert_eq!(
            rendered(&touched),
            vec![
                "contacts.0.email",
                "contacts.2.email",
                "contacts.3.email",
                "tags.1.label"
            ]
        );
    }

    #[test]
    fn on_list_insert_at_end_leaves_existing_paths_unchanged() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 0, "email"));
        touched.on_list_insert("contacts", 1);
        assert_eq!(rendered(&touched), vec!["contacts.0.email"]);
    }

    #[test]
    fn on_list_remove_drops_removed_and_shifts_later_indices() {
        let mut touched = TouchedFields::new(0);
        for idx in [0usize, 1, 2, 3] {
            touched.touch_path(nested("contacts", idx, "email"));
        }
        touched.on_list_remove("contacts", 1);
        assert_eq!(
            rendered(&touched),
            vec!["contacts.0.email", "contacts.1.email", "contacts.2.email"]
        );
        assert!(!touched.is_touched_path(&nested("contacts", 3, "email")));
    }

    #[test]
    fn on_list_move_forward_matches_remove_then_insert() {
        // Distinguish by leaf to prove the moved element lands at `to`.
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 0, "a"));
        touched.touch_path(nested("contacts", 1, "b"));
        touched.touch_path(nested("contacts", 2, "c"));
        touched.touch_path(nested("contacts", 3, "d"));
        touched.on_list_move("contacts", 0, 2);
        assert_eq!(
            rendered(&touched),
            vec![
                "contacts.0.b",
                "contacts.1.c",
                "contacts.2.a",
                "contacts.3.d"
            ]
        );
    }

    #[test]
    fn on_list_move_backward_matches_remove_then_insert() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 0, "a"));
        touched.touch_path(nested("contacts", 1, "b"));
        touched.touch_path(nested("contacts", 2, "c"));
        touched.touch_path(nested("contacts", 3, "d"));
        touched.on_list_move("contacts", 3, 0);
        assert_eq!(
            rendered(&touched),
            vec![
                "contacts.0.d",
                "contacts.1.a",
                "contacts.2.b",
                "contacts.3.c"
            ]
        );
    }

    #[test]
    fn on_list_move_same_index_is_no_op() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 1, "email"));
        touched.on_list_move("contacts", 1, 1);
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
    }

    #[test]
    fn on_list_swap_exchanges_indices_and_same_index_is_no_op() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 0, "a"));
        touched.touch_path(nested("contacts", 1, "b"));
        touched.touch_path(nested("contacts", 2, "c"));
        touched.on_list_swap("contacts", 0, 2);
        assert_eq!(
            rendered(&touched),
            vec!["contacts.0.c", "contacts.1.b", "contacts.2.a"]
        );
        touched.on_list_swap("contacts", 1, 1);
        assert_eq!(
            rendered(&touched),
            vec!["contacts.0.c", "contacts.1.b", "contacts.2.a"]
        );
    }

    #[test]
    fn structural_helpers_leave_non_list_paths_unchanged() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(crate::FieldPath::new(&["contacts", "email"]));
        touched.touch_path(crate::FieldPath::new(&["contacts"]));
        touched.touch_path(nested("other", 1, "email"));
        touched.on_list_insert("contacts", 0);
        touched.on_list_remove("contacts", 0);
        touched.on_list_move("contacts", 0, 1);
        touched.on_list_swap("contacts", 0, 1);
        assert_eq!(
            rendered(&touched),
            vec!["contacts", "contacts.email", "other.1.email"]
        );
    }

    #[test]
    fn nested_paths_survive_clone_independently() {
        let mut touched = TouchedFields::new(1);
        touched.touch_path(nested("contacts", 1, "email"));
        let mut copy = touched.clone();
        copy.clear_path(&nested("contacts", 1, "email"));
        assert!(touched.is_touched_path(&nested("contacts", 1, "email")));
        assert!(!copy.is_touched_path(&nested("contacts", 1, "email")));
    }

    #[test]
    fn nested_only_touched_counts_as_one() {
        let mut touched = TouchedFields::new(2);
        touched.touch_path(nested("contacts", 1, "email"));
        assert!(touched.is_any_touched());
        assert_eq!(touched.touched_count(), 1);
        touched.touch_index(0);
        assert_eq!(touched.touched_count(), 2);
    }

    #[test]
    fn on_list_insert_at_usize_max_does_not_overflow() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", usize::MAX, "email"));
        touched.touch_path(nested("contacts", 0, "email"));
        touched.on_list_insert("contacts", usize::MAX);
        assert!(touched.is_touched_path(&nested("contacts", usize::MAX, "email")));
        assert!(touched.is_touched_path(&nested("contacts", 0, "email")));
        touched.on_list_insert("contacts", 0);
        assert!(touched.is_touched_path(&nested("contacts", 1, "email")));
        assert_eq!(touched.touched_count(), 2);
    }

    #[test]
    fn list_remappers_out_of_range_are_no_ops_or_saturating() {
        let mut touched = TouchedFields::new(0);
        touched.touch_path(nested("contacts", 1, "email"));
        touched.on_list_remove("contacts", 99);
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
        touched.on_list_swap("contacts", 88, 99);
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
        touched.on_list_move("contacts", 88, 99);
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
        touched.on_list_insert("contacts", usize::MAX);
        assert_eq!(rendered(&touched), vec!["contacts.1.email"]);
    }

    #[test]
    fn equality_is_by_bitset_content() {
        let mut a = TouchedFields::new(4);
        let mut b = TouchedFields::new(4);
        assert_eq!(a, b);
        a.touch_index(1);
        assert_ne!(a, b);
        b.touch_index(1);
        assert_eq!(a, b);
    }
}
