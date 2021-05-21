
import XCTest
@testable import KitchenCommon

class MemStoreTests: XCTestCase {
    func testFindCliques() throws {
        throw XCTSkip()

        let m = LegacyStore()
        self.measure {
            let g = Protos.ingredients.map { $0.id as GID }
            let results = m.findMaxCliques(forIngredients: g, includingSingles: false)
            //XCTFail("\(g.count) \(results.count) \(Protos.cliques.count)")
        }
    }

    func testMaxCliquesReturnValueCharacteristics() throws {
        throw XCTSkip()

        let m = LegacyStore()
        let allCliques = m.findMaxCliques(forIngredients: Protos.ingredients.map { $0.id }, includingSingles: true)

        let sizeOfLargestClique = allCliques.map { $0.count }.max()!
        let numCliques = allCliques.count
        let sz1Cliques = allCliques.filter { $0.count == 1 }.count

        // this test ensures changes the clique algorithms dont go unnoticed

        if sizeOfLargestClique != 19 {
            XCTFail(sizeOfLargestClique.description)
        }
        if numCliques != 350881 {
            XCTFail(numCliques.description)
        }
        if sz1Cliques != 0 {
               XCTFail(sz1Cliques.description)
           }

        let sizeOfLargestPrecomputedClique = Protos.cliques.map { $0.ids.count }.max()!

        if sizeOfLargestPrecomputedClique != 19 {
            XCTFail(sizeOfLargestPrecomputedClique.description)
        }
        let numPrecomputedCliques = Protos.cliques.count
        if numPrecomputedCliques != 350921 {
            XCTFail(numPrecomputedCliques.description)
        }
        let sz1PrecomputedCliquesCount = Protos.cliques.filter { $0.ids.count == 1 }.count
        if sz1PrecomputedCliquesCount != 40 {
            XCTFail(sz1PrecomputedCliquesCount.description)
        }
    }

    func testTransferContainerCliques() throws {
        throw XCTSkip()
        let listOfSets = Protos.cliques.map {
            Set($0.ids)
        }
        let sets = Set(listOfSets)
        if sets.count != Protos.cliques.count {
            XCTFail("\(sets.count) \(Protos.cliques.count)")
        }
        if sets.count != 350921 {
            XCTFail()
        }

        var s = Set<String>()
        for x in Protos.ingredients {
            for y in x.assocsIds {
                let mi = min(x.id, y)
                let ma = max(x.id, y)
                let t = "\(mi)+\(ma)"
                s.insert(t)
            }
        }
        XCTFail(s.count.description)
        var count = 0
        for s in sets {
            if s.count == 1 {
                count += 1
            }
        }
        if count != 700 {
            XCTFail(count.description)
        }
    }

    func testFindCliquesFull() throws {
        throw XCTSkip()

        let m = LegacyStore()

        let g = Protos.ingredients.map { $0.id }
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
        if iter.count != Protos.cliques.count {
            XCTFail()
        }
        if recursive.count != Protos.cliques.count {
            XCTFail()
        }
    }


    func testFindCliquesIterativeVersusRecursive() throws {
        throw XCTSkip()

        let m = LegacyStore()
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
