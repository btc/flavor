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

    func newSelection() -> Selection {
        Selection(count: Int(count))
    }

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

    public func pairings(_ gids: [GID]) -> Result {
        var s = newSelection()
        gids.forEach { s.insert($0) }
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

        return Result(max: s.count, vec: y, threshold: threshold, selection: s)
    }

    public func normalizedTitle(of gid: GID) -> String {
        Protos.titles[gid]!
    }

    public struct Selection {

        fileprivate var vec: [Float]
        private var gids: Set<GID> = []
        public var count: Int {
            gids.count
        }

        fileprivate init(count: Int) {
            vec = Array(repeating: 0.0, count: count)
        }

        mutating func insert(_ gid: GID) {
            gids.insert(gid)
            vec[indexOf(gid)] = 1.0
        }

        mutating func remove(_ gid: GID) {
            gids.remove(gid)
            vec[indexOf(gid)] = 0.0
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

        public struct Rank: Identifiable {

            public var id: Int { score }
            public let matched: Int
            public let queryCount: Int
            public let ids: [GID]

            var score: Int {
                queryCount - matched
            }

            // in [0, 100]
            public var percentage: Float {
                Float(matched) / Float(queryCount) * 100
            }

            public var isPerfect: Bool {
                matched == queryCount
            }
        }

        public let ranks: [Rank]

        var first: Rank? {
            ranks.first
        }

        public init() {
            ranks = []
        }

        init(max: Int, vec: [Float], threshold: Int, selection: Selection) {

            let entries: [(GID, Int)] = vec
                .enumerated()
                .filter { Int($0.element) >= threshold }
                .map { gid, rank in (GID(gid), Int(rank)) }
                .filter { !selection.contains($0.0) }

            let grouped = Dictionary(grouping: entries, by: { _, rank in rank })
                .mapValues { gids in gids.map { $0.0 } }

            ranks = grouped
                .map { rank, gids in
                    Rank(matched: rank, queryCount: max, ids: gids)
                }
                .sorted { a, b in a.matched > b.matched }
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
