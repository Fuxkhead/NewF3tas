//! Compact maps for the Vita's heap, with the hash map calls the code already makes.
//!
//! [`IdMap`]: FormID -> value as a list sorted by FormID once built or read back, instead
//! of a hash map (a 473 032-entry FormID -> signature map took 9 MiB of the Vita's heap
//! with Tale of Two Wastelands, twice over: `FormStore::sigs` and `GameData::sigs`).
//! Entries added after that (fixtures, a running game's forms) go to a small hash map
//! beside it. [`SigMap`] is the FormID -> signature one.
//!
//! [`EdidIndex`]: lower-case Editor ID -> FormID kept as 64-bit hashes of the IDs, not the
//! text (131 705 Editor IDs were 7 MiB of the Vita's heap; the text is in
//! `GameData::edid_of` already).

use crate::FormId;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct IdMap<V> {
    /// Sorted by FormID, no FormID twice.
    sorted: Vec<(FormId, V)>,
    /// Added since the last [`IdMap::compact`]; never a FormID that is in `sorted`.
    extra: HashMap<FormId, V>,
}

/// FormID -> record signature.
pub type SigMap = IdMap<[u8; 4]>;

impl<V> Default for IdMap<V> {
    fn default() -> Self {
        IdMap { sorted: Vec::new(), extra: HashMap::new() }
    }
}

impl<V> IdMap<V> {
    pub fn new() -> Self {
        IdMap::default()
    }

    fn find(&self, id: &FormId) -> Result<usize, usize> {
        self.sorted.binary_search_by_key(id, |e| e.0)
    }

    pub fn get(&self, id: &FormId) -> Option<&V> {
        if let Some(s) = self.extra.get(id) {
            return Some(s);
        }
        self.find(id).ok().map(|i| &self.sorted[i].1)
    }

    pub fn contains_key(&self, id: &FormId) -> bool {
        self.get(id).is_some()
    }

    /// Sets `id`'s value, returning the one it had.
    pub fn insert(&mut self, id: FormId, v: V) -> Option<V> {
        if let Ok(i) = self.find(&id) {
            return Some(std::mem::replace(&mut self.sorted[i].1, v));
        }
        self.extra.insert(id, v)
    }

    pub fn remove(&mut self, id: &FormId) -> Option<V> {
        if let Some(s) = self.extra.remove(id) {
            return Some(s);
        }
        let i = self.find(id).ok()?;
        Some(self.sorted.remove(i).1)
    }

    pub fn len(&self) -> usize {
        self.sorted.len() + self.extra.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sorted.is_empty() && self.extra.is_empty()
    }

    pub fn reserve(&mut self, n: usize) {
        self.extra.reserve(n);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&FormId, &V)> + '_ {
        self.sorted.iter().map(|(k, v)| (k, v)).chain(self.extra.iter())
    }

    pub fn keys(&self) -> impl Iterator<Item = &FormId> + '_ {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> + '_ {
        self.iter().map(|(_, v)| v)
    }

    /// Moves what was added into the sorted list (after a build: the hash map's memory
    /// goes).
    pub fn compact(&mut self) {
        if self.extra.is_empty() {
            return;
        }
        let extra = std::mem::take(&mut self.extra);
        self.sorted.extend(extra);
        self.sorted.sort_unstable_by_key(|e| e.0);
        self.sorted.shrink_to_fit();
    }
}

impl<V: Clone> IdMap<V> {
    /// Every entry, sorted by FormID.
    fn all_sorted(&self) -> Vec<(FormId, V)> {
        let mut v: Vec<(FormId, V)> = self.iter().map(|(k, s)| (*k, s.clone())).collect();
        v.sort_unstable_by_key(|e| e.0);
        v
    }
}

impl<'a, V> IntoIterator for &'a IdMap<V> {
    type Item = (&'a FormId, &'a V);
    type IntoIter = Box<dyn Iterator<Item = (&'a FormId, &'a V)> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

impl<V> FromIterator<(FormId, V)> for IdMap<V> {
    fn from_iter<I: IntoIterator<Item = (FormId, V)>>(it: I) -> Self {
        let mut m = IdMap::new();
        for (k, v) in it {
            m.insert(k, v);
        }
        m.compact();
        m
    }
}

/// Written as the sorted list; read back straight into it (no hash map on the Vita).
impl<V: fnv_snap::Snap + Clone> fnv_snap::Snap for IdMap<V> {
    fn put(&self, w: &mut Vec<u8>) {
        fnv_snap::Snap::put(&self.all_sorted(), w);
    }
    fn get(r: &mut fnv_snap::Reader) -> Result<Self, fnv_snap::Error> {
        let mut sorted = <Vec<(FormId, V)> as fnv_snap::Snap>::get(r)?;
        // Written sorted; sorted again in case an older writer did not.
        if !sorted.windows(2).all(|w| w[0].0 < w[1].0) {
            sorted.sort_by_key(|e| e.0);
            sorted.dedup_by_key(|e| e.0);
        }
        sorted.shrink_to_fit();
        Ok(IdMap { sorted, extra: HashMap::new() })
    }
}

/// A 64-bit FNV-1a hash of `s`'s bytes.
pub fn text_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Lower-case Editor ID -> FormID, by the ID's [`text_hash`]. The keys given are used as
/// they are (callers lower-case them, as for the hash map this replaces). Two Editor IDs
/// meeting on one hash among a few hundred thousand is not to be expected (about one
/// chance in a billion); a second key with an existing hash counts as the same key.
#[derive(Clone, Debug, Default)]
pub struct EdidIndex {
    /// Sorted, no hash twice; `ids[i]` is `hashes[i]`'s form.
    hashes: Vec<u64>,
    ids: Vec<FormId>,
    /// Added since the last [`EdidIndex::compact`]; never a hash that is in `hashes`.
    extra: HashMap<u64, FormId>,
}

impl EdidIndex {
    pub fn new() -> EdidIndex {
        EdidIndex::default()
    }

    fn find(&self, h: u64) -> Option<usize> {
        self.hashes.binary_search(&h).ok()
    }

    pub fn get(&self, key: &str) -> Option<&FormId> {
        let h = text_hash(key);
        if let Some(f) = self.extra.get(&h) {
            return Some(f);
        }
        self.find(h).map(|i| &self.ids[i])
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Sets `key`'s form, returning the one it had.
    pub fn insert(&mut self, key: impl AsRef<str>, id: FormId) -> Option<FormId> {
        let h = text_hash(key.as_ref());
        if let Some(i) = self.find(h) {
            return Some(std::mem::replace(&mut self.ids[i], id));
        }
        self.extra.insert(h, id)
    }

    /// Sets `key`'s form unless it has one (the hash map's `entry(key).or_insert(id)`).
    pub fn insert_if_absent(&mut self, key: &str, id: FormId) {
        if !self.contains_key(key) {
            self.extra.insert(text_hash(key), id);
        }
    }

    pub fn len(&self) -> usize {
        self.hashes.len() + self.extra.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hashes.is_empty() && self.extra.is_empty()
    }

    /// Moves what was added into the sorted lists.
    pub fn compact(&mut self) {
        if self.extra.is_empty() {
            return;
        }
        let mut all: Vec<(u64, FormId)> = self.pairs();
        all.sort_unstable_by_key(|e| e.0);
        self.hashes = all.iter().map(|e| e.0).collect();
        self.ids = all.iter().map(|e| e.1).collect();
        self.extra = HashMap::new();
    }

    fn pairs(&self) -> Vec<(u64, FormId)> {
        self.hashes.iter().copied().zip(self.ids.iter().copied()).chain(self.extra.iter().map(|(&h, &f)| (h, f))).collect()
    }
}

impl fnv_snap::Snap for EdidIndex {
    fn put(&self, w: &mut Vec<u8>) {
        let mut all = self.pairs();
        all.sort_unstable_by_key(|e| e.0);
        let hashes: Vec<u64> = all.iter().map(|e| e.0).collect();
        let ids: Vec<FormId> = all.iter().map(|e| e.1).collect();
        fnv_snap::Snap::put(&hashes, w);
        fnv_snap::Snap::put(&ids, w);
    }
    fn get(r: &mut fnv_snap::Reader) -> Result<Self, fnv_snap::Error> {
        let mut hashes = <Vec<u64> as fnv_snap::Snap>::get(r)?;
        let mut ids = <Vec<FormId> as fnv_snap::Snap>::get(r)?;
        hashes.shrink_to_fit();
        ids.shrink_to_fit();
        let mut e = EdidIndex { hashes, ids, extra: HashMap::new() };
        if e.hashes.len() != e.ids.len() || !e.hashes.windows(2).all(|w| w[0] < w[1]) {
            // Not as written: rebuild it from its pairs.
            let pairs: Vec<(u64, FormId)> = e.hashes.iter().copied().zip(e.ids.iter().copied()).collect();
            e = EdidIndex { hashes: Vec::new(), ids: Vec::new(), extra: pairs.into_iter().collect() };
            e.compact();
        }
        Ok(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sig_map_behaves_as_a_map_and_survives_a_snapshot() {
        let mut m = SigMap::new();
        assert_eq!(m.insert(FormId(5), *b"WEAP"), None);
        m.insert(FormId(2), *b"ARMO");
        m.compact();
        m.insert(FormId(9), *b"NPC_");
        assert_eq!(m.insert(FormId(5), *b"MISC"), Some(*b"WEAP"));
        assert_eq!(m.get(&FormId(5)), Some(b"MISC"));
        assert_eq!(m.get(&FormId(9)), Some(b"NPC_"));
        assert!(!m.contains_key(&FormId(3)));
        assert_eq!(m.len(), 3);
        let back: SigMap = fnv_snap::from_slice(&fnv_snap::to_vec(&m)).unwrap();
        assert_eq!(back.all_sorted(), m.all_sorted());
        assert_eq!(back.get(&FormId(2)), Some(b"ARMO"));
        assert_eq!(m.remove(&FormId(2)), Some(*b"ARMO"));
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn string_values_and_edid_index() {
        let mut names: IdMap<String> = IdMap::new();
        names.insert(FormId(7), "GSDocMitchell".into());
        names.compact();
        assert_eq!(names.get(&FormId(7)).cloned(), Some("GSDocMitchell".to_string()));
        let back: IdMap<String> = fnv_snap::from_slice(&fnv_snap::to_vec(&names)).unwrap();
        assert_eq!(back.get(&FormId(7)).map(String::as_str), Some("GSDocMitchell"));

        let mut e = EdidIndex::new();
        e.insert_if_absent("gsdocmitchell", FormId(7));
        e.insert_if_absent("gsdocmitchell", FormId(8));
        e.compact();
        e.insert("playerref", FormId(0x14));
        assert_eq!(e.get("gsdocmitchell"), Some(&FormId(7)));
        assert_eq!(e.get("playerref"), Some(&FormId(0x14)));
        assert_eq!(e.get("nothing"), None);
        let back: EdidIndex = fnv_snap::from_slice(&fnv_snap::to_vec(&e)).unwrap();
        assert_eq!(back.get("playerref"), Some(&FormId(0x14)));
        assert_eq!(back.len(), 2);
    }
}
