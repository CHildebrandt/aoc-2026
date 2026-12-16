use std::{
    borrow::Borrow,
    collections::{HashMap, HashSet, VecDeque, hash_map::Keys},
    hash::Hash,
    ops::Index,
    str::Lines,
};

use itertools::Itertools;

#[derive(Default, Debug)]
pub struct Graph<T> {
    pub map: HashMap<T, HashSet<T>>,
}

impl<T> Graph<T> {
    pub fn empty() -> Self {
        Self {
            map: Default::default(),
        }
    }
}

impl<T> Graph<T> {
    pub fn iter(&self) -> impl Iterator<Item = (&T, &HashSet<T>)> {
        self.map.iter()
    }

    pub fn into_iter(self) -> impl Iterator<Item = (T, HashSet<T>)> {
        self.map.into_iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&T, &mut HashSet<T>)> {
        self.map.iter_mut()
    }

    pub fn keys(&self) -> Keys<'_, T, HashSet<T>> {
        self.map.keys()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }
}

impl<T: Eq + Hash> Graph<T> {
    pub fn get<B: Borrow<T>>(&self, key: B) -> Option<&HashSet<T>> {
        self.map.get(key.borrow())
    }

    pub fn get_mut<B: Borrow<T>>(&mut self, key: B) -> Option<&mut HashSet<T>> {
        self.map.get_mut(key.borrow())
    }

    pub fn remove_connection(&mut self, a: &T, b: &T) {
        if let Some(neighbors) = self.map.get_mut(a) {
            neighbors.remove(b);
        }
        if let Some(neighbors) = self.map.get_mut(b) {
            neighbors.remove(a);
        }
    }

    pub fn is_connected(&self, a: &T, b: &T) -> bool {
        if let Some(neighbors) = self.map.get(a) {
            neighbors.contains(b)
        } else {
            false
        }
    }

    pub fn neighbors(&self, node: &T) -> Option<&HashSet<T>> {
        self.map.get(node)
    }

    pub fn neighbors_mut(&mut self, node: &T) -> Option<&mut HashSet<T>> {
        self.map.get_mut(node)
    }

    pub fn iter_neighbors(&self, node: &T) -> Option<impl Iterator<Item = &T>> {
        self.map.get(node).map(|neighbors| neighbors.iter())
    }

    /// Checks if every node is connected to every other node (at any depth).
    /// Returns true if empty.
    pub fn is_fully_connected(&self) -> bool {
        if let Some(mut curr) = self.keys().next() {
            let mut visited = HashSet::new();
            visited.insert(curr);
            while let Some(next) = self
                .map
                .get(&curr)
                .and_then(|neighbors| neighbors.iter().find(|&n| !visited.contains(n)))
            {
                curr = next;
                visited.insert(curr);
            }
            visited.len() == self.map.len()
        } else {
            true
        }
    }
}

impl<T: Clone + Hash + Eq> Graph<T> {
    pub fn from_iter<B: Borrow<T>>(iter: impl Iterator<Item = (B, B)>) -> Self {
        let mut graph = Self {
            map: if let Some(capacity) = iter.size_hint().1 {
                HashMap::with_capacity(capacity * 2)
            } else {
                HashMap::new()
            },
        };
        for (a, b) in iter {
            let a = a.borrow();
            let b = b.borrow();
            graph.add_connection(a.clone(), b.clone());
        }
        graph
    }

    pub fn from_neighboring<B: Borrow<T> + Clone>(
        iter: impl Iterator<Item = (B, impl Iterator<Item = B>)>,
    ) -> Self {
        Graph::from_iter(iter.flat_map(|(left, rights)| std::iter::repeat(left).zip(rights)))
    }

    pub fn from_lines<'a, A, I, F>(lines: Lines<'a>, init: F) -> Self
    where
        A: Borrow<T>,
        I: IntoIterator<Item = (A, A)>,
        F: FnMut(&'a str) -> I,
    {
        Graph::from_iter(lines.flat_map(init))
    }

    pub fn from_connections<'a>(edges: &[(&'a T, &'a T)]) -> Self {
        Self::from_iter(edges.iter().copied())
    }

    pub fn add_connection(&mut self, a: T, b: T) {
        self.map
            .entry(a.clone())
            .or_insert_with(HashSet::new)
            .insert(b.clone());
        self.map.entry(b).or_insert_with(HashSet::new).insert(a);
    }

    pub fn distances<B: Borrow<T>>(&self, start: B) -> HashMap<T, usize> {
        let start = start.borrow();
        let mut distances = HashMap::from([(start.clone(), 0)]);
        let mut pending = VecDeque::from([start]);
        while let Some(current) = pending.pop_front() {
            if let Some(neighbors) = self.iter_neighbors(current) {
                for neighbor in neighbors {
                    if !distances.contains_key(&neighbor) {
                        distances.insert(neighbor.clone(), distances[&current] + 1);
                        pending.push_back(&neighbor);
                    }
                }
            }
        }
        distances
    }
}

impl<T: Clone> Clone for Graph<T> {
    fn clone(&self) -> Self {
        Self {
            map: self.map.clone(),
        }
    }
}

impl<T: Eq + Hash> Index<&T> for Graph<T> {
    type Output = HashSet<T>;

    fn index(&self, index: &T) -> &Self::Output {
        &self.map[index]
    }
}

impl<T: Clone + Hash + Eq, B: Borrow<T>, I: Iterator<Item = (B, B)>> From<I> for Graph<T> {
    fn from(iter: I) -> Self {
        Graph::from_iter(iter)
    }
}

impl<T: Eq + Hash> PartialEq for Graph<T> {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}

impl<T: Eq + Hash> Eq for Graph<T> {}

impl<T: Hash + Eq + Ord> Hash for Graph<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // self.iter().for_each(|(k, v)| {
        //     k.hash(state);
        //     v.iter().for_each(|v| v.hash(state));
        // });
        self.iter()
            .map(|(k, v)| (k, v.iter().sorted().collect_vec()))
            .sorted()
            .for_each(|(k, v)| {
                k.hash(state);
                v.hash(state);
                // v.iter().sorted().for_each(|v| {
                //     v.hash(state);
                // });
            });
    }
}

pub trait BitMaskedSet<T, M: Copy = u8> {
    fn mask(values: &HashSet<T>) -> M;
    fn unmask(m: M) -> HashSet<T>;
}

pub struct GraphMask<'a, T, M: BitMaskedSet<T>> {
    graph: &'a Graph<T>,
    mask: Vec<M>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TinyGraph<const MAX_NEIGHBORS: usize, T: Copy + PartialEq + Eq> {
    inner: Vec<T>,
}

impl<const MAX_NEIGHBORS: usize, T: Copy + PartialEq + Eq> TinyGraph<MAX_NEIGHBORS, T> {
    pub fn with_capicity(capacity: usize) -> Self {
        Self {
            inner: Vec::with_capacity(capacity),
        }
    }
}
