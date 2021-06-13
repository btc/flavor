//
//  File.swift
//  
//
//  Created by Brian Tiger Chow on 6/5/21.
//

import Foundation

public typealias CID = Int32

// TODO(btc): move to common place
//
// based on guidance from:
//  https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html#//apple_ref/doc/uid/TP40010672-CH2-SW1
//
// see: "All content in this directory should be placed in a custom subdirectory
//  whose name is that of your app’s bundle identifier or your company."
func iOSApplicationDirectory(identifier: String, create: Bool = false) -> URL? {
    guard let dir = try? FileManager.default.url(
        for: .applicationSupportDirectory,
        in: .userDomainMask,
        appropriateFor: .none,
        create: false
    ).appendingPathComponent(identifier) else {
        print("failed to construct URL representation of application support subdirectory")
        return nil
    }

    if !create {
        return dir
    }
    do {
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true, attributes: nil)
    } catch {
        print("failed to CREATE application support subdirectory")
        return nil
    }
    return dir
}

public class InventoryStore {

    public let db: SQL

    private var inventory: [GID : SQL.Entries.State]

    init() throws {

        guard let id = Bundle.main.bundleIdentifier else {
            fatalError("no bundle identifier")
        }
        guard let dir = iOSApplicationDirectory(identifier: id, create: true) else {
            fatalError("failed to open application directory")
        }
        let dbPath = dir.appendingPathComponent("throwaway-db-2.sqlite")


            let db = try SQL.open(path: .uri(dbPath.absoluteString))
        self.db = db

        self.inventory = try Self.loadInventory(db)
    }

    public func availableInventory() -> [Ingredient] {
        let ids = inventory
            .filter { (_, v) in v == SQL.Entries.State.available }
            .map { (k, _) in k }
        return MatrixStore.ingredients(ids)
    }

    public func availableInventoryIds() -> [GID] {
        let ids = inventory
            .filter { (_, v) in v == SQL.Entries.State.available }
            .map { (k, _) in k }
        return ids
    }

    public func inventory(toggle ingredient: GID) -> Bool {
        if inventory(contains: ingredient) {
            return inventory(remove: ingredient)
        } else {
            return inventory(add: ingredient)
        }
    }

    public func inventory(add ingredient: GID) -> Bool {
        do {
            try db.addEntry(list: SQL.idOfInventoryList, ingredient: ingredient)
            inventory[ingredient] = .available
            return true
        } catch {
            return false
        }
    }

    public func inventory(remove ingredient: GID, outOfStock: Bool = true) -> Bool {
        do {
            try db.updateEntry(list: SQL.idOfInventoryList, ingredient: ingredient, state: outOfStock ? .outOfStock : .removed)
            inventory[ingredient] = .outOfStock
            return true
        } catch {
            return false
        }
    }

    public func inventory(contains ingredient: GID, state: SQL.Entries.State = .available) -> Bool {
        inventory[ingredient] == state
    }

    private static func loadInventory(_ sql: SQL) throws -> Dictionary<GID, SQL.Entries.State> {
        return Dictionary(
            uniqueKeysWithValues: try sql.allEntries(forList: SQL.idOfInventoryList)
                .map { row in
                    (
                        try row.get(SQL.Entries.ingredientID),
                        try SQL.Entries.State(rawValue: row.get(SQL.Entries.state))!
                    )
            }
        )
    }

    // MARK: - Collections / Pairings

    public func savePairing(_ ids: [GID], collection: CID? = nil, completionHandler: ((Bool) -> Void)? = nil) {
        completionHandler?(false)
//        do {
//            let lid = try db.createList()
//            try db.addEntries(list: lid, ingredient: ids)
//            try db.add(list: lid, to: collection)
//            completionHandler?(true)
//        } catch {
//            completionHandler?(false)
//        }
    }

    // TODO delete a collection
}
