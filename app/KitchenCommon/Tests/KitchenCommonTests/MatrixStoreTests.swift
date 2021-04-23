
import XCTest
@testable import KitchenCommon

class MatrixStoreTests: XCTestCase {
    func testResult() throws {

        // count, threshold, input, ranks.count, hasPerfectPairings, perfectPairing
        let testCases: [(Int, Int, [Float], Int, Bool, [GID]?)] = [
            (2, 1, [1.0, 0, 0, 2.0], 2, true, [3]), // simple perfect pairing example
            (3, 1, [1.0, 0], 1, false, nil), // pairing, but not perfect
            (1, 1, [0.0], 0, false, nil), // no pairing
            (1, 1, [0.0, 1, 2, 3, 4], 4, false, nil), // many ranks

            (1, 2, [0.0], 0, false, nil), // invalid threshold should be ok
        ]
        for c in testCases {
            let r = MatrixStore.Result(max: c.0, vec: c.2, threshold: c.1)
            XCTAssertEqual(c.4, r.hasPerfectPairings())
            if c.4 {
                XCTAssertEqual(c.5, r.perfectPairings())
            }
            XCTAssertEqual(c.3, r.ranks.count)
        }
    }

    func testMatrixOperation() throws {
        let store = MatrixStore()
        var query = store.newSelection()
        (0...100).forEach {
            query.insert($0)
        }
        XCTAssertEqual(101, query.count)

        let result = store.cliques(forSelection: query,
                                   withAnLeastNMatches: 1)
        XCTAssertEqual(42, result.ranks.count)
        XCTAssertEqual(60, Int(result.ranks.first!.percentage()))
        XCTAssertEqual(101, Int(result.ranks.first!.count))
        XCTAssertEqual(61, result.ranks.first!.matched)

        let titles = result.ranks[1].ingredients.map {
            store.ingredientTitle(forID: $0)
        }
        XCTAssertEqual(1, titles.count)

    }

    func testMatrixOperationBenchmark() throws {
        let store = MatrixStore()
        var query = store.newSelection()
        (0...100).forEach {
            query.insert($0)
        }

        measure {
            let result = store.cliques(forSelection: query,
                                       withAnLeastNMatches: 2)
        }
    }
}
