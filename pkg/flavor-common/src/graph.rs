use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use literal::{set, SetLiteral};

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
    pub fn find_cliques(&self) -> Vec<HashSet<T>> {
        if self.nodes.len() == 0 {
            return vec![];
        }
        let mut out = Vec::<HashSet<T>>::new();
        let mut big_q: Vec<Option<T>> = vec![None]; // Q in literature
        let mut subg = self.nodes.clone();
        let mut cand = self.nodes.clone();
        let uu = self.node_in_subg_with_largest_cand_intersection(
            &subg, &cand,
        );
        let mut ext_u: VecDeque<T> =
            cand.difference(&self.adj[&uu]).copied().collect();
        let mut stack: Vec<(HashSet<T>, HashSet<T>, VecDeque<T>)> =
            Vec::new();

        loop {
            if !ext_u.is_empty() {
                let q = ext_u.pop_front().unwrap(); // NB: !is_empty
                cand.remove(&q);
                {
                    let idx = big_q.len() - 1;
                    let entry = big_q.get_mut(idx).unwrap();
                    *entry = Some(q);
                }
                let adj_q = self.adj.get(&q).unwrap();
                let subg_q: Vec<T> =
                    subg.intersection(adj_q).copied().collect();
                if subg_q.is_empty() {
                    let v: HashSet<T> =
                        big_q.iter().map(|x| x.unwrap()).collect();
                    out.push(v);
                } else {
                    let cand_q: Vec<T> =
                        cand.intersection(adj_q).copied().collect();
                    if !cand_q.is_empty() {
                        &stack.push((subg, cand, ext_u));
                        big_q.push(None);
                        subg = subg_q.iter().copied().collect();
                        cand = cand_q.iter().copied().collect();
                        let u = self.node_in_subg_with_largest_cand_intersection(&subg, &cand);
                        ext_u = cand
                            .difference(&self.adj[&u])
                            .copied()
                            .collect();
                    }
                }
            } else {
                big_q.pop();
                if let Some(tup) = stack.pop() {
                    subg = tup.0;
                    cand = tup.1;
                    ext_u = tup.2;
                } else {
                    return out;
                }
            }
        }
    }

    fn node_in_subg_with_largest_cand_intersection(
        &self,
        subg: &HashSet<T>,
        cand: &HashSet<T>,
    ) -> T {
        let counts = subg.iter().fold(
            HashMap::<T, usize>::new(),
            |mut acc, &u| {
                let adj_u = self.adj.get(&u).unwrap(); // it is guaranteed u in adj
                let count = cand
                    .intersection(adj_u)
                    .collect::<Vec<&T>>()
                    .len();
                *acc.entry(u).or_default() = count;
                acc
            },
        );
        return counts
            .iter()
            .max_by(|a, b| a.1.cmp(b.1))
            .unwrap()
            .0
            .clone();
    }
}

pub fn new_test_graph() -> (Graph<i64>, Vec<HashSet<i64>>) {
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
    (g, expected)
}

#[cfg(test)]
pub mod tests {
    use std::collections::HashSet;
    use std::iter::FromIterator;

    use super::*;

    fn test_find_cliques() -> anyhow::Result<()> {
        let (g, expected) = new_test_graph();
        let results = g.find_cliques();
        let _to_set =
            |x: &Vec<i64>| HashSet::<i64>::from_iter(x.clone());
        //let results: Vec<HashSet<i64>> = results.iter().map(to_set).collect();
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
