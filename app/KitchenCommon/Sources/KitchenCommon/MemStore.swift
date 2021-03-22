
import Foundation
import Combine

class MemStore: NSObject {

    static public let protos: TransferContainer = Protos

    private var idToIng = Dictionary<GID, Ingredient>()

    private var titleNormToIng = Dictionary<String, Ingredient>()

    // maps from ingredient to the indices of cliques to which it belongs
    // (i.e. indices in Protos.cliques)
    private var cliqueMemberships = Dictionary<GID, Set<Int>>()

    override init() {
        super.init()
        // NB: this is a bug! DONT COMMIT TO GIT
        self.initDataStructures()

        DispatchQueue.global(qos: .userInteractive).async {
        }
    }

    private func initDataStructures() {
        Store.protos.ingredients.forEach { p in idToIng[p.id] = p }
        Store.protos.ingredients.forEach { p in titleNormToIng[p.titleNormalized] = p }

        Store.protos.ingredients.forEach { g in cliqueMemberships[g.id] = Set() }
        for (index, clique) in Protos.cliques.enumerated() {
            for id in clique.ids {
                cliqueMemberships[id]?.insert(index)
            }
        }
    }

    func getIntersection(forIngredients gids: [GID]) -> [Ingredient] {
        // a list of all clique indices for which these gids are members
        let memberships = gids.compactMap { cliqueMemberships[$0] }

        // clique in union iff
        let union = memberships.reduce(into: Set<Int>()) { result, curr in
            result.formUnion(curr)
        }

        // a clique is in the intersection iff all gids are present
        let intersection = memberships.reduce(into: union) { result, curr in
            result.formIntersection(curr)
        }

        let cliques: [[Int64]] = intersection.map { Protos.cliques[$0].ids }

        let set = cliques.reduce(into: Set<Int64>()) { result, curr in
            curr.forEach {
                result.insert($0)
            }
        }.map {
            idToIng[$0]!
        }
        let list = Array(set)
            .filter {
                !gids.contains($0.id)
            }
            .sorted {
                $0.titleNormalized < $1.titleNormalized
            }
        return list
    }

    func getCliquesDescriptions(forIngredients gids: GID...) -> [[String]] {
        return getCliquesDescriptions(forIngredients: gids)
    }

    func getCliquesDescriptions(forIngredients gids: [GID], omitInputs: Bool = false) -> [[String]] {

        // a list of all clique indices for which these gids are members
        let memberships = gids.compactMap { cliqueMemberships[$0] }

        // clique in union iff
        let union = memberships.reduce(into: Set<Int>()) { result, curr in
            result.formUnion(curr)
        }

        // a clique is in the intersection iff all gids are present
        let intersection = memberships.reduce(into: union) { result, curr in
            result.formIntersection(curr)
        }

        var cliques: [[Int64]] = intersection.map { Protos.cliques[$0].ids }

        // TODO(btc): why do we compute cliques here?
        if cliques.isEmpty {
            cliques = findMaxCliques(forIngredients: gids)
        }
        let omit = Set(omitInputs ? gids : [])
        return cliques.map { clique in
            clique.filter { gid in
                !omit.contains(gid)
            }.map { id in
                idToIng[id]!.titleNormalized // TODO maybe use compactMap
            }.sorted()
        }
    }

    func findIngredient(withID gid: GID) -> Ingredient? {
        return idToIng[gid]
    }
    
    func findIngredient(withTitleNorm title: String) -> Ingredient? {
        return titleNormToIng[title]
    }

    func findMaxCliques(forIngredients gids: [GID],
                        includingSingles: Bool = true,
                        recursive: Bool = false) -> [[GID]] {
        let g = Graph<GID>()
        g.addEdges(computeLocalAdjacencyList(gids: gids))
        let f = recursive ? g.findCliquesRecursive : g.findCliques
        let cliques = f()
        if includingSingles {
            return cliques
        }
        return cliques.filter { $0.count > 1 }
    }

    private func computeLocalAdjacencyList(gids: [GID]) -> AdjacencyList<GID> {
        let subset = Set(gids)
        return gids.reduce(into: [GID: Set<GID>]()) { adj, gid in
            adj[gid] = filteredAssocIDs(nodes: subset, gid: gid)
        }
    }

    private func filteredAssocIDs(nodes gids: Set<GID>, gid: GID) -> Set<GID> {
        let l = idToIng[gid]!.assocsIds.filter { gids.contains($0) }
        return Set(l)
    }
}
