//
//  DBTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import XCTest
@testable import KitchenCommon

class SQLTests: XCTestCase {

    override func setUpWithError() throws {
    }

    override func tearDownWithError() throws {
    }

    func testPairingsAndCollections() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        // create an unassociated pairing
        _ = try db.savePairing([1,2,3])

        // create one in a specified collection
        let cid = try db.createCollection(named: "foobar")
        _ = try db.savePairing([4,5,6], collection: cid)

        // associate the first one
        let pid = try db.savePairing([1,2,3])
        try db.move(pairing: pid, toCollection: cid)

        // check collection count
        XCTAssertEqual(1, try db.allCollections().count)

        // erase the only collection
        try db.removeCollection(id: cid)
        XCTAssertEqual(0, try db.allCollections().count)
    }

    func testCreateList() throws {
        let (db, close) = try makeTempDB()
        defer { close() }
        try XCTAssertEqual(1,  db.listCount()) // inventory
        _ = try! db.createList(named: "test")
        try XCTAssertEqual(2,  db.listCount())
    }

    func testOpenDB() throws {
        let (_, close) = try makeTempDB()
        close()
    }

    func testRenameList() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let id = try! db.createList(named: "1")
        let expected = "2"
        try db.rename(list: id, to: expected)
        let name = try db.get(list: id)?.get(SQL.List.name)

        XCTAssertEqual(expected, name)
    }

    func testRetrieveAllLists() throws {
        let (db, close) = try makeTempDB()
        defer { close() }
        let _ = try db.createList(named: "1")
        let _ = try db.createList(named: "2")
        XCTAssertEqual(3, Array(try db.allLists()).count)
    }

    func testListNamesAreUnique() throws {
        let (db, close) = try makeTempDB()
        defer { close() }
        let same = "1"
        let _ = try db.createList(named: same)
        XCTAssertThrowsError(try db.createList(named: same))
    }

    func testListNamesNonEmptyEnforced() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        XCTAssertThrowsError(try db.createList(named: ""))
    }

    func testListDeletion() throws {
        let (db, close) = try makeTempDB()
        defer { close() }
        let same = "1"

        try XCTAssertEqual(1,  db.listCount())
        let id = try db.createList(named: same)
        XCTAssertEqual(2,  try db.listCount())
        try db.delete(list: id)
        try XCTAssertEqual(1,  db.listCount())
    }

    func testIDsAreNotReused() throws {
        let (db, close) = try makeTempDB()
        defer { close() }
        let same = "1"

        let id = try db.createList(named: same)
        try db.delete(list: id)
        let new = try db.createList(named: same)
        XCTAssertNotEqual(new, id)
    }

    func testEntryDefaultsToAvailable() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let id = try db.createList(named: "inventory")
        let gid: Int64 = 1
        try db.addEntry(list: id, ingredient: gid)

        let entry = try db.getEntry(list: id, ingredient: gid)!

        let expected = SQL.Entries.State.available.rawValue
        let got = try entry.get(SQL.Entries.state)

        XCTAssertEqual(expected, got)
    }

    func testAddEntry() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")

        XCTAssertEqual(0,  try db.entryCount(list: lid))
        try db.addEntry(list: lid, ingredient: 32)
        XCTAssertEqual(1,  try db.entryCount(list: lid))
    }

    func testEntryIngredientUniquenessEnforced() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let id = try db.createList(named: "inventory")
        try db.addEntry(list: id, ingredient: 33)
        XCTAssert(try db.entryCount(list: id) == 1)
        XCTAssertNoThrow(try db.addEntry(list: id, ingredient: 33))
        XCTAssert(try db.entryCount(list: id) == 1)
    }

    func testEntryUpdateState() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        try db.updateEntry(list: lid, ingredient: eid, state: .outOfStock)
        let e = try db.getEntry(list: lid, ingredient: eid)!
        XCTAssertEqual(
            SQL.Entries.State.outOfStock.rawValue,
            try e.get(SQL.Entries.state)
        )
    }

    func testEntryDelete() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        XCTAssertEqual(1, try db.entryCount(list: lid))
        try db.updateEntry(list: lid, ingredient: eid, state: .removed)
        XCTAssertEqual(0, try db.entryCount(list: lid))
    }

    func testEntryUpdatedAtIsUpdated() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")
        let eid = 2.datatypeValue
        try db.addEntry(list: lid, ingredient: eid)
        let e = try db.getEntry(list: lid, ingredient: eid)!

        let state = SQL.Entries.State(rawValue: try e.get(SQL.Entries.state))!
        let date = try e.get(SQL.Entries.updatedAt)

        // updated even if no change of state
        try db.updateEntry(list: lid, ingredient: eid, state: state)

        let updated = try db.getEntry(list: lid, ingredient: eid)!.get(SQL.Entries.updatedAt)

        XCTAssertNotEqual(date, updated)
    }

    func testEntryCascadeOnListDelete() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let lid = try db.createList(named: "inventory")

        try db.addEntry(list: lid, ingredient: 1)
        try db.addEntry(list: lid, ingredient: 2)

        try db.delete(list: lid)
        XCTAssertEqual(0,  try db.entryCount(list: lid))
    }

    func testIndexUsingSQLite() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        measure {
            try! db.index(ingredients: Store.protos.ingredients)
        }
    }

    func testIngredientSearchResults() throws {
        let (s, close) = try makeTempStore()
        defer { close() }
        self.measure {
            XCTAssertEqual(s.search("carrots").count, 1)
        }
    }

    func testSearch() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.index(ingredients: Store.protos.ingredients)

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

    func testAssocsInsertions() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        // unique
        try db.insertAssoc(a: 1, b: 2)
        XCTAssertThrowsError(try db.insertAssoc(a: 1, b: 2))

        // reflexive
        try db.insertAssoc(a: 3, b: 2)
        XCTAssertThrowsError(try db.insertAssoc(a: 2, b: 3))

        // can't point to self
        XCTAssertThrowsError(try db.insertAssoc(a: 1, b: 1))
    }

    func testInsertIngredients() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try! db.insertAssocs(ingredients: Protos.ingredients)
        XCTAssertEqual(try db.assocCount(), 38182)
    }

    func testSanityCheckCarrotsAssocs() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.index(ingredients: Protos.ingredients)

        try! db.insertAssocs(ingredients: Protos.ingredients)
        guard let carrotID = try db.search(query: "carrots").first else {
            XCTFail()
            return
        }
        let assocs = try db.getAssocs(forIngredient: carrotID)
        XCTAssertEqual(284, assocs.count)
    }

    func testGetAllAssocs() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.index(ingredients: Protos.ingredients)

        try! db.insertAssocs(ingredients: Protos.ingredients)
        guard (try db.search(query: "carrots").first) != nil else {
            XCTFail()
            return
        }
        let assocs = try db.getAllAssocs()
        XCTAssertEqual(try db.assocCount() / 2, assocs.count)
    }

    func testAssocInsertionFailsIfRunTwice() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        try db.insertAssocs(ingredients: Protos.ingredients)
        XCTAssertThrowsError(try db.insertAssocs(ingredients: Protos.ingredients))
    }

    func testRemovePairingExcludesFromRetrieval() throws {
        let (db, close) = try makeTempDB()
        defer { close() }

        let pid1 = try db.savePairing([1, 2, 3])
        _ = try db.savePairing([4, 5, 6])

        XCTAssertEqual(2, try db.retrievePairings().count)

        try db.removePairing(id: pid1)

        let remaining = try db.retrievePairings()
        XCTAssertEqual(1, remaining.count)
        XCTAssertEqual([4, 5, 6], remaining[0].ingredientIDs.sorted())
    }
}
