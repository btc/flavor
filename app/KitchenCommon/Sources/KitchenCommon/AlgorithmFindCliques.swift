internal struct Graph {
    let nodes: [Int64]
    let adj: [Int64 : Set<Int64>]

    private func foobar(subg: Set<Int64>, cand: Set<Int64>) -> Int64 {
        let foo = subg.reduce(into: [Int64 : Int]()) { d, u in
            let adj_u = adj[u] ?? []
            d[u] = cand.intersection(adj_u).count
        }
        return foo.max(by: {a,b in a.value<b.value})!.key
    }

    // TODO use generic type for Int64
    func findCliques() -> [[Int64]] {
        if nodes.count == 0 {
            return []
        }

        var out: [[Int64]] = []

        var Q: [Int64?] = [nil] // NB: py has None as element in initial list

        var subg = Set<Int64>(nodes)
        var cand = Set<Int64>(nodes)

        let uu = foobar(subg: subg, cand: cand)
        var extU = cand.subtracting(adj[uu] ?? [])
        // stack: subg, cand, extU
        var stack = [(Set<Int64>, Set<Int64>, Set<Int64>)]()

        while true {
            if !extU.isEmpty {
                let q = extU.popFirst()! // TODO refactor later with guard
                cand.remove(q)
                Q[Q.endIndex-1] = q // NB: in py, Q[-1]
                let adj_q = adj[q] ?? []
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
                        let u = foobar(subg: subg, cand: cand)
                        extU = cand.subtracting(adj[u] ?? [])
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
