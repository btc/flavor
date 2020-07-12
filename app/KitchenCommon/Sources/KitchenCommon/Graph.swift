internal typealias AdjacencyList<T: Hashable> = [T : Set<T>]

internal class Graph<T: Hashable> {

    private var nodes: Set<T>
    private var adj: [T : Set<T>]

    init() {
        nodes = []
        adj = [:]
    }

    func findCliquesRecursive() -> [[T]] {
        /*
         if len(G) == 0:
             return iter([])

         adj = {u: {v for v in G[u] if v != u} for u in G}
         Q = []

         def expand(subg, cand):
             u = max(subg, key=lambda u: len(cand & adj[u]))
             for q in cand - adj[u]:
                 cand.remove(q)
                 Q.append(q)
                 adj_q = adj[q]
                 subg_q = subg & adj_q
                 if not subg_q:
                     yield Q[:]
                 else:
                     cand_q = cand & adj_q
                     if cand_q:
                         for clique in expand(subg_q, cand_q):
                             yield clique
                 Q.pop()

         return expand(set(G), set(G))
         */
        if nodes.count == 0 {
            return []
        }
        var Q: [T] = []
        func expand (_ subg: inout Set<T>,_ cand: inout Set<T>) -> [[T]] {
            var out: [[T]] = []
            let u = self.nodeInSubgWithLargestCandIntersection(subg: subg, cand: cand)
            for q in cand.subtracting(self.adj[u]!) {
                cand.remove(q)
                Q.append(q)
                let adj_q = self.adj[q]!
                var subg_q = subg.intersection(adj_q)
                if subg_q.isEmpty {
                    out.append(Q.map { $0 })
                } else {
                    var cand_q = cand.intersection(adj_q)
                    if !cand_q.isEmpty {
                        for clique in expand(&subg_q, &cand_q) {
                            out.append(clique)
                        }
                    }
                }
                _ = Q.popLast()
            }
            return out
        }
        var cpy1 = nodes
        var cpy2 = nodes
        return expand(&cpy1, &cpy2)
    }

    func findCliques() -> [[T]] {
        if nodes.count == 0 {
            return []
        }

        var out = [[T]]()
        var Q: [T?] = [nil]
        var subg = nodes
        var cand = nodes

        let uu = nodeInSubgWithLargestCandIntersection(subg: subg, cand: cand)
        var extU = cand.subtracting(adj[uu]!)
        // stack: subg, cand, extU
        var stack = [(Set<T>, Set<T>, Set<T>)]()

        while true {
            if !extU.isEmpty {
                let q = extU.popFirst()! // TODO refactor later with guard
                cand.remove(q)
                Q[Q.endIndex-1] = q // NB: in py, Q[-1]
                let adj_q = adj[q]!
                let subg_q = subg.intersection(adj_q)
                if subg_q.isEmpty {
                    let copy = Q.map { $0! }
                    out.append(copy)
                } else {
                    let cand_q = cand.intersection(adj_q)
                    if !cand_q.isEmpty {
                        stack.append((subg, cand, extU))
                        Q.append(nil)
                        subg = subg_q
                        cand = cand_q
                        let u = nodeInSubgWithLargestCandIntersection(subg: subg, cand: cand)
                        extU = cand.subtracting(adj[u]!)
                    }
                }
            } else {
                _ = Q.popLast()
                guard let tup = stack.popLast() else {
                    return out
                }
                subg = tup.0
                cand = tup.1
                extU = tup.2
            }
        }
        return out
    }

    private func nodeInSubgWithLargestCandIntersection(subg: Set<T>, cand: Set<T>) -> T {
        let counts = subg.reduce(into: [T : Int]()) { d, u in
            let adj_u = adj[u]!
            d[u] = cand.intersection(adj_u).count
        }
        return counts.max(by: {a,b in a.value<b.value})!.key
    }

    func addEdges(_ edges: [T : Set<T>]) {
        edges.forEach { u, inner in
            inner.forEach { v in
                addEdge(u: u, v: v)
            }
        }
    }

    func addEdge(u: T, v: T) {
        guard u != v else {
            return
        }
        nodes.insert(u)
        nodes.insert(v)
        if adj[u] == nil {
            adj[u] = Set()
        }
        if adj[v] == nil {
            adj[v] = Set()
        }
        adj[u]!.insert(v)
        adj[v]!.insert(u)
    }

}

/*
def find_cliques(G):
    if len(G) == 0:
        return

    adj = {u: {v for v in G[u] if v != u} for u in G}
    Q = [None]

    subg = set(G)
    cand = set(G)
    u = max(subg, key=lambda u: len(cand & adj[u]))
    ext_u = cand - adj[u]
    stack = []

    try:
        while True:
            if ext_u:
                q = ext_u.pop()
                cand.remove(q)
                Q[-1] = q
                adj_q = adj[q]
                subg_q = subg & adj_q
                if not subg_q:
                    yield Q[:]
                else:
                    cand_q = cand & adj_q
                    if cand_q:
                        stack.append((subg, cand, ext_u))
                        Q.append(None)
                        subg = subg_q
                        cand = cand_q
                        u = max(subg, key=lambda u: len(cand & adj[u]))
                        ext_u = cand - adj[u]
            else:
                Q.pop()
                subg, cand, ext_u = stack.pop()
    except IndexError:
        pass


*/
