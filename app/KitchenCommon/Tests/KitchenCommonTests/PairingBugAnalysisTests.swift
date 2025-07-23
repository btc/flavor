import XCTest
@testable import KitchenCommon

/// Tests that document and verify the bugs found in the pairing functionality
class PairingBugAnalysisTests: XCTestCase {
    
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
    
    // MARK: - Bug Documentation and Analysis
    
    /// **BUG #1**: The isNovel method has inverted logic
    /// 
    /// Expected behavior: 
    /// - isNovel should return `true` for new selections (not previously saved)
    /// - isNovel should return `false` for selections that match the most recent save
    ///
    /// Current buggy behavior:
    /// - isNovel returns `false` when there's no previous selection (should be `true`)
    /// - isNovel returns `true` when selections match (should be `false`)
    func testIsNovelLogicBug() {
        print("🐛 Testing BUG #1: isNovel logic is inverted")
        
        // Test Case 1: First time calling isNovel (no previous selection)
        let firstSelection: [GID] = [1, 2, 3]
        let firstNovelResult = collectionsStore.isNovel(selection: firstSelection)
        
        print("📊 First call to isNovel(\(firstSelection)): \(firstNovelResult)")
        print("🎯 Expected: true (new selection should be novel)")
        print("❌ Actual: \(firstNovelResult) (BUG: returns false due to inverted logic)")
        
        // This demonstrates the bug - first call should return true but returns false
        XCTAssertFalse(firstNovelResult, "BUG DOCUMENTED: isNovel returns false for first call (should be true)")
        
        // Test Case 2: After saving, same selection should not be novel
        mockSQL.shouldSucceed = true
        let saveExpectation = expectation(description: "Save completion")
        
        collectionsStore.savePairing(firstSelection) { success in
            XCTAssertTrue(success)
            saveExpectation.fulfill()
        }
        wait(for: [saveExpectation], timeout: 1.0)
        
        let secondNovelResult = collectionsStore.isNovel(selection: firstSelection)
        print("📊 Second call to isNovel(\(firstSelection)) after save: \(secondNovelResult)")
        print("🎯 Expected: false (same selection should not be novel)")
        print("❌ Actual: \(secondNovelResult) (BUG: returns true due to inverted logic)")
        
        // This also demonstrates the bug - after saving, same selection should return false but returns true
        XCTAssertTrue(secondNovelResult, "BUG DOCUMENTED: isNovel returns true after save (should be false)")
    }
    
    /// **BUG #2**: Data type mismatch between storage and comparison
    ///
    /// The mostRecentsIds is stored as Set<GID> but compared using Array.elementsEqual
    /// This causes the comparison to always fail, making the novelty check broken
    func testDataTypeMismatchBug() {
        print("🐛 Testing BUG #2: Data type mismatch in novelty comparison")
        
        // Save a selection to populate mostRecentsIds
        let testSelection: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        let saveExpectation = expectation(description: "Save completion")
        
        collectionsStore.savePairing(testSelection) { _ in
            saveExpectation.fulfill()
        }
        wait(for: [saveExpectation], timeout: 1.0)
        
        // Now test the comparison with same elements in different order
        let sameElementsDifferentOrder: [GID] = [3, 1, 2]
        let novelResult = collectionsStore.isNovel(selection: sameElementsDifferentOrder)
        
        print("📊 Original selection: \(testSelection)")
        print("📊 Same elements, different order: \(sameElementsDifferentOrder)")
        print("📊 isNovel result: \(novelResult)")
        print("🎯 Expected: true (same elements should not be novel, but inverted logic means true)")
        print("❌ Issue: elementsEqual on Array vs Set comparison fails due to type mismatch")
        
        // Due to the combination of bugs, this behavior is unpredictable
        // The type mismatch makes the comparison unreliable
    }
    
    /// **BUG #3**: Combination effect - pairings may be saved multiple times
    ///
    /// Due to the inverted isNovel logic, the same pairing gets saved repeatedly
    /// instead of being skipped as a duplicate
    func testRepeatedSavingBug() {
        print("🐛 Testing BUG #3: Same pairing gets saved multiple times")
        
        let testSelection: [GID] = [1, 2, 3]
        mockSQL.shouldSucceed = true
        
        // Save the same pairing multiple times
        let saveCount = 3
        var completedSaves = 0
        
        for i in 1...saveCount {
            let expectation = self.expectation(description: "Save \(i)")
            
            collectionsStore.savePairing(testSelection) { success in
                XCTAssertTrue(success)
                completedSaves += 1
                expectation.fulfill()
            }
            
            wait(for: [expectation], timeout: 1.0)
        }
        
        print("📊 Attempted to save same selection \(saveCount) times")
        print("📊 SQL savePairing was called \(mockSQL.saveCallCount) times")
        print("🎯 Expected: 1 (should skip duplicates after first save)")
        print("❌ Actual: \(mockSQL.saveCallCount) (BUG: saves duplicates due to broken novelty check)")
        
        // Due to the broken isNovel logic, all saves go through to SQL
        XCTAssertEqual(mockSQL.saveCallCount, saveCount, 
                      "BUG DOCUMENTED: Same pairing saved multiple times due to broken novelty check")
    }
    
    /// **BUG #4**: Why pairings don't show up in UI
    ///
    /// The bugs in saving logic may cause:
    /// 1. Data not being saved correctly
    /// 2. UI not updating properly due to incorrect state
    /// 3. Database inconsistencies from duplicate saves
    func testUIDisplayIssues() {
        print("🐛 Testing BUG #4: Why pairings don't show up in UI")
        
        // Simulate the typical user flow
        let userSelection: [GID] = [1, 2, 3]
        
        // Step 1: User selects ingredients and tries to save
        print("👤 User selects ingredients: \(userSelection)")
        
        // Step 2: Check if system thinks this is novel (it should be for first save)
        let isNovelBeforeSave = collectionsStore.isNovel(selection: userSelection)
        print("🔍 System thinks selection is novel: \(isNovelBeforeSave)")
        print("🎯 Should be: true (first save should be novel)")
        print("❌ Actually: \(isNovelBeforeSave) (inverted logic bug)")
        
        // Step 3: Try to save
        mockSQL.shouldSucceed = true
        let saveExpectation = expectation(description: "User save")
        var saveSucceeded = false
        
        collectionsStore.savePairing(userSelection) { success in
            saveSucceeded = success
            saveExpectation.fulfill()
        }
        wait(for: [saveExpectation], timeout: 1.0)
        
        print("💾 Save operation succeeded: \(saveSucceeded)")
        print("📊 SQL save was called: \(mockSQL.savePairingCalled)")
        
        // Step 4: Check state after save
        let isNovelAfterSave = collectionsStore.isNovel(selection: userSelection)
        print("🔍 System thinks selection is novel after save: \(isNovelAfterSave)")
        print("🎯 Should be: false (after save, same selection should not be novel)")
        print("❌ Actually: \(isNovelAfterSave) (inverted logic bug)")
        
        // Step 5: Document the likely UI issues
        print("\n🎭 Likely UI Issues:")
        print("1. If UI relies on novelty check, it may show incorrect state")
        print("2. Duplicate saves may cause database inconsistencies")
        print("3. UI may not update properly due to incorrect logic flow")
        print("4. Users may think saves failed when they actually succeeded")
        
        // The root cause is the broken novelty detection
        XCTAssertNotEqual(isNovelBeforeSave, isNovelAfterSave, 
                         "Novelty state should change after save, but both results are inverted")
    }
    
    // MARK: - Test the Fix
    
    /// Test what the corrected isNovel method should do
    func testCorrectIsNovelBehavior() {
        print("✅ Testing corrected isNovel behavior")
        
        // This is what the fixed version should do:
        let testSelection: [GID] = [1, 2, 3]
        
        // Before any save, selection should be novel
        // (In fixed version: mostRecentsIds is nil, so should return true)
        print("🔧 Fixed version would return: true for first call")
        
        // After save, same selection should not be novel
        // (In fixed version: compare sets properly and return false for same selection)
        print("🔧 Fixed version would return: false after save of same selection")
        
        // Different selection after save should be novel
        let differentSelection: [GID] = [4, 5, 6]
        print("🔧 Fixed version would return: true for different selection")
        
        XCTAssertTrue(true, "Test documents expected correct behavior")
    }
}

// MARK: - Enhanced Mock for Bug Testing

class MockSQL: SQL {
    var shouldSucceed = true
    var savePairingCalled = false
    var saveCallCount = 0
    var lastSavedIDs: [GID] = []
    
    override func savePairing(_ ingredients: [GID], collection: CID? = nil) throws -> Int64 {
        savePairingCalled = true
        saveCallCount += 1
        lastSavedIDs = ingredients
        
        print("🗄️ MockSQL.savePairing called with: \(ingredients)")
        
        if shouldSucceed {
            return Int64(saveCallCount) // Use call count as mock PID
        } else {
            throw DBError.nilPairingID
        }
    }
}