//
//  StoreTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import XCTest
@testable import KitchenCommon

class StoreTests: XCTestCase {

    override func setUpWithError() throws {
    }
    
    override func tearDownWithError() throws {
    }

    func testStoreCreationLatency() throws {
        var f = {}
        self.measure {
            let (_, close) = try! makeTempStore()
            f = close
        }
        f()
    }

    func testInitCliqueMemberships() throws {
        let _ = LegacyStore() // implicit
    }

    func testEntriesWithState() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .available)
        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 2, state: .outOfStock)
        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 3, state: .outOfStock)
        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 4, state: .removed)

        let outOfStock = try db.entriesWithState(
            forList: SQL.idOfInventoryList,
            state: .outOfStock
        )
        XCTAssertEqual(Set(outOfStock), Set([2, 3]))

        let available = try db.entriesWithState(
            forList: SQL.idOfInventoryList,
            state: .available
        )
        XCTAssertEqual(available, [1])
    }

    func testBatchUpdateEntries() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .outOfStock)
        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 2, state: .outOfStock)
        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 3, state: .available)

        try db.batchUpdateEntries(
            forList: SQL.idOfInventoryList,
            from: .outOfStock,
            to: .removed
        )

        let outOfStock = try db.entriesWithState(
            forList: SQL.idOfInventoryList,
            state: .outOfStock
        )
        XCTAssertEqual(outOfStock, [])

        let removed = try db.entriesWithState(
            forList: SQL.idOfInventoryList,
            state: .removed
        )
        XCTAssertEqual(Set(removed), Set([1, 2]))

        let available = try db.entriesWithState(
            forList: SQL.idOfInventoryList,
            state: .available
        )
        XCTAssertEqual(available, [3])
    }

    func testRecentlyChangedEntries() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .available)

        let recent = try db.recentlyChangedEntries(
            forList: SQL.idOfInventoryList,
            to: .available,
            within: 60
        )
        XCTAssertEqual(recent, [1])

        let recentOOS = try db.recentlyChangedEntries(
            forList: SQL.idOfInventoryList,
            to: .outOfStock,
            within: 60
        )
        XCTAssertEqual(recentOOS, [])
    }
}
