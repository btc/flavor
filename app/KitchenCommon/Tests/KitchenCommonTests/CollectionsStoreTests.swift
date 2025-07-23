import XCTest
@testable import KitchenCommon

class CollectionsStoreTests: XCTestCase {
    
    var collectionsStore: CollectionsStore!
    var mockSQL: MockSQL!
    
    override func setUp() {
        super.setUp()
        mockSQL = MockSQL()
        collectionsStore = CollectionsStore(sql: mockSQL)
    }
    
    override func tearDown() {
        collectionsStore = nil
        mockSQL = nil
        super.tearDown()
    }
    
    // MARK: - Test savePairing functionality
    
    func testSavePairingSuccess() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // When
        collectionsStore.savePairing(testIDs) { success in
            // Then
            XCTAssertTrue(success, "Save pairing should succeed")
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
        XCTAssertTrue(mockSQL.savePairingCalled, "SQL savePairing should be called")
        XCTAssertEqual(mockSQL.lastSavedIDs, testIDs, "Correct IDs should be passed to SQL")
    }
    
    func testSavePairingFailure() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = false
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // When
        collectionsStore.savePairing(testIDs) { success in
            // Then
            XCTAssertFalse(success, "Save pairing should fail")
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
        XCTAssertTrue(mockSQL.savePairingCalled, "SQL savePairing should be called even on failure")
    }
    
    func testSavePairingWithoutCompletion() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        
        // When - should not crash without completion handler
        collectionsStore.savePairing(testIDs)
        
        // Give time for async operation
        let expectation = self.expectation(description: "Async operation completed")
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) {
            expectation.fulfill()
        }
        wait(for: [expectation], timeout: 1.0)
        
        // Then
        XCTAssertTrue(mockSQL.savePairingCalled, "SQL savePairing should be called")
    }
    
    // MARK: - Test isNovel functionality
    
    func testIsNovelWithNoPreviousSave() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        
        // When
        let isNovel = collectionsStore.isNovel(selection: testIDs)
        
        // Then
        XCTAssertFalse(isNovel, "Should return false when no previous save exists")
    }
    
    func testIsNovelAfterSave() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // Save first
        collectionsStore.savePairing(testIDs) { _ in
            expectation.fulfill()
        }
        wait(for: [expectation], timeout: 1.0)
        
        // When - check if same selection is novel
        let isNovel = collectionsStore.isNovel(selection: testIDs)
        
        // Then
        XCTAssertTrue(isNovel, "Should return true for same selection after save")
    }
    
    func testIsNovelWithDifferentSelection() {
        // Given
        let firstIDs: [GID] = [1, 2, 3]
        let secondIDs: [GID] = [4, 5, 6]
        mockSQL.shouldSucceed = true
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // Save first selection
        collectionsStore.savePairing(firstIDs) { _ in
            expectation.fulfill()
        }
        wait(for: [expectation], timeout: 1.0)
        
        // When - check if different selection is novel
        let isNovel = collectionsStore.isNovel(selection: secondIDs)
        
        // Then
        XCTAssertFalse(isNovel, "Should return false for different selection")
    }
    
    func testSavePairingSkipsNovelSelections() {
        // Given
        let testIDs: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        let firstExpectation = self.expectation(description: "First save pairing completion called")
        let secondExpectation = self.expectation(description: "Second save pairing completion called")
        
        // Save first time
        collectionsStore.savePairing(testIDs) { success in
            XCTAssertTrue(success)
            firstExpectation.fulfill()
        }
        wait(for: [firstExpectation], timeout: 1.0)
        
        // Reset mock to track second call
        mockSQL.savePairingCalled = false
        
        // When - save same selection again
        collectionsStore.savePairing(testIDs) { success in
            XCTAssertTrue(success, "Should still return success for novel selections")
            secondExpectation.fulfill()
        }
        wait(for: [secondExpectation], timeout: 1.0)
        
        // Then
        XCTAssertFalse(mockSQL.savePairingCalled, "SQL savePairing should not be called for novel selections")
    }
    
    // MARK: - Test edge cases
    
    func testSavePairingWithEmptyArray() {
        // Given
        let emptyIDs: [GID] = []
        mockSQL.shouldSucceed = true
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // When
        collectionsStore.savePairing(emptyIDs) { success in
            XCTAssertTrue(success)
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
        
        // Then
        XCTAssertTrue(mockSQL.savePairingCalled, "Should handle empty arrays")
        XCTAssertEqual(mockSQL.lastSavedIDs, emptyIDs)
    }
    
    func testSavePairingSingleIngredient() {
        // Given
        let singleID: [GID] = [42]
        mockSQL.shouldSucceed = true
        let expectation = self.expectation(description: "Save pairing completion called")
        
        // When
        collectionsStore.savePairing(singleID) { success in
            XCTAssertTrue(success)
            expectation.fulfill()
        }
        
        wait(for: [expectation], timeout: 1.0)
        
        // Then
        XCTAssertTrue(mockSQL.savePairingCalled, "Should handle single ingredient")
        XCTAssertEqual(mockSQL.lastSavedIDs, singleID)
    }
}

// MARK: - Mock SQL Implementation

class MockSQL: SQL {
    var shouldSucceed = true
    var savePairingCalled = false
    var lastSavedIDs: [GID] = []
    
    override func savePairing(_ ingredients: [GID], collection: CID? = nil) throws -> Int64 {
        savePairingCalled = true
        lastSavedIDs = ingredients
        
        if shouldSucceed {
            return 123 // Mock pairing ID
        } else {
            throw DBError.nilPairingID
        }
    }
}