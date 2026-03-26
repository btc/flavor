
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
        var query = MatrixStore.Selection()
        (0...100).forEach {
            query.insert($0)
        }
        XCTAssertEqual(101, query.count)

        let result = MatrixStore.cliques(forSelection: query,
                                   withAnLeastNMatches: 1)
        XCTAssertEqual(39, result.ranks.count)
        XCTAssertEqual(101, Int(result.first!.queryCount))
        XCTAssertEqual(63, result.first!.matched)

        let titles = result.ranks[1].ids.map {
            MatrixStore.normalizedTitle(of: $0)
        }
        XCTAssertEqual(1, titles.count)

    }

    func testMatrixOperationBenchmark() throws {
        var query = MatrixStore.Selection()
        (0...100).forEach {
            query.insert($0)
        }

        measure {
            let _ = MatrixStore.cliques(forSelection: query,
                                       withAnLeastNMatches: 2)
        }
    }

    func testFindInventoryCliques() throws {
        // Ingredients 0-10 are known to have pairings in the matrix.
        // Use a small inventory subset and verify we get cliques back.
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)

        // Should return non-empty cliques
        XCTAssertFalse(cliques.isEmpty)

        // Each clique should have at least 2 ingredients
        for clique in cliques {
            XCTAssertGreaterThanOrEqual(clique.count, 2)
        }

        // Each clique should be a valid clique: all pairs must exist in the matrix
        let count = Int(Protos.count)
        for clique in cliques {
            for i in 0..<clique.count {
                for j in (i+1)..<clique.count {
                    let a = Int(clique[i])
                    let b = Int(clique[j])
                    XCTAssertEqual(Protos.matrix[a * count + b], 1.0,
                        "Ingredients \(a) and \(b) should be paired in clique \(clique)")
                }
            }
        }

        // Cliques should be sorted by size descending
        for i in 0..<(cliques.count - 1) {
            XCTAssertGreaterThanOrEqual(cliques[i].count, cliques[i+1].count)
        }

        // Within same size, should be sorted alphabetically by display string
        for i in 0..<(cliques.count - 1) {
            if cliques[i].count == cliques[i+1].count {
                let displayA = cliques[i].map { MatrixStore.normalizedTitle(of: $0) }.joined(separator: ", ")
                let displayB = cliques[i+1].map { MatrixStore.normalizedTitle(of: $0) }.joined(separator: ", ")
                XCTAssertLessThanOrEqual(displayA, displayB,
                    "Cliques of same size should be alphabetically ordered: '\(displayA)' vs '\(displayB)'")
            }
        }
    }

    func testFindInventoryCliquesEmpty() throws {
        let cliques = MatrixStore.findInventoryCliques([])
        XCTAssertTrue(cliques.isEmpty)
    }

    func testFindInventoryCliquesSingleIngredient() throws {
        let cliques = MatrixStore.findInventoryCliques([0])
        XCTAssertTrue(cliques.isEmpty)
    }

    func testGroupInventoryCliques() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        let groups = MatrixStore.groupInventoryCliques(cliques)

        for group in groups {
            XCTAssertFalse(group.core.isEmpty)
        }

        for group in groups where group.variants.count > 1 {
            let coreSize = group.core.count
            for variant in group.variants {
                XCTAssertGreaterThan(variant.count, coreSize,
                    "Variant \(variant) should be larger than core \(group.core)")
            }
        }

        let allVariants = groups.flatMap { $0.variants }
        let allVariantSets = allVariants.map { Set($0) }
        let originalSets = cliques.map { Set($0) }
        for original in originalSets {
            let count = allVariantSets.filter { $0 == original }.count
            XCTAssertEqual(1, count, "Clique \(original) should appear exactly once in groups")
        }
        XCTAssertEqual(cliques.count, allVariants.count)

        for group in groups where group.variants.count > 1 {
            let coreSet = Set(group.core)
            let intersection = group.variants.map { Set($0) }.reduce(Set(group.variants[0])) { $0.intersection($1) }
            XCTAssertEqual(coreSet, intersection,
                "Core should be intersection of all variants")
        }
    }

    func testGroupInventoryCliquesNoFamilies() throws {
        let distinct: [[GID]] = [[0, 1], [2, 3], [4, 5]]
        let groups = MatrixStore.groupInventoryCliques(distinct)

        for group in groups {
            XCTAssertEqual(1, group.variants.count)
        }
        XCTAssertEqual(3, groups.count)
    }

    func testScoreCliquesByUniqueness() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        let scored = MatrixStore.scoreCliquesByUniqueness(cliques)

        XCTAssertEqual(cliques.count, scored.count)

        for item in scored {
            XCTAssertGreaterThanOrEqual(item.score, 0.0)
            XCTAssertLessThanOrEqual(item.score, 1.0)
        }

        for i in 0..<(scored.count - 1) {
            XCTAssertGreaterThanOrEqual(scored[i].score, scored[i+1].score)
        }

        let scoredSets = scored.map { Set($0.clique) }
        let originalSets = cliques.map { Set($0) }
        for original in originalSets {
            XCTAssertTrue(scoredSets.contains(original), "Missing clique \(original)")
        }
    }

    func testScoreCliquesByUniquenessEmpty() throws {
        let scored = MatrixStore.scoreCliquesByUniqueness([])
        XCTAssertTrue(scored.isEmpty)
    }

    func testDiverseCliques() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        let diverse = MatrixStore.diverseCliques(cliques)

        XCTAssertFalse(diverse.isEmpty)
        XCTAssertLessThanOrEqual(diverse.count, 10)

        for i in 0..<diverse.count {
            for j in (i+1)..<diverse.count {
                let setI = Set(diverse[i])
                let setJ = Set(diverse[j])
                XCTAssertTrue(setI.isDisjoint(with: setJ),
                    "Diverse cliques \(diverse[i]) and \(diverse[j]) should not share ingredients")
            }
        }

        let originalSets = Set(cliques.map { Set($0) })
        for clique in diverse {
            XCTAssertTrue(originalSets.contains(Set(clique)),
                "Diverse clique \(clique) should exist in original cliques")
        }
    }

    func testDiverseCliquesCoversInventory() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        let diverse = MatrixStore.diverseCliques(cliques)

        let coveredGIDs = diverse.reduce(into: Set<GID>()) { $0.formUnion($1) }
        let allCliqueGIDs = cliques.reduce(into: Set<GID>()) { $0.formUnion($1) }
        XCTAssertFalse(coveredGIDs.isEmpty)
        let coverage = Float(coveredGIDs.count) / Float(allCliqueGIDs.count)
        XCTAssertGreaterThan(coverage, 0.3,
            "Diverse cliques should cover at least 30% of clique ingredients")
    }

    func testTopRecipes() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        guard let clique = cliques.first else {
            XCTFail("Need at least one clique")
            return
        }

        let recipes = MatrixStore.topRecipes(for: clique, count: 1)
        XCTAssertLessThanOrEqual(recipes.count, 1)

        for title in recipes {
            XCTAssertFalse(title.isEmpty)
        }
    }

    func testTopRecipesCount() throws {
        let inventoryGIDs: [GID] = Array(0...20)
        let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        guard let clique = cliques.first else {
            XCTFail("Need at least one clique")
            return
        }

        let zero = MatrixStore.topRecipes(for: clique, count: 0)
        XCTAssertTrue(zero.isEmpty)

        let two = MatrixStore.topRecipes(for: clique, count: 2)
        XCTAssertLessThanOrEqual(two.count, 2)
    }

    func testFindInventoryCliquesBenchmark() throws {
        // Simulate ~100 ingredient inventory
        let inventoryGIDs: [GID] = Array(0...99)
        measure {
            let _ = MatrixStore.findInventoryCliques(inventoryGIDs)
        }
    }
}
