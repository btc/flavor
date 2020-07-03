
import Foundation
import Combine

class MemStore: NSObject {

    static public let protos: TransferContainer = Protos

    private var idToIng = Dictionary<GID, Ingredient>()

    private var titleNormToIng = Dictionary<String, Ingredient>()

    // maps from ingredient to the indices of cliques to which it belongs
    // (i.e. indices in Protos.cliques)
    private var cliqueMemberships = Dictionary<GID, Set<Int>>()

    public init(db: URL? = nil, searcher: Indexer? = nil) {
        super.init()
        initDataStructures()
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

    func getCliquesDescriptions(forIngredients gids: GID...) -> [[String]] {
        return getCliquesDescriptions(forIngredients: gids)
    }

    func getCliquesDescriptions(forIngredients gids: [GID]) -> [[String]] {

        let memberships = gids.compactMap { cliqueMemberships[$0] }
        let union = memberships.reduce(into: Set<Int>()) { result, curr in
            result.formUnion(curr)
        }
        let intersection = memberships.reduce(into: union) { result, curr in
            result.formIntersection(curr)
        }
        var cliques: [[Int64]] = intersection.map { Protos.cliques[$0].ids }
        if cliques.isEmpty {
            cliques = findMaxCliques(forIngredients: gids)
        }
        return cliques.map { clique in
            clique.map { id in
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
                        includingSingles: Bool = false,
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
