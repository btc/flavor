
import XCTest
@testable import KitchenCommon

class MatrixStoreTests: XCTestCase {
    func testResult() throws {

        // count, threshold, raw, ranks.count, hasPerfectPairings, perfectPairing
        let testCases: [(Int, Int, [Float], Int, Bool, [GID]?)] = [
            (2, 1, [1.0, 0, 0, 2.0], 2, true, [3]), // simple perfect pairing example
            (3, 1, [1.0, 0], 1, false, nil), // pairing, but not perfect
            (1, 1, [0.0], 0, false, nil), // no pairing
            (1, 1, [0.0, 1, 2, 3, 4], 4, false, nil), // many ranks

            (1, 2, [0.0], 0, false, nil), // invalid threshold should be ok
        ]
        for c in testCases {
            var s = MatrixStore.Selection()
            (0..<c.0)
                .map { $0 + 10 } // for testing, get outside the range of indices
                .map { GID($0) }
                .forEach { s.insert($0) }
            XCTAssertEqual(c.0, s.count)
            let r = MatrixStore.Result(raw: c.2, threshold: c.1, selection: s)
            XCTAssertEqual(c.4, r.hasPerfectPairings())
            if c.4 {
                XCTAssertEqual(c.5, r.perfectPairings())
            }
            XCTAssertEqual(c.3, r.ranks.count)
        }
    }

    func testMatrixOperation() throws {
        let store = MatrixStore()
        var query = MatrixStore.Selection()
        (0...100).forEach {
            query.insert($0)
        }
        XCTAssertEqual(101, query.count)

        let result = store.cliques(forSelection: query,
                                   withAnLeastNMatches: 1)
        XCTAssertEqual(39, result.ranks.count)
        XCTAssertEqual(101, Int(result.first!.queryCount))
        XCTAssertEqual(63, result.first!.matched)

        let titles = result.ranks[1].ids.map {
            store.normalizedTitle(of: $0)
        }
        XCTAssertEqual(1, titles.count)

    }

    func testMatrixOperationBenchmark() throws {
        let store = MatrixStore()
        var query = MatrixStore.Selection()
        (0...100).forEach {
            query.insert($0)
        }

        measure {
            let _ = store.cliques(forSelection: query,
                                       withAnLeastNMatches: 2)
        }
    }
}
