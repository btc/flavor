//
//  DBTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import XCTest
@testable import flavordb

class DBTests: XCTestCase {

    func mktmpDB(ingredients: [Ingredient] = [Ingredient]()) throws -> (DB, () -> ()) {
        let filename = UUID().uuidString
        let url = FileManager.default
            .temporaryDirectory.absoluteURL
            .appendingPathComponent(filename)
        let db = try DB.open(path: url.absoluteString, ingredients: ingredients)
        let closer = {
            db.close()
            try! FileManager.default.removeItem(at: url)

        }
        return (db, closer)
    }

    override func setUpWithError() throws {
    }

    override func tearDownWithError() throws {
    }

    func testCreateList() throws {
        let (db, close) = try mktmpDB()
        defer { close() }
        try XCTAssertEqual(0,  db.listCount())
        _ = try! db.createList(named: "test")
        try XCTAssertEqual(1,  db.listCount())
    }

    func testOpenDB() throws {
        let (_, close) = try mktmpDB()
        close()
    }

    func testRenameList() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let id = try! db.createList(named: "1")
        let expected = "2"
        try db.rename(list: id, to: expected)
        let name = try db.get(list: id)?.get(DB.List.name)

        XCTAssertEqual(expected, name)
    }

    func testRetrieveAllLists() throws {
        let (db, close) = try mktmpDB()
        defer { close() }
        let _ = try db.createList(named: "1")
        let _ = try db.createList(named: "2")
        XCTAssertEqual(2, Array(try db.allLists()).count)
    }

    func testListNamesAreUnique() throws {
        let (db, close) = try mktmpDB()
        defer { close() }
        let same = "1"
        let _ = try db.createList(named: same)
        XCTAssertThrowsError(try db.createList(named: same))
    }

    func testListNamesNonEmptyEnforced() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        XCTAssertThrowsError(try db.createList(named: ""))
    }

    func testListDeletion() throws {
        let (db, close) = try mktmpDB()
        defer { close() }
        let same = "1"

        try XCTAssertEqual(0,  db.listCount())
        let id = try db.createList(named: same)
        XCTAssertEqual(1,  try db.listCount())
        try db.delete(list: id)
        try XCTAssertEqual(0,  db.listCount())
    }

    func testIDsAreNotReused() throws {
        let (db, close) = try mktmpDB()
        defer { close() }
        let same = "1"

        let id = try db.createList(named: same)
        try db.delete(list: id)
        let new = try db.createList(named: same)
        XCTAssertNotEqual(new, id)
    }

    func testEntryDefaultsToAvailable() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let id = try db.createList(named: "inventory")
        let gid: Int64 = 1
        try db.addEntry(list: id, ingredient: gid)

        let entry = try db.getEntry(list: id, ingredient: gid)!

        let expected = ListEntryState.available.rawValue.datatypeValue
        let got = try entry.get(DB.Entries.state)

        XCTAssertEqual(expected, got)
    }

    func testAddEntry() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")

        XCTAssertEqual(0,  try db.entryCount(list: lid))
        try db.addEntry(list: lid, ingredient: 32)
        XCTAssertEqual(1,  try db.entryCount(list: lid))
    }

    func testEntryIngredientUniquenessEnforced() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let id = try db.createList(named: "inventory")
        try db.addEntry(list: id, ingredient: 33)
        XCTAssertThrowsError(try db.addEntry(list: id, ingredient: 33))
    }

    func testEntryUpdateState() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        try db.updateEntry(list: lid, ingredient: eid, state: .outOfStock)
        let e = try db.getEntry(list: lid, ingredient: eid)!
        XCTAssertEqual(
            ListEntryState.outOfStock.rawValue.datatypeValue,
            try e.get(DB.Entries.state)
        )
    }

    func testEntryDelete() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        XCTAssertEqual(1, try db.entryCount(list: lid))
        try db.removeEntry(list: lid, ingredient: eid)
        XCTAssertEqual(0, try db.entryCount(list: lid))
    }

    func testEntryUpdatedAtIsUpdated() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        let e = try db.getEntry(list: lid, ingredient: eid)!

        let state = DB.Entries.State(rawValue: try e.get(DB.Entries.state))!
        let date = try e.get(DB.Entries.updated_at)

        // updated even if no change of state
        try db.updateEntry(list: lid, ingredient: eid, state: state)

        let updated = try db.getEntry(list: lid, ingredient: eid)!.get(DB.Entries.updated_at)

        XCTAssertNotEqual(date, updated)
    }

    func testEntryCascadeOnListDelete() throws {
        let (db, close) = try mktmpDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")

        try db.addEntry(list: lid, ingredient: 1)
        try db.addEntry(list: lid, ingredient: 2)

        try db.delete(list: lid)
        XCTAssertEqual(0,  try db.entryCount(list: lid))
    }

    func testIndexUsingSQLite() throws {
        let s = Store()
        let (db, close) = try mktmpDB()
        defer { close() }

        measure {
            try! db.index(ingredients: s.protos.ingredients)
        }
    }

    func testIndexUsingDFSearcher() throws {
        let s = Store()
        let db = DFSearchIndexer()

        self.measure {
            try! db.index(ingredients: s.protos.ingredients)
        }
    }

    func testSearch() throws {
        let s = Store()
        let (db, close) = try mktmpDB()
        defer { close() }

        try db.index(ingredients: s.protos.ingredients)

        let testCases = [
            ("carrots", 1),
            ("c*", 198),
            ("bean black", 2),
            ("black bean", 2),
        ]
        for c in testCases {
            let m = try db.search(query: c.0)

            XCTAssertEqual(c.1, m.count, c.0)
        }
    }
}
