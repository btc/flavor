
import XCTest
@testable import KitchenCommon

class MemStoreTests: XCTestCase {
    func testFindCliques() throws {
        let m = MemStore()
        self.measure {
            let g = Protos.ingredients.map { $0.id as GID }
            let results = m.findMaxCliques(forIngredients: g, includingSingles: false)
            //XCTFail("\(g.count) \(results.count) \(Protos.cliques.count)")
        }
    }

    func testTransferContainerCliques() throws {
        let listOfSets = Protos.cliques.map {
            Set(arrayLiteral: $0)
        }
        let sets = Set(listOfSets)
        if sets.count != Protos.cliques.count {
            XCTFail("\(sets.count) \(Protos.cliques.count)")
        }
        XCTFail(sets.count.description)
    }

    func testFindCliquesIterativeVersusRecursive() throws {
        let m = MemStore()
        let limit: GID = 100
        for i: GID in 0..<limit {
            for j: GID in i..<limit {
                let g = Array(i..<j)
                let iter = m.findMaxCliques(forIngredients: g,
                                            includingSingles: false,
                                            recursive: false)

                let recursive = m.findMaxCliques(forIngredients: g,
                                                 includingSingles: false,
                                                 recursive: true)
                guard lToS(iter) == lToS(recursive) else {
                    XCTFail("\(iter) \(recursive)")
                    return
                }
            }
        }
    }
}

private func lToS<T: Hashable>(_ input: [[T]]) -> Set<Set<T>> {
    var out: Set<Set<T>> = []
    for list in input {
        out.insert(Set(list))
    }
    return out
}
