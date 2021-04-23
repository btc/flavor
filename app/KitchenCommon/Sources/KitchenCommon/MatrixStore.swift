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

        return Result(max: s.count, vec: y, threshold: threshold)
    }

    func ingredientTitle(forID gid: GID) -> String {
        Protos.titles[gid]!
    }

    struct Selection {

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

        func indexOf(_ gid: GID) -> Int {
            Int(gid)
        }

        func ids() -> [GID] {
            gids.sorted()
        }
    }

    public struct Result {

        public struct Tier {
            public let matched: Int
            public let count: Int
            public let ingredients: [GID]

            // in [0, 100]
            public func percentage() -> Float {
                Float(matched) / Float(count) * 100
            }

            func isPerfect() -> Bool {
                matched == count
            }
        }

        let ranks: [Tier]

        var first: Tier? {
            ranks.first
        }

        init(max: Int, vec: [Float], threshold: Int) {

            let entries: [(GID, Int)] = vec
                .enumerated()
                .filter { Int($0.element) >= threshold }
                .map { gid, rank in (GID(gid), Int(rank)) }

            let grouped = Dictionary(grouping: entries, by: { _, rank in rank })
                .mapValues { gids in gids.map { $0.0 } }

            ranks = grouped
                .map { rank, gids in
                    Tier(matched: rank, count: max, ingredients: gids)
                }
                .sorted { a, b in a.matched > b.matched }
        }


        func hasPerfectPairings() -> Bool {
            ranks.first?.isPerfect() ?? false
        }

        func perfectPairings() -> [GID] {
            guard hasPerfectPairings() else {
                return []
            }
            return ranks.first!.ingredients
        }
    }
}
