//
//  MatrixStore.swift
//  
//
//  Created by Brian Tiger Chow on 4/8/21.
//

import Foundation
import Accelerate

public class MatrixStore: NSObject {

    static public let protos: TransferContainer = Protos

    static let count = {
        Int(Protos.count)
    }()

    static let count32 = {
        Int32(Protos.count)
    }()

    static public let allIngredients: [Ingredient] = {
        Protos.ingredients
            .map { $0.id }
            .map { MatrixStore.ingredient(withGID: $0) }
    }()

    static public func ingredient(withGID gid: GID) -> Ingredient {
        var g = Ingredient()
        g.id = gid
        g.titleNormalized = normalizedTitle(of: gid)
        return g
    }

    static public func ingredients(_ gids: [GID]) -> [Ingredient] {
        return gids.map(ingredient).sorted { a, b in
            a.titleNormalized < b.titleNormalized
        }
    }

    static public func ingredients(_ s: Selection) -> [Ingredient] {
        return s.gidset.map(ingredient).sorted { a, b in
            a.titleNormalized < b.titleNormalized
        }
    }

    static public func pairings(_ gids: [GID]) -> Result {
        var s = Selection()
        gids.forEach { s.insert($0) }
        let threshold = max(1, s.count / 2)
        let results = cliques(forSelection: s, withAnLeastNMatches: threshold)
        return results
    }

    static public func pairings(_ s: Selection) -> Result {
        let threshold = max(1, s.count / 2)
        let results = cliques(forSelection: s, withAnLeastNMatches: threshold)
        return results
    }

    static public func pairings(_ gid: GID) -> [GID] {
        pairings([gid]).first?.ids.sorted(by: titleComparator) ?? []
    }

    /// Given a list of inventory GIDs, find all maximal cliques within the
    /// inventory-induced subgraph. Returns cliques sorted by size (largest
    /// first), then alphabetically by display string within same size.
    /// Each inner array contains the GIDs of one clique, with ingredients
    /// sorted alphabetically by name.
    static public func findInventoryCliques(_ inventoryGIDs: [GID]) -> [[GID]] {
        let inventorySet = Set(inventoryGIDs)
        guard inventorySet.count >= 2 else {
            return []
        }

        // Build subgraph from matrix
        let graph = Graph<GID>()
        let count = Int(Protos.count)
        let inventory = Array(inventorySet)
        for i in 0..<inventory.count {
            for j in (i+1)..<inventory.count {
                let a = inventory[i]
                let b = inventory[j]
                if Protos.matrix[Int(a) * count + Int(b)] == 1.0 {
                    graph.addEdge(u: a, v: b)
                }
            }
        }

        // Find all maximal cliques
        let rawCliques = graph.findCliques()

        // Sort ingredients within each clique alphabetically by name
        let named: [([GID], String)] = rawCliques.map { clique in
            let sorted = clique.sorted { a, b in
                normalizedTitle(of: a) < normalizedTitle(of: b)
            }
            let display = sorted.map { normalizedTitle(of: $0) }.joined(separator: ", ")
            return (sorted, display)
        }

        // Sort cliques: by size descending, then alphabetically
        let sorted = named.sorted { a, b in
            if a.0.count != b.0.count {
                return a.0.count > b.0.count
            }
            return a.1 < b.1
        }

        return sorted.map { $0.0 }
    }

    public struct CliqueGroup {
        public let core: [GID]
        public let variants: [[GID]]
    }

    static public func groupInventoryCliques(_ cliques: [[GID]]) -> [CliqueGroup] {
        let bySize = Dictionary(grouping: cliques) { $0.count }
        var allGroups: [CliqueGroup] = []

        for (_, sameSizeCliques) in bySize {
            var assigned = Set<Int>()
            var families: [Set<GID>: [[GID]]] = [:]

            // Precompute sets to avoid redundant allocations in O(N²) loop
            let sets = sameSizeCliques.map { Set($0) }

            for i in 0..<sameSizeCliques.count {
                for j in (i+1)..<sameSizeCliques.count {
                    let shared = sets[i].intersection(sets[j])
                    if shared.count == sameSizeCliques[i].count - 1 {
                        let coreKey = shared
                        if families[coreKey] == nil {
                            families[coreKey] = []
                        }
                        if !assigned.contains(i) {
                            families[coreKey]!.append(sameSizeCliques[i])
                            assigned.insert(i)
                        }
                        if !assigned.contains(j) {
                            families[coreKey]!.append(sameSizeCliques[j])
                            assigned.insert(j)
                        }
                    }
                }
            }

            for i in 0..<sameSizeCliques.count where !assigned.contains(i) {
                let clique = sameSizeCliques[i]
                allGroups.append(CliqueGroup(
                    core: clique,
                    variants: [clique]
                ))
            }

            for (coreSet, variants) in families {
                let core = coreSet.sorted {
                    normalizedTitle(of: $0) < normalizedTitle(of: $1)
                }
                let sortedVariants = variants.sorted { a, b in
                    let diffA = Set(a).subtracting(coreSet).first!
                    let diffB = Set(b).subtracting(coreSet).first!
                    return normalizedTitle(of: diffA) < normalizedTitle(of: diffB)
                }
                allGroups.append(CliqueGroup(
                    core: core,
                    variants: sortedVariants
                ))
            }
        }

        allGroups.sort { a, b in
            let sizeA = a.variants.first?.count ?? 0
            let sizeB = b.variants.first?.count ?? 0
            if sizeA != sizeB {
                return sizeA > sizeB
            }
            let displayA = a.core.map {
                normalizedTitle(of: $0)
            }.joined(separator: ", ")
            let displayB = b.core.map {
                normalizedTitle(of: $0)
            }.joined(separator: ", ")
            return displayA < displayB
        }

        return allGroups
    }

    public struct ScoredClique {
        public let clique: [GID]
        public let score: Float
    }

    static public func scoreCliquesByUniqueness(_ cliques: [[GID]]) -> [ScoredClique] {
        guard !cliques.isEmpty else { return [] }

        var ingredientFrequency: [GID: Int] = [:]
        for clique in cliques {
            for gid in clique {
                ingredientFrequency[gid, default: 0] += 1
            }
        }

        let totalCliques = Float(cliques.count)

        var ingredientWeight: [GID: Float] = [:]
        for (gid, freq) in ingredientFrequency {
            ingredientWeight[gid] = log(totalCliques / Float(freq))
        }

        let maxWeight = ingredientWeight.values.max() ?? 1.0
        guard maxWeight > 0 else {
            return cliques.map { ScoredClique(clique: $0, score: 0.0) }
        }

        var scored: [ScoredClique] = cliques.map { clique in
            let avgWeight = clique.map { ingredientWeight[$0, default: 0] }.reduce(0, +) / Float(clique.count)
            let normalizedScore = avgWeight / maxWeight
            return ScoredClique(clique: clique, score: normalizedScore)
        }

        scored.sort { $0.score > $1.score }
        return scored
    }

    /// Select up to 10 cliques that are mutually disjoint (no shared
    /// ingredients) using a greedy algorithm that maximises ingredient
    /// coverage at each step.
    static public func diverseCliques(_ cliques: [[GID]]) -> [[GID]] {
        guard !cliques.isEmpty else { return [] }

        var covered = Set<GID>()
        var result: [[GID]] = []
        // Pair each clique with its precomputed set to avoid repeated allocation
        var remaining: [(clique: [GID], set: Set<GID>)] = cliques.map { ($0, Set($0)) }

        while !remaining.isEmpty && result.count < 10 {
            guard let pickIdx = remaining
                .enumerated()
                .filter({ $0.element.set.isDisjoint(with: covered) })
                .max(by: { a, b in a.element.clique.count < b.element.clique.count })?
                .offset
            else { break }

            let pick = remaining[pickIdx]
            result.append(pick.clique)
            covered.formUnion(pick.set)
            remaining.remove(at: pickIdx)
        }

        return result
    }

    /// Returns the titles of the top N recipes matching a clique's ingredients.
    /// Uses RecipeIndex.search to find recipes by TF-IDF score overlap.
    /// Returns empty array if count is 0 or no recipes match.
    static public func topRecipes(for clique: [GID], count: Int) -> [String] {
        guard count > 0 else { return [] }
        let rids = RecipeIndex.search(ingredients: Set(clique), limit: count)
        return rids.compactMap { RecipeIndex.name(ofRecipe: $0) }
    }

    static func cliques(forSelection s: Selection, withAnLeastNMatches threshold: Int) -> Result {

        let m: Int32 = count32
        let n: Int32 = count32

        var y: [Float] = Array(repeating: 0.0, count: count)

        let stride: Int32 = 1
        let alpha: Float = 1
        let beta: Float = 0 // scaling factor for Y
        let lda: Int32 = count32
        cblas_sgemv(
            CblasRowMajor,
            CblasNoTrans,
            m,
            n,
            alpha,
            Protos.matrix,
            lda,
            s.vec,
            stride,
            beta,
            &y,
            Int32(stride)
        )

        return Result(raw: y, threshold: threshold, selection: s)
    }

    // TODO maybe a duplicate of free function in Protos
    static public func normalizedTitle(of gid: GID) -> String {
        Protos.titles[gid]!
    }

    public struct Selection {

        fileprivate var vec: [Float]

        public var gids: [GID] {
            Array(gidset)
        }

        public var gidset: Set<GID> = []

        public var count: Int {
            gidset.count
        }
        public var isEmpty: Bool {
            gidset.isEmpty
        }

        public init() {
            vec = Array(repeating: 0.0, count: Int(Protos.count))
        }

        public mutating func insert(_ gid: GID) {
            gidset.insert(gid)
            vec[indexOf(gid)] = 1.0
        }

        public mutating func remove(_ gid: GID) {
            gidset.remove(gid)
            vec[indexOf(gid)] = 0.0
        }

        public mutating func clear() {
            for gid in gidset {
                remove(gid)
            }
        }

        public func contains(_ gid: GID) -> Bool {
            gidset.contains(gid)
        }

        func indexOf(_ gid: GID) -> Int {
            Int(gid)
        }

        func ids() -> [GID] {
            gidset.sorted()
        }
    }

    public struct Result {

        public struct Rank: Identifiable {

            public var id: Int { score }
            public let matched: Int
            public let queryCount: Int
            public let ids: [GID]

            var score: Int {
                queryCount - matched
            }

            public var isPerfect: Bool {
                matched == queryCount
            }
        }

        public var selection: Selection

        public let ranks: [Rank]

        var first: Rank? {
            ranks.first
        }

        public init() {
            ranks = []
            selection = Selection()
        }

        init(raw vec: [Float], threshold: Int, selection: Selection) {

            let entries: [(GID, Int)] = vec
                .enumerated()
                .filter { Int($0.element) >= threshold }
                .map { index, rank in (GID(index), Int(rank)) }
                .filter { !selection.contains($0.0) }

            let grouped = Dictionary(grouping: entries, by: { _, rank in rank })
                .mapValues { gids in gids.map { $0.0 } }

            ranks = grouped
                .map { rank, gids in
                    Rank(matched: rank, queryCount: selection.count, ids: gids)
                }
                .sorted { a, b in a.matched > b.matched }

            self.selection = selection
        }

        func hasPerfectPairings() -> Bool {
            ranks.first?.isPerfect ?? false
        }

        func perfectPairings() -> [GID] {
            guard hasPerfectPairings() else {
                return []
            }
            return ranks.first!.ids
        }
    }
}
