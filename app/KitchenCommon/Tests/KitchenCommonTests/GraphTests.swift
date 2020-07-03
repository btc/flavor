
import XCTest
@testable import KitchenCommon

class GraphTests: XCTestCase {
    func testFindCliques() throws {
        let g = Graph<Int64>()
        let adj: [Int64 : Set<Int64>] = [1: [2,3], 2: [1,3], 3: [1,2], 4: [5], 5:[4]]
        g.addEdges(adj)

        for f in [g.findCliques, g.findCliquesRecursive] {
            let results = f().map { Set<Int64>($0) }

            let expected: [Set<Int64>] = [
                [1,2,3],
                [4,5],
            ]

            for r in expected {
                if !results.contains(r) {
                    XCTFail("\(results) \(r)")
                }
            }
            for r in results {
                if !expected.contains(r) {
                    XCTFail("\(r)")
                }
            }
        }
    }

    func testFindCliquesIterativeVersusRecursive() throws {
        
    }
}
