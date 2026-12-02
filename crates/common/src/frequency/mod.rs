//! Generic frequency counting, sorting, and top-N selection utilities.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::Hash;

/// Order in which frequency entries are sorted by count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Count sorting has a fixed two-direction ordering"
)]
pub enum SortOrder {
    /// Highest frequency first, breaking ties by item in ascending order.
    #[default]
    Descending,
    /// Lowest frequency first, breaking ties by item in ascending order.
    Ascending,
}

/// Counts occurrences of items yielded by `items` and returns a [`Frequency`] table.
#[must_use]
pub fn count<I>(items: I) -> Frequency<I::Item>
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    Frequency::from_items(items)
}

/// Frequency table tracking how many times each distinct item appears.
#[derive(Debug, Clone)]
pub struct Frequency<T> {
    counts: HashMap<T, usize>,
}

impl<T> Default for Frequency<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> PartialEq for Frequency<T>
where
    T: Eq + Hash,
{
    fn eq(&self, other: &Self) -> bool {
        self.counts == other.counts
    }
}

impl<T> Eq for Frequency<T> where T: Eq + Hash {}

impl<T> From<HashMap<T, usize>> for Frequency<T>
where
    T: Eq + Hash,
{
    fn from(counts: HashMap<T, usize>) -> Self {
        Self::from_map(counts)
    }
}

impl<T> FromIterator<T> for Frequency<T>
where
    T: Eq + Hash,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        Self::from_items(iter)
    }
}

impl<T> Extend<T> for Frequency<T>
where
    T: Eq + Hash,
{
    fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = T>,
    {
        for item in iter {
            self.add(item);
        }
    }
}

impl<T> Frequency<T> {
    /// Creates an empty frequency table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    /// Creates a frequency table by counting every item yielded by `items`.
    #[must_use]
    pub fn from_items<I>(items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Eq + Hash,
    {
        let mut frequency = Self::new();
        frequency.extend(items);
        frequency
    }

    /// Creates a frequency table from an existing map, discarding any zero-count entries.
    #[must_use]
    pub fn from_map(mut counts: HashMap<T, usize>) -> Self
    where
        T: Eq + Hash,
    {
        counts.retain(|_, count| *count > 0);
        Self { counts }
    }

    /// Increments the frequency of `item` by one.
    pub fn add(&mut self, item: T)
    where
        T: Eq + Hash,
    {
        self.add_count(item, 1);
    }

    /// Adds `amount` to the frequency of `item`, saturating at `usize::MAX`.
    ///
    /// A zero `amount` leaves the table unchanged.
    pub fn add_count(&mut self, item: T, amount: usize)
    where
        T: Eq + Hash,
    {
        if amount == 0 {
            return;
        }
        self.counts
            .entry(item)
            .and_modify(|count| *count = count.saturating_add(amount))
            .or_insert(amount);
    }

    /// Merges all counts from `other` into `self`, saturating at `usize::MAX`.
    pub fn merge(&mut self, other: Self)
    where
        T: Eq + Hash,
    {
        #[expect(
            clippy::iter_over_hash_type,
            reason = "Merging counts into another map is commutative and order-independent"
        )]
        for (item, amount) in other.counts {
            self.add_count(item, amount);
        }
    }

    /// Returns the recorded frequency of `item`, or `0` if `item` is absent.
    #[must_use]
    pub fn count<Q>(&self, item: &Q) -> usize
    where
        T: Borrow<Q> + Eq + Hash,
        Q: Hash + Eq + ?Sized,
    {
        self.counts.get(item).copied().unwrap_or(0)
    }

    /// Returns whether `item` has a non-zero frequency in the table.
    #[must_use]
    pub fn contains<Q>(&self, item: &Q) -> bool
    where
        T: Borrow<Q> + Eq + Hash,
        Q: Hash + Eq + ?Sized,
    {
        self.counts.contains_key(item)
    }

    /// Returns the number of distinct items in the table.
    #[must_use]
    pub fn len(&self) -> usize {
        self.counts.len()
    }

    /// Returns whether the table contains no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// Returns the total number of counted occurrences across all items, saturating at `usize::MAX`.
    #[must_use]
    pub fn total(&self) -> usize {
        self.counts
            .values()
            .copied()
            .fold(0_usize, usize::saturating_add)
    }

    /// Borrows the underlying frequency map.
    #[must_use]
    pub fn as_map(&self) -> &HashMap<T, usize> {
        &self.counts
    }

    /// Consumes the frequency table and returns the underlying frequency map.
    #[must_use]
    pub fn into_map(self) -> HashMap<T, usize> {
        self.counts
    }

    /// Returns all entries sorted from highest to lowest frequency, breaking ties by item in ascending order.
    #[must_use]
    pub fn sorted(&self) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        self.sorted_with(SortOrder::Descending)
    }

    /// Returns all entries sorted according to `order`, breaking ties by item in ascending order.
    #[must_use]
    pub fn sorted_with(&self, order: SortOrder) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        let mut entries = self.borrowed_entries();
        match order {
            SortOrder::Descending => entries.sort_by_key(|&(item, amount)| (Reverse(amount), item)),
            SortOrder::Ascending => entries.sort_by_key(|&(item, amount)| (amount, item)),
        }
        entries
    }

    /// Returns all entries sorted using `compare`.
    #[must_use]
    pub fn sorted_by<F>(&self, mut compare: F) -> Vec<(&T, usize)>
    where
        F: FnMut((&T, usize), (&T, usize)) -> Ordering,
    {
        let mut entries = self.borrowed_entries();
        entries.sort_by(|&left, &right| compare(left, right));
        entries
    }

    /// Consumes the table and returns all entries sorted from highest to lowest frequency, breaking ties by item in ascending order.
    #[must_use]
    pub fn into_sorted(self) -> Vec<(T, usize)>
    where
        T: Ord,
    {
        self.into_sorted_with(SortOrder::Descending)
    }

    /// Consumes the table and returns all entries sorted according to `order`, breaking ties by item in ascending order.
    #[must_use]
    pub fn into_sorted_with(self, order: SortOrder) -> Vec<(T, usize)>
    where
        T: Ord,
    {
        self.into_sorted_by(|(left_item, left_count), (right_item, right_count)| {
            compare_entries(left_item, *left_count, right_item, *right_count, order)
        })
    }

    /// Consumes the table and returns all entries sorted using `compare`.
    #[must_use]
    pub fn into_sorted_by<F>(self, mut compare: F) -> Vec<(T, usize)>
    where
        F: FnMut(&(T, usize), &(T, usize)) -> Ordering,
    {
        let mut entries: Vec<(T, usize)> = self.counts.into_iter().collect();
        entries.sort_by(|left, right| compare(left, right));
        entries
    }

    /// Returns up to `limit` most frequent entries, sorted descending by count with ties broken by item in ascending order.
    #[must_use]
    pub fn top_n(&self, limit: usize) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        self.select_borrowed(limit, SortOrder::Descending)
    }

    /// Returns up to `limit` least frequent entries, sorted ascending by count with ties broken by item in ascending order.
    #[must_use]
    pub fn bottom_n(&self, limit: usize) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        self.select_borrowed(limit, SortOrder::Ascending)
    }

    /// Consumes the table and returns up to `limit` most frequent entries, sorted descending by count with ties broken by item in ascending order.
    #[must_use]
    pub fn into_top_n(self, limit: usize) -> Vec<(T, usize)>
    where
        T: Ord,
    {
        self.select_owned(limit, SortOrder::Descending)
    }

    /// Consumes the table and returns up to `limit` least frequent entries, sorted ascending by count with ties broken by item in ascending order.
    #[must_use]
    pub fn into_bottom_n(self, limit: usize) -> Vec<(T, usize)>
    where
        T: Ord,
    {
        self.select_owned(limit, SortOrder::Ascending)
    }

    /// Returns the single most frequent entry, breaking ties by item in ascending order.
    #[must_use]
    pub fn most_common(&self) -> Option<(&T, usize)>
    where
        T: Ord,
    {
        self.counts
            .iter()
            .map(|(item, &amount)| (item, amount))
            .min_by_key(|&(item, amount)| (Reverse(amount), item))
    }

    /// Returns the single least frequent entry, breaking ties by item in ascending order.
    #[must_use]
    pub fn least_common(&self) -> Option<(&T, usize)>
    where
        T: Ord,
    {
        self.counts
            .iter()
            .map(|(item, &amount)| (item, amount))
            .min_by_key(|&(item, amount)| (amount, item))
    }

    fn borrowed_entries(&self) -> Vec<(&T, usize)> {
        self.counts
            .iter()
            .map(|(item, &amount)| (item, amount))
            .collect()
    }

    fn select_borrowed(&self, limit: usize, order: SortOrder) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        take_sorted(
            self.borrowed_entries(),
            limit,
            |&(left_item, left_count), &(right_item, right_count)| {
                compare_entries(left_item, left_count, right_item, right_count, order)
            },
        )
    }

    fn select_owned(self, limit: usize, order: SortOrder) -> Vec<(T, usize)>
    where
        T: Ord,
    {
        let entries: Vec<(T, usize)> = self.counts.into_iter().collect();
        take_sorted(
            entries,
            limit,
            |(left_item, left_count), (right_item, right_count)| {
                compare_entries(left_item, *left_count, right_item, *right_count, order)
            },
        )
    }
}

fn compare_entries<T: Ord>(
    left_item: &T,
    left_count: usize,
    right_item: &T,
    right_count: usize,
    order: SortOrder,
) -> Ordering {
    match order {
        SortOrder::Descending => {
            (Reverse(left_count), left_item).cmp(&(Reverse(right_count), right_item))
        }
        SortOrder::Ascending => (left_count, left_item).cmp(&(right_count, right_item)),
    }
}

fn take_sorted<E, F>(mut entries: Vec<E>, limit: usize, mut compare: F) -> Vec<E>
where
    F: FnMut(&E, &E) -> Ordering,
{
    if limit == 0 || entries.is_empty() {
        return Vec::new();
    }
    if limit < entries.len() {
        entries.select_nth_unstable_by(limit, &mut compare);
        entries.truncate(limit);
    }
    entries.sort_by(compare);
    entries
}

#[cfg(test)]
mod tests;
