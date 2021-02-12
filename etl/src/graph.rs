use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Default)]
pub struct Graph<T>
where
    T: Default,
{
    nodes: HashSet<T>,
    adj: HashMap<T, HashSet<T>>,
}

impl<T: Default + Hash + Eq + Copy> Graph<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_edge(&mut self, u: T, v: T) {
        if u == v {
            return;
        }
        self.nodes.insert(u);
        self.nodes.insert(v);
        self.adj.entry(u).or_default().insert(v);
        self.adj.entry(v).or_default().insert(u);
    }

    // Returns all maximal cliques in an undirected graph.
    pub fn find_cliques(&self) -> Vec<Vec<i64>> {
        if self.nodes.len() == 0 {
            return vec![];
        }
        let out = Vec::<Vec<T>>::new();
        let q: Vec<Option<T>> = Vec::new();
        let subg = self.nodes.clone();
        let cand = self.nodes.clone();
        let uu = self.node_in_subg_with_largest_cand_intersection(subg, cand);
        return Vec::default();
    }

    fn node_in_subg_with_largest_cand_intersection(&self, subg: HashSet<T>, cand: HashSet<T>) -> T {
        let counts = subg.iter().fold(HashMap::<T, usize>::new(), |mut acc, &u| {
            let adj_u = self.adj.get(&u).unwrap(); // it is guaranteed u in adj
            let count = cand.intersection(adj_u).collect::<Vec<&T>>().len();
            *acc.entry(u).or_default() = count;
            acc
        });
        return counts.iter().max_by(|a, b| a.1.cmp(b.1)).unwrap().0.clone();
    }

    fn clo(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use std::collections::HashSet;
    use std::fmt::Debug;
    use std::hash::Hash;
    use std::iter::FromIterator;

    #[test]
    fn test_find_cliques() -> anyhow::Result<()> {
        let mut g = Graph::<i64>::new();
        let adj = vec![
            (1, vec![2, 3]),
            (2, vec![1, 3]),
            (3, vec![1, 2]),
            (4, vec![5]),
            (5, vec![4]),
        ];
        let expected: Vec<HashSet<i64>> = vec![set! {1,2,3}, set! {4,5}];
        for node in adj {
            for edge in node.1 {
                g.add_edge(node.0, edge);
            }
        }
        let results = g.find_cliques();
        let to_set = |x: &Vec<i64>| HashSet::<i64>::from_iter(x.clone());
        let results: Vec<HashSet<i64>> = results.iter().map(to_set).collect();
        for r in &expected {
            assert!(
                results.contains(&r),
                "expected {:?} to contain {:?}",
                results,
                r
            );
        }
        for r in results {
            assert!(
                expected.contains(&r),
                "expected {:?} to contain {:?}",
                expected,
                r
            );
        }
        Ok(())
    }
}