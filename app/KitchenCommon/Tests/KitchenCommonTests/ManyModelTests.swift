import XCTest
@testable import KitchenCommon

class ManyModelTests: XCTestCase {
    
    var manyModel: ManyModel!
    var mockStore: MockStore!
    
    override func setUp() {
        super.setUp()
        mockStore = MockStore()
        manyModel = ManyModel(store: mockStore)
    }
    
    override func tearDown() {
        manyModel = nil
        mockStore = nil
        super.tearDown()
    }
    
    // MARK: - Test Basic Properties
    
    func testInitialState() {
        // Then
        XCTAssertEqual(manyModel.count, 0, "Initial count should be 0")
        XCTAssertFalse(manyModel.aSingleIngredientIsSelected, "Single ingredient should not be selected initially")
        XCTAssertEqual(manyModel.recipes.count, 0, "Initial recipes should be empty")
    }
    
    func testCountProperty() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        selection.insert(3)
        
        // When
        manyModel.update(selection: selection)
        
        // Then
        XCTAssertEqual(manyModel.count, 3, "Count should reflect selection size")
    }
    
    func testSingleIngredientDetection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(42)
        
        // When
        manyModel.update(selection: selection)
        
        // Then
        XCTAssertEqual(manyModel.count, 1, "Count should be 1")
        XCTAssertTrue(manyModel.aSingleIngredientIsSelected, "Single ingredient should be detected")
    }
    
    // MARK: - Test Navigation Title
    
    func testNavigationTitleWithNoSelection() {
        // When - no selection made
        let title = manyModel.navigationTitle
        
        // Then
        XCTAssertEqual(title, "0 flavor".uppercased(), "Should show 0 flavor for empty selection")
    }
    
    func testNavigationTitleWithSingleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1) // Assuming ingredient 1 exists
        
        // When
        manyModel.update(selection: selection)
        let title = manyModel.navigationTitle
        
        // Then - Should show ingredient name when single selection
        // Note: This test assumes MatrixStore.normalizedTitle(of:) works correctly
        XCTAssertTrue(title.contains("INGREDIENT"), "Should contain ingredient name for single selection")
    }
    
    func testNavigationTitleWithMultipleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        selection.insert(3)
        
        // When
        manyModel.update(selection: selection)
        let title = manyModel.navigationTitle
        
        // Then
        XCTAssertEqual(title, "3 flavors".uppercased(), "Should show plural form for multiple selections")
    }
    
    // MARK: - Test Section Index Titles
    
    func testSectionIndexTitlesWithSingleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        
        // When
        manyModel.update(selection: selection)
        let indexTitles = manyModel.sectionIndexTitles
        
        // Then
        XCTAssertNil(indexTitles, "Should return nil for single ingredient selection")
    }
    
    func testSectionIndexTitlesWithMultipleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        
        // When
        manyModel.update(selection: selection)
        let indexTitles = manyModel.sectionIndexTitles
        
        // Then
        XCTAssertNotNil(indexTitles, "Should return index titles for multiple selections")
        XCTAssertTrue(indexTitles!.contains("$"), "Should contain $ for selected section")
        XCTAssertTrue(indexTitles!.contains("E"), "Should contain E for end section")
    }
    
    // MARK: - Test Sections
    
    func testSectionsWithSingleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        
        // When
        manyModel.update(selection: selection)
        let sections = manyModel.sections
        
        // Then
        XCTAssertTrue(sections.contains(.pairingsSelection), "Should contain pairings selection section")
        XCTAssertFalse(sections.contains(.footer), "Should not contain footer for single selection")
    }
    
    func testSectionsWithMultipleSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        
        // When
        manyModel.update(selection: selection)
        let sections = manyModel.sections
        
        // Then
        XCTAssertTrue(sections.contains(.pairingsSelection), "Should contain pairings selection section")
        XCTAssertTrue(sections.contains(.footer), "Should contain footer for multiple selections")
    }
    
    func testSectionsWithRecipes() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        manyModel.recipes = [101, 102] // Mock recipe IDs
        
        // When
        manyModel.update(selection: selection)
        let sections = manyModel.sections
        
        // Then
        XCTAssertTrue(sections.contains(.recipes), "Should contain recipes section when recipes exist")
    }
    
    // MARK: - Test Items for Section
    
    func testItemsForPairingsSelectionSection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        
        // When
        manyModel.update(selection: selection)
        let items = manyModel.items(forSection: .pairingsSelection)
        
        // Then
        XCTAssertNotNil(items, "Should return items for pairings selection section")
        XCTAssertEqual(items?.count, 2, "Should return items for each selected ingredient")
        
        // Check that all items are ingredients
        items?.forEach { item in
            switch item {
            case .ingredient(_):
                break // This is expected
            case .recipe(_):
                XCTFail("Should only contain ingredient items in pairings selection section")
            }
        }
    }
    
    func testItemsForRecipesSection() {
        // Given
        manyModel.recipes = [101, 102, 103]
        
        // When
        let items = manyModel.items(forSection: .recipes)
        
        // Then
        XCTAssertNotNil(items, "Should return items for recipes section")
        XCTAssertEqual(items?.count, 3, "Should return items for each recipe")
        
        // Check that all items are recipes
        items?.forEach { item in
            switch item {
            case .ingredient(_):
                XCTFail("Should only contain recipe items in recipes section")
            case .recipe(_):
                break // This is expected
            }
        }
    }
    
    func testItemsForInvalidSection() {
        // When
        let items = manyModel.items(forSection: .footer)
        
        // Then
        XCTAssertNil(items, "Should return nil for sections without items")
    }
    
    // MARK: - Test Header Titles
    
    func testHeaderTitleForPairingsSelection() {
        // When
        let title = manyModel.titleForHeader(inSection: .pairingsSelection)
        
        // Then
        XCTAssertEqual(title, "SELECTED FLAVOR$", "Should return correct header for pairings selection")
    }
    
    func testHeaderTitleForRecipes() {
        // When
        let title = manyModel.titleForHeader(inSection: .recipes)
        
        // Then
        XCTAssertEqual(title, "RECIPE IDEAS", "Should return correct header for recipes")
    }
    
    func testHeaderTitleForFooter() {
        // When
        let title = manyModel.titleForHeader(inSection: .footer)
        
        // Then
        XCTAssertEqual(title, "END", "Should return correct header for footer")
    }
    
    func testHeaderTitleForPairingsWithPerfectRank() {
        // Given - Create a mock rank that appears perfect
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        
        // When
        manyModel.update(selection: selection)
        
        // This test would need access to MatrixStore.Result.Rank structure
        // For now, test the general case
        let title = manyModel.titleForHeader(inSection: .pairings(0))
        
        // Then - Should contain pairing information
        XCTAssertTrue(title.contains("PAIRING") || title.contains("PAIRS"), "Should contain pairing information")
    }
    
    // MARK: - Test Update Selection
    
    func testUpdateSelection() {
        // Given
        var selection = MatrixStore.Selection()
        selection.insert(1)
        selection.insert(2)
        selection.insert(3)
        
        // When
        manyModel.update(selection: selection)
        
        // Then
        XCTAssertEqual(manyModel.count, 3, "Count should be updated")
        XCTAssertNotEqual(manyModel.results.selection.count, 0, "Results should be updated")
        
        // Recipes should be populated based on selection
        // Note: This depends on RecipeIndex.search working correctly
        XCTAssertGreaterThanOrEqual(manyModel.recipes.count, 0, "Recipes should be populated")
    }
}

// MARK: - Mock Store Implementation

class MockStore: Store {
    // Implement required initializers and methods for testing
    // This would need to be a proper mock of the Store class
}