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

    let count = {
        Int(Protos.count)
    }()

    let count32 = {
        Int32(Protos.count)
    }()

    public func ingredient(withGID gid: GID) -> Ingredient {
        var g = Ingredient()
        g.id = gid
        g.titleNormalized = normalizedTitle(of: gid)
        return g
    }

    public func ingredients(_ gids: [GID]) -> [Ingredient] {
        return gids.map(ingredient).sorted { a, b in
            a.titleNormalized < b.titleNormalized
        }
    }

    public func ingredients(_ s: Selection) -> [Ingredient] {
        return s.gids.map(ingredient).sorted { a, b in
            a.titleNormalized < b.titleNormalized
        }
    }

    public func pairings(_ gids: [GID]) -> Result {
        var s = Selection()
        gids.forEach { s.insert($0) }
        let threshold = max(1, s.count / 2)
        let results = cliques(forSelection: s, withAnLeastNMatches: threshold)
        return results
    }

    public func pairings(_ s: Selection) -> Result {
        let threshold = max(1, s.count / 2)
        let results = cliques(forSelection: s, withAnLeastNMatches: threshold)
        return results
    }

    public func pairings(_ gid: GID) -> [GID] {
        pairings([gid]).first?.ids.sorted(by: titleComparator) ?? []
    }


    func cliques(forSelection s: Selection, withAnLeastNMatches threshold: Int) -> Result {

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

    public func normalizedTitle(of gid: GID) -> String {
        Protos.titles[gid]!
    }

    public struct Selection {

        fileprivate var vec: [Float]
        // TODO maybe public isnt the best for this
        // TODO are we making unnecessary conversions?
        public var gids: Set<GID> = []
        public var count: Int {
            gids.count
        }
        public var isEmpty: Bool {
            gids.isEmpty
        }

        public init() {
            vec = Array(repeating: 0.0, count: Int(Protos.count))
        }

        public mutating func insert(_ gid: GID) {
            gids.insert(gid)
            vec[indexOf(gid)] = 1.0
        }

        public mutating func remove(_ gid: GID) {
            gids.remove(gid)
            vec[indexOf(gid)] = 0.0
        }

        public mutating func clear() {
            for gid in gids {
                remove(gid)
            }
        }

        func contains(_ gid: GID) -> Bool {
            gids.contains(gid)
        }

        func indexOf(_ gid: GID) -> Int {
            Int(gid)
        }

        func ids() -> [GID] {
            gids.sorted()
        }
    }

    public struct Result {

        public struct Rank: Identifiable, Hashable {

            public var id: Int { score }
            public let matched: Int
            public let queryCount: Int
            public let ids: [GID]


            public func hash(into hasher: inout Hasher) {
                hasher.combine(id)
            }
            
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
