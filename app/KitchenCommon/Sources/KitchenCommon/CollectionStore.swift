//
//  File.swift
//  
//
//  Created by Brian Tiger Chow on 6/5/21.
//

import Foundation

public class CollectionStore {

    public let db: SQL

    // in-memory cache for quick lookups
    public private(set) var inventory: Set<GID> = []

    init() throws {
        self.db = try SQL.open()

        inventory = Set(
            try db.allEntries(forList: SQL.idOfInventoryList)
                .map { row in try row.get(SQL.Entries.ingredientID) }
        )
    }

    public func inventory(toggle ingredient: GID) -> Bool {
        if inventory.contains(ingredient) {
            return inventory(remove: ingredient)
        } else {
            return inventory(add: ingredient)
        }
    }

    public func inventory(add ingredient: GID) -> Bool {
        do {
            try db.addEntry(list: SQL.idOfInventoryList, ingredient: ingredient)
            inventory.insert(ingredient)
            return true
        } catch {
            return false
        }
    }

    public func inventory(remove ingredient: GID) -> Bool {
        do {
            try db.updateEntry(list: SQL.idOfInventoryList, ingredient: ingredient, state: .outOfStock)
            inventory.remove(ingredient)
            return true
        } catch {
            return false
        }
    }
}
