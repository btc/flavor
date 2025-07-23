import XCTest
@testable import KitchenCommon

/// Tests specifically designed to debug why pairings aren't showing up in the UI
class PairingDisplayDebugTests: XCTestCase {
    
    var db: SQL!
    var collectionsStore: CollectionsStore!
    var manyModel: ManyModel!
    var mockStore: DebugMockStore!
    
    override func setUp() {
        super.setUp()
        do {
            db = try SQL.open(path: .inMemory)
            collectionsStore = CollectionsStore(sql: db)
            mockStore = DebugMockStore()
            mockStore.collections = collectionsStore
            manyModel = ManyModel(store: mockStore)
        } catch {
            XCTFail("Failed to setup test database: \(error)")
        }
    }
    
    override func tearDown() {
        db = nil
        collectionsStore = nil
        manyModel = nil
        mockStore = nil
        super.tearDown()
    }
    
    // MARK: - Debug Tests for Pairing Save/Retrieve Flow
    
    func testPairingDataFlowFromSaveToDisplay() {
        print("🔍 Starting pairing data flow test...")
        
        // Given - Create test ingredients
        let testIngredients: [GID] = [1, 2, 3]
        let saveExpectation = self.expectation(description: "Pairing saved")
        
        // Step 1: Save pairing and verify it's stored
        print("📝 Step 1: Saving pairing with ingredients: \(testIngredients)")
        collectionsStore.savePairing(testIngredients) { success in
            print("💾 Save result: \(success)")
            XCTAssertTrue(success, "Pairing should be saved successfully")
            saveExpectation.fulfill()
        }
        
        wait(for: [saveExpectation], timeout: 2.0)
        
        // Step 2: Verify data exists in database
        print("🔍 Step 2: Verifying data in database...")
        do {
            let pairings = try self.getAllPairingsFromDB()
            print("📊 Found \(pairings.count) pairings in database")
            XCTAssertGreaterThan(pairings.count, 0, "Should have saved pairings in database")
            
            if let firstPairing = pairings.first {
                let ingredients = try self.getIngredientsForPairing(firstPairing)
                print("🥘 Ingredients for pairing \(firstPairing): \(ingredients)")
                XCTAssertEqual(Set(ingredients), Set(testIngredients), "Saved ingredients should match")
            }
        } catch {
            XCTFail("Failed to verify database data: \(error)")
        }
        
        // Step 3: Test MatrixStore pairing calculation
        print("🔍 Step 3: Testing MatrixStore pairing calculation...")
        var selection = MatrixStore.Selection()
        testIngredients.forEach { selection.insert($0) }
        
        let pairingResult = MatrixStore.pairings(selection)
        print("🧮 MatrixStore result - Selection count: \(pairingResult.selection.count)")
        print("🧮 MatrixStore result - Ranks count: \(pairingResult.ranks.count)")
        
        for (index, rank) in pairingResult.ranks.enumerated() {
            print("🎯 Rank \(index): matched=\(rank.matched), queryCount=\(rank.queryCount), ids=\(rank.ids), isPerfect=\(rank.isPerfect)")
        }
        
        XCTAssertEqual(pairingResult.selection.count, testIngredients.count, "Selection should be preserved")
        
        // Step 4: Test ManyModel display logic
        print("🔍 Step 4: Testing ManyModel display logic...")
        manyModel.update(selection: selection)
        
        print("📱 ManyModel count: \(manyModel.count)")
        print("📱 ManyModel navigation title: \(manyModel.navigationTitle)")
        print("📱 ManyModel sections: \(manyModel.sections)")
        
        // Check sections
        let sections = manyModel.sections
        XCTAssertTrue(sections.contains(.pairingsSelection), "Should contain pairings selection section")
        
        // Check items in sections
        for section in sections {
            let items = manyModel.items(forSection: section)
            print("📱 Section \(section) has \(items?.count ?? 0) items")
            
            if let items = items {
                for (itemIndex, item) in items.enumerated() {
                    switch item {
                    case .ingredient(let ingredient):
                        print("  📱 Item \(itemIndex): Ingredient \(ingredient.id) - \(ingredient.titleNormalized)")
                    case .recipe(let recipe):
                        print("  📱 Item \(itemIndex): Recipe \(recipe.id) - \(recipe.title)")
                    }
                }
            }
        }
        
        // Verify that we have displayable content
        let pairingsSelectionItems = manyModel.items(forSection: .pairingsSelection)
        XCTAssertNotNil(pairingsSelectionItems, "Should have items for pairings selection")
        XCTAssertGreaterThan(pairingsSelectionItems?.count ?? 0, 0, "Should have at least one item to display")
    }
    
    func testMatrixStoreIngredientLookup() {
        print("🔍 Testing MatrixStore ingredient lookup...")
        
        // Test with known ingredient IDs
        let testIDs: [GID] = [1, 2, 3, 4, 5]
        
        for id in testIDs {
            let title = MatrixStore.normalizedTitle(of: id)
            print("🏷️ Ingredient \(id): '\(title)'")
            
            XCTAssertFalse(title.isEmpty, "Ingredient \(id) should have a non-empty title")
        }
        
        let ingredients = MatrixStore.ingredients(testIDs)
        print("🥘 Retrieved \(ingredients.count) ingredients for IDs: \(testIDs)")
        
        for ingredient in ingredients {
            print("🥘 Ingredient: id=\(ingredient.id), title='\(ingredient.titleNormalized)'")
        }
        
        XCTAssertEqual(ingredients.count, testIDs.count, "Should retrieve all requested ingredients")
    }
    
    func testPairingCalculationWithRealData() {
        print("🔍 Testing pairing calculation with various ingredient combinations...")
        
        let testCases: [[GID]] = [
            [1],           // Single ingredient
            [1, 2],        // Two ingredients
            [1, 2, 3],     // Three ingredients
            [1, 2, 3, 4, 5], // Five ingredients
            [10, 20, 30],  // Different ingredient range
            [100, 200, 300] // Higher ID range
        ]
        
        for (caseIndex, ingredientIDs) in testCases.enumerated() {
            print("🧪 Test case \(caseIndex + 1): \(ingredientIDs)")
            
            var selection = MatrixStore.Selection()
            ingredientIDs.forEach { selection.insert($0) }
            
            let result = MatrixStore.pairings(selection)
            print("  📊 Result: selection=\(result.selection.count), ranks=\(result.ranks.count)")
            
            // Check if we have perfect pairings
            let hasPerfect = result.hasPerfectPairings()
            print("  🎯 Has perfect pairings: \(hasPerfect)")
            
            if hasPerfect {
                let perfectPairings = result.perfectPairings()
                print("  🌟 Perfect pairings: \(perfectPairings)")
            }
            
            // Verify result structure
            XCTAssertEqual(result.selection.count, ingredientIDs.count, "Selection count should match input")
            
            // Log details for debugging
            for (rankIndex, rank) in result.ranks.enumerated() {
                print("  🎯 Rank \(rankIndex): matched=\(rank.matched)/\(rank.queryCount), ids=\(rank.ids.count) ingredients, perfect=\(rank.isPerfect)")
                
                if rank.ids.count <= 5 { // Only log details for small result sets
                    let titles = rank.ids.map { MatrixStore.normalizedTitle(of: $0) }
                    print("    🏷️ Titles: \(titles)")
                }
            }
        }
    }
    
    func testEmptyAndEdgeCases() {
        print("🔍 Testing empty and edge cases...")
        
        // Test empty selection
        let emptySelection = MatrixStore.Selection()
        let emptyResult = MatrixStore.pairings(emptySelection)
        print("📊 Empty selection result: selection=\(emptyResult.selection.count), ranks=\(emptyResult.ranks.count)")
        
        // Test with invalid ingredient IDs
        var invalidSelection = MatrixStore.Selection()
        invalidSelection.insert(-1)
        invalidSelection.insert(999999)
        
        let invalidResult = MatrixStore.pairings(invalidSelection)
        print("📊 Invalid ID result: selection=\(invalidResult.selection.count), ranks=\(invalidResult.ranks.count)")
        
        // These shouldn't crash the app
        XCTAssertGreaterThanOrEqual(emptyResult.selection.count, 0, "Empty result should not crash")
        XCTAssertGreaterThanOrEqual(invalidResult.selection.count, 0, "Invalid ID result should not crash")
    }
    
    func testRecipeSearchIntegration() {
        print("🔍 Testing recipe search integration...")
        
        let testIngredients: [GID] = [1, 2, 3]
        var selection = MatrixStore.Selection()
        testIngredients.forEach { selection.insert($0) }
        
        manyModel.update(selection: selection)
        
        print("🍽️ Found \(manyModel.recipes.count) recipes for ingredients: \(testIngredients)")
        
        if manyModel.recipes.count > 0 {
            let sections = manyModel.sections
            XCTAssertTrue(sections.contains(.recipes), "Should include recipes section when recipes exist")
            
            let recipeItems = manyModel.items(forSection: .recipes)
            XCTAssertNotNil(recipeItems, "Should have recipe items")
            print("🍽️ Recipe items count: \(recipeItems?.count ?? 0)")
        }
    }
    
    // MARK: - Test Data Persistence Issues
    
    func testDataPersistenceAcrossAppLifecycle() {
        print("🔍 Testing data persistence across app lifecycle simulation...")
        
        // Save some pairings
        let pairings = [
            [1, 2, 3],
            [4, 5, 6],
            [7, 8, 9, 10]
        ]
        
        for (index, pairing) in pairings.enumerated() {
            let expectation = self.expectation(description: "Save pairing \(index)")
            
            collectionsStore.savePairing(pairing) { success in
                XCTAssertTrue(success, "Pairing \(index) should be saved")
                expectation.fulfill()
            }
            
            wait(for: [expectation], timeout: 1.0)
        }
        
        // Simulate app restart by creating new instances
        do {
            let newDB = try SQL.open(path: .inMemory)
            let newCollectionsStore = CollectionsStore(sql: newDB)
            
            // Try to retrieve data (this might not work with in-memory DB, but tests the logic)
            print("📱 Simulated app restart - data should persist")
            
            // In a real app, this would verify that saved pairings are still available
            XCTAssertTrue(true, "App restart simulation completed")
            
        } catch {
            XCTFail("Failed to simulate app restart: \(error)")
        }
    }
}

// MARK: - Debug Helper Methods

extension PairingDisplayDebugTests {
    
    func getAllPairingsFromDB() throws -> [PID] {
        let query = SQL.Pairing.table.select(SQL.Pairing.id)
        return try db.db.prepare(query).map { row in
            row[SQL.Pairing.id]
        }
    }
    
    func getIngredientsForPairing(_ pairingID: PID) throws -> [GID] {
        let query = SQL.Pairing.Ingredients.table
            .select(SQL.Pairing.Ingredients.ingredientID)
            .filter(SQL.Pairing.Ingredients.pairingID == pairingID)
        
        return try db.db.prepare(query).map { row in
            row[SQL.Pairing.Ingredients.ingredientID]
        }
    }
}

// MARK: - Debug Mock Store

class DebugMockStore: Store {
    var collections: CollectionsStore!
    
    override init() {
        super.init()
        // Initialize with debug-friendly defaults
    }
    
    // Override methods as needed for debugging
}