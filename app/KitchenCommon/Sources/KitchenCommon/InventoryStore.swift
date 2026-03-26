//
//  File.swift
//  
//
//  Created by Brian Tiger Chow on 6/5/21.
//

import Foundation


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

    public func available() -> [Ingredient] {
        let ids = inventory
            .filter { (_, v) in v == SQL.Entries.State.available }
            .map { (k, _) in k }
        return MatrixStore.ingredients(ids)
    }

    public func IdsOfAvailable() -> [GID] {
        let ids = inventory
            .filter { (_, v) in v == SQL.Entries.State.available }
            .map { (k, _) in k }
        return ids
    }

    public func items(in state: SQL.Entries.State) -> [Ingredient] {
        let ids = inventory
            .filter { (_, v) in v == state }
            .map { (k, _) in k }
        return MatrixStore.ingredients(ids)
            .sorted { $0.titleNormalized.lowercased() < $1.titleNormalized.lowercased() }
    }

    public func recentlyChanged(to state: SQL.Entries.State,
                                within duration: TimeInterval) -> [Ingredient] {
        do {
            let ids = try db.recentlyChangedEntries(
                forList: SQL.idOfInventoryList,
                to: state,
                within: duration
            )
            return MatrixStore.ingredients(ids)
                .sorted { $0.titleNormalized.lowercased() < $1.titleNormalized.lowercased() }
        } catch {
            return []
        }
    }

    public func batchUpdate(from: SQL.Entries.State, to: SQL.Entries.State) -> Bool {
        do {
            try db.batchUpdateEntries(
                forList: SQL.idOfInventoryList,
                from: from,
                to: to
            )
            // Update in-memory cache
            for (gid, state) in inventory {
                if state == from {
                    inventory[gid] = to
                }
            }
            return true
        } catch {
            return false
        }
    }

    public func toggle(ingredient: GID) -> Bool {
        if contains(ingredient: ingredient) {
            return remove(ingredient: ingredient)
        } else {
            return add(ingredient: ingredient)
        }
    }

    public func add(ingredient: GID) -> Bool {
        do {
            try db.addEntry(list: SQL.idOfInventoryList, ingredient: ingredient)
            inventory[ingredient] = .available
            return true
        } catch {
            return false
        }
    }

    public func remove(ingredient: GID, justOutOfStock: Bool = true) -> Bool {
        do {
            try db.updateEntry(list: SQL.idOfInventoryList, ingredient: ingredient, state: justOutOfStock ? .outOfStock : .removed)
            inventory[ingredient] = justOutOfStock ? .outOfStock : .removed
            return true
        } catch {
            return false
        }
    }

    public func contains(ingredient: GID, state: SQL.Entries.State = .available) -> Bool {
        inventory[ingredient] == state
    }

    private static func loadInventory(_ sql: SQL) throws -> Dictionary<GID, SQL.Entries.State> {
        return Dictionary(
            uniqueKeysWithValues: try sql.allEntries(forList: SQL.idOfInventoryList)
                .map { row in
                    (
                        row[SQL.Entries.ingredientID],
                        SQL.Entries.State(rawValue: row[SQL.Entries.state])!
                    )
                }
        )
    }
}
