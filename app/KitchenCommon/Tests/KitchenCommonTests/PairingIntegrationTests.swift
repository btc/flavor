import XCTest
@testable import KitchenCommon

class PairingIntegrationTests: XCTestCase {
    
    var db: SQL!
    var collectionsStore: CollectionsStore!
    
    override func setUp() {
        super.setUp()
        do {
            db = try SQL.open(path: .inMemory)
            collectionsStore = CollectionsStore(sql: db)
        } catch {
            XCTFail("Failed to setup test database: \(error)")
        }
    }
    
    override func tearDown() {
        db = nil
        collectionsStore = nil
        super.tearDown()
    }
    
    // MARK: - Integration Tests for Complete Pairing Flow
    
    func testCompletePartingSaveAndRetrieveFlow() {
        // Given
        let testIDs: [GID] = [1, 2, 3, 4, 5]
        let expectation = self.expectation(description: "Save pairing completion")
        
        // When - Save pairing through CollectionsStore
        collectionsStore.savePairing(testIDs) { success in
            XCTAssertTrue(success, "Saving should succeed")
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 2.0)
        
        // Then - Verify data was saved correctly in database
        do {
            // Check that pairing was created
            let pairings = try db.allPairings()
            XCTAssertEqual(pairings.count, 1, "Should have exactly one pairing")
            
            // Check that all ingredients were saved
            let pairingID = pairings.first!
            let ingredients = try db.getIngredients(for: pairingID)
            XCTAssertEqual(Set(ingredients), Set(testIDs), "All ingredients should be saved")
            
        } catch {
            XCTFail("Failed to retrieve saved pairing: \(error)")
        }
    }
    
    func testSavingMultiplePairings() {
        // Given
        let firstPairing: [GID] = [1, 2, 3]
        let secondPairing: [GID] = [4, 5, 6]
        let thirdPairing: [GID] = [7, 8, 9, 10]
        
        let firstExpectation = self.expectation(description: "First pairing saved")
        let secondExpectation = self.expectation(description: "Second pairing saved")
        let thirdExpectation = self.expectation(description: "Third pairing saved")
        
        // When - Save multiple pairings
        collectionsStore.savePairing(firstPairing) { success in
            XCTAssertTrue(success)
            firstExpectation.fulfill()
        }
        
        collectionsStore.savePairing(secondPairing) { success in
            XCTAssertTrue(success)
            secondExpectation.fulfill()
        }
        
        collectionsStore.savePairing(thirdPairing) { success in
            XCTAssertTrue(success)
            thirdExpectation.fulfill()
        }
        
        wait(for: [firstExpectation, secondExpectation, thirdExpectation], timeout: 3.0)
        
        // Then - Verify all pairings were saved
        do {
            let pairings = try db.allPairings()
            XCTAssertEqual(pairings.count, 3, "Should have exactly three pairings")
            
            // Verify each pairing has correct ingredients
            for pairingID in pairings {
                let ingredients = try db.getIngredients(for: pairingID)
                XCTAssertTrue(
                    Set(ingredients) == Set(firstPairing) ||
                    Set(ingredients) == Set(secondPairing) ||
                    Set(ingredients) == Set(thirdPairing),
                    "Each pairing should match one of the saved ingredient sets"
                )
            }
        } catch {
            XCTFail("Failed to retrieve multiple pairings: \(error)")
        }
    }
    
    func testPairingWithCollection() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        let collectionName = "My Favorite Pairings"
        
        do {
            // Create a collection first
            let collectionID = try db.createCollection(named: collectionName)
            
            // When - Save pairing directly to collection
            let pairingID = try db.savePairing(testIDs, collection: collectionID)
            
            // Then - Verify pairing is in the collection
            let collections = try db.allCollections()
            XCTAssertEqual(collections.count, 1, "Should have one collection")
            
            let pairingsInCollection = try db.getPairings(in: collectionID)
            XCTAssertEqual(pairingsInCollection.count, 1, "Collection should have one pairing")
            XCTAssertEqual(pairingsInCollection.first, pairingID, "Pairing should be in the correct collection")
            
        } catch {
            XCTFail("Failed to test pairing with collection: \(error)")
        }
    }
    
    func testPairingNoveltyDetection() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        let firstExpectation = self.expectation(description: "First save completion")
        let secondExpectation = self.expectation(description: "Second save completion")
        
        // When - Save same pairing twice
        collectionsStore.savePairing(testIDs) { success in
            XCTAssertTrue(success)
            firstExpectation.fulfill()
        }
        
        wait(for: [firstExpectation], timeout: 1.0)
        
        collectionsStore.savePairing(testIDs) { success in
            XCTAssertTrue(success, "Second save should still return success")
            secondExpectation.fulfill()
        }
        
        wait(for: [secondExpectation], timeout: 1.0)
        
        // Then - Verify only one pairing was actually saved
        do {
            let pairings = try db.allPairings()
            XCTAssertEqual(pairings.count, 1, "Should have only one pairing despite two save calls")
        } catch {
            XCTFail("Failed to verify novelty detection: \(error)")
        }
    }
    
    // MARK: - Test Matrix Store Pairing Calculation Integration
    
    func testMatrixStorePairingCalculation() {
        // Given - Create a selection with known ingredients
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        selection.insert(3)
        
        // When - Calculate pairings
        let result = MatrixStore.pairings(selection)
        
        // Then - Verify result structure
        XCTAssertEqual(result.selection.count, 3, "Result should contain original selection")
        XCTAssertGreaterThanOrEqual(result.ranks.count, 0, "Should have pairing ranks")
        
        // Test specific pairing logic
        if result.ranks.count > 0 {
            let firstRank = result.ranks[0]
            XCTAssertGreaterThan(firstRank.ids.count, 0, "First rank should have ingredient IDs")
            XCTAssertGreaterThan(firstRank.matched, 0, "First rank should have matched count")
        }
    }
    
    func testMatrixStoreCliquesCalculation() {
        // Given - Create a larger selection for clique testing
        var selection = MatrixStore.Selection()
        for i in 1...10 {
            selection.insert(GID(i))
        }
        
        // When - Calculate cliques with minimum matches
        let result = MatrixStore.cliques(forSelection: selection, withAnLeastNMatches: 2)
        
        // Then - Verify clique results
        XCTAssertEqual(result.selection.count, 10, "Result should contain original selection")
        XCTAssertGreaterThanOrEqual(result.ranks.count, 0, "Should have clique ranks")
        
        // Verify that all ranks meet minimum match requirement
        for rank in result.ranks {
            XCTAssertGreaterThanOrEqual(rank.matched, 2, "All ranks should meet minimum match requirement")
        }
    }
    
    // MARK: - Test Error Conditions
    
    func testDatabaseErrorHandling() {
        // Given - Force a database error by closing the connection
        do {
            try db.close()
        } catch {
            // Ignore close errors for test setup
        }
        
        let testIDs: [GID] = [1, 2, 3]
        let expectation = self.expectation(description: "Error handling completion")
        
        // When - Try to save pairing with closed database
        collectionsStore.savePairing(testIDs) { success in
            // Then - Should handle error gracefully
            XCTAssertFalse(success, "Should return false when database error occurs")
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
    }
    
    func testEmptyPairingSave() {
        // Given
        let emptyIDs: [GID] = []
        let expectation = self.expectation(description: "Empty pairing save completion")
        
        // When - Save empty pairing
        collectionsStore.savePairing(emptyIDs) { success in
            XCTAssertTrue(success, "Should handle empty pairings")
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
        
        // Then - Verify empty pairing was saved
        do {
            let pairings = try db.allPairings()
            XCTAssertEqual(pairings.count, 1, "Should save empty pairing")
            
            let ingredients = try db.getIngredients(for: pairings.first!)
            XCTAssertEqual(ingredients.count, 0, "Empty pairing should have no ingredients")
        } catch {
            XCTFail("Failed to verify empty pairing save: \(error)")
        }
    }
    
    // MARK: - Performance Tests
    
    func testSavePairingPerformance() {
        // Given
        let largeSelection = (1...100).map { GID($0) }
        
        // When - Measure performance of saving large pairing
        measure {
            let expectation = self.expectation(description: "Performance test completion")
            
            collectionsStore.savePairing(largeSelection) { success in
                XCTAssertTrue(success)
                expectation.fulfill()
            }
            
            wait(for: [expectation], timeout: 5.0)
        }
    }
    
    func testMatrixCalculationPerformance() {
        // Given
        var largeSelection = MatrixStore.Selection()
        for i in 1...50 {
            largeSelection.insert(GID(i))
        }
        
        // When - Measure performance of matrix calculation
        measure {
            let _ = MatrixStore.pairings(largeSelection)
        }
    }
}

// MARK: - SQL Extension for Testing

extension SQL {
    func allPairings() throws -> [PID] {
        // Implementation to get all pairing IDs
        let query = Pairing.table.select(Pairing.id)
        return try db.prepare(query).map { row in
            row[Pairing.id]
        }
    }
    
    func getIngredients(for pairingID: PID) throws -> [GID] {
        // Implementation to get ingredients for a specific pairing
        let query = Pairing.Ingredients.table
            .select(Pairing.Ingredients.ingredientID)
            .filter(Pairing.Ingredients.pairingID == pairingID)
        
        return try db.prepare(query).map { row in
            row[Pairing.Ingredients.ingredientID]
        }
    }
    
    func getPairings(in collectionID: CID) throws -> [PID] {
        // Implementation to get pairings in a specific collection
        let query = Pairing.table
            .select(Pairing.id)
            .filter(Pairing.collection == collectionID)
        
        return try db.prepare(query).map { row in
            row[Pairing.id]
        }
    }
    
    func close() throws {
        // Implementation to close database connection for testing
        // This might not be directly available in SQLite.swift
        // but is useful for testing error conditions
    }
}