//
//  DB.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import SQLiteMigrationManager
import SQLite

public class SQL: Indexer {

    enum DBError: Error {
        case cannotDeleteInventory
    }

    // MARK: - Common Types

    public static let idOfInventoryList: Int64 = 1

    struct List {
        static let table = Table("lists")
        static let id = Expression<Int64>("id")
        static let name = Expression<String>("name")
    }

    public struct Entries {

        public enum State: Int64 {
            case available = 0
            case outOfStock = 1
            case removed = 2 // convenience, for deletion, for consistent API
        }

        static let table = Table("list_entries")
        static let ingredientID = Expression<Int64>("ingredient_id")
        static let listID = Expression<Int64>("list_id")
        static let state = Expression<Int64>("entry_state")
        static let updatedAt = Expression<Date>("updated_at")
    }

    // MARK: - FTS Table

    struct IngredientsFTS {
        static let table = VirtualTable("ings_fts")
        static let id = Expression<Int64>("id")
        static let title = Expression<String>("title")
    }

    // MARK: - Assocs Table

    struct Assocs {
        static let table = Table("assocs")
        static let first = Expression<Int64>("first_id")
        static let second = Expression<Int64>("second_id")
    }

    // MARK: - Initialization, Lifecycle and Connection

    private var db: Connection!

    static func open(path location: Connection.Location? = nil, ingredients: [Ingredient] = [Ingredient]()) throws -> SQL  {
        let location = location ?? .inMemory
        let conn = try Connection(location, readonly: false)
        try conn.execute("PRAGMA foreign_keys = ON;")

        let db = SQL(sqlite: conn)

        let migrations = SQLiteMigrationManager(
            db: conn,
            migrations: [
                InitialMigration(db: db),
                NextMigration(db: db),
            ],
            bundle: Bundle.main)

        if !migrations.hasMigrationsTable() {
            try migrations.createMigrationsTable()
        }
        if migrations.needsMigration() {
            try migrations.migrateDatabase()
        }

        return db
    }

    private init(sqlite: Connection) {
        self.db = sqlite
    }

    func close() {
        db = nil
    }

    // MARK: - Lists and Entries

    func createList(named name: String) throws -> Int64 {
        return try db.run(List.table.insert(
            List.name <- name
        ))
    }

    func delete(list id: Int64) throws {
        if isInventory(list: id) {
            throw DBError.cannotDeleteInventory
        }
        try db.run(List.table.filter(List.id == id).delete())
    }

    func isInventory(list id: Int64) -> Bool {
        return id == SQL.idOfInventoryList
    }

    func rename(list id: Int64, to name: String) throws {
        let n = try db.run(List.table
                            .filter(List.id == id)
                            .update(List.name <- name)
        )
        if n != 1 {
            fatalError()
        }
    }

    func listCount() throws -> Int64 {
        return try db.scalar(SQL.List.table.count).datatypeValue
    }

    func get(list id: Int64) throws -> Row? {
        return try db.pluck(List.table.filter(List.id == id))
    }

    func allLists() throws -> AnySequence<Row> {
        return try db.prepare(List.table)
    }

    // a convenience method which defaults to available state
    func addEntry(list lid: Int64,
                  ingredient gid: Int64,
                  state: Entries.State = .available) throws {
        try updateEntry(list: lid, ingredient: gid, state: state)
    }

    func getEntry(list id: Int64, ingredient gid: Int64) throws -> Row? {
        let q = Entries.table.filter(
            Entries.listID == id && Entries.ingredientID == gid
        )
        return try db.pluck(q)
    }

    public func allEntries(forList id: Int64,
                           includingRemoved: Bool = false,
                           includingOutOfStock: Bool = true) throws -> AnySequence<Row> {
        var q = Entries.table.filter(Entries.listID == id)
        if !includingRemoved {
            q = q.filter(Entries.state != Entries.State.removed.rawValue)
        }
        if !includingOutOfStock {
            q = q.filter(Entries.state != Entries.State.outOfStock.rawValue)
        }
        return try db.prepare(q)
    }

    func updateEntry(list id: Int64, ingredient g: Int64, state: Entries.State) throws {

        // NB: row removal is unsupported to facilitate DB sync!

        let n = try db.run(Entries.table
                            .filter(Entries.listID == id && Entries.ingredientID == g)
                            .update(
                                Entries.state <- state.rawValue.datatypeValue,
                                Entries.updatedAt <- Date()
                            )
        )
        if n != 1 {
            try insertEntry(list: id, ingredient: g, state: state)
        }
    }

    private func insertEntry(list lid: Int64,
                             ingredient gid: Int64,
                             state: Entries.State) throws {
        let q = Entries.table.insert(
            Entries.ingredientID <- gid,
            Entries.listID <- lid,
            Entries.state <- state.rawValue,
            Entries.updatedAt <- Date()
        )
        try db.run(q)
    }

    func entryCount(list lid: Int64, includingRemoved: Bool = false) throws -> Int64 {
        var q = SQL.Entries.table.filter(Entries.listID == lid)
        if !includingRemoved {
            q = q.filter(Entries.state != Entries.State.removed.rawValue)
        }
        return try db.scalar(q.count).datatypeValue
    }

    // MARK: - FTS

    public func search(query: String) throws -> [Int64] {
        let q = IngredientsFTS.table
            .where(
                SQL.IngredientsFTS.table.match("*\(query)*")
            )
            .order([IngredientsFTS.title.asc])
            .select(IngredientsFTS.id)
        return try db.prepare(q).map {
            try $0.get(IngredientsFTS.id)
        }
    }

    public func index(ingredients: [Ingredient]) throws {

        try db.run(IngredientsFTS.table.drop(ifExists: true))

        if ingredients.count > 0 {

            let config = FTS4Config()
                .tokenizer(.Porter)
                .order(.asc)
                .prefix([1,2,3,4,5,6,7,8])
                .column(IngredientsFTS.title)
                .column(IngredientsFTS.id, [.unindexed])

            try db.run(IngredientsFTS.table.create(.FTS4(config)))

            try db.transaction {
                try ingredients.forEach {
                    try db.run(IngredientsFTS.table.insert(
                        IngredientsFTS.title <- $0.titleNormalized,
                        IngredientsFTS.id <- $0.id
                    ))
                }
            }
        }
    }

    // MARK: - Assocs

    internal func insertAssocs(ingredients: [Ingredient]) throws {
        var seen = Dictionary<Int64, Set<Int64>>()
        try db.transaction {
            try ingredients.forEach { g in
                try g.assocsIds.forEach { otherID in
                    let mi = min(g.id, otherID)
                    let ma = max(g.id, otherID)
                    if seen[mi] == nil {
                        seen[mi] = Set()
                    }
                    if mi != ma && !seen[mi]!.contains(ma) {
                        seen[mi]!.insert(ma)
                        try insertAssoc(a: mi, b: ma, ignoreCheckErrors: false)
                    }
                }
            }
        }
    }

    internal func getAssocs(forIngredient gid: Int64) throws -> [Int64] {
        let q = Assocs.table.filter(Assocs.first == gid)
        return try db.prepare(q).map { row in
            try row.get(Assocs.second)
        }
    }

    internal func insertAssoc(a: Int64, b: Int64, ignoreCheckErrors: Bool = false) throws {
        for pair in [(a, b), (b, a)] {
            let q = Assocs.table.insert(
                Assocs.first <- pair.0,
                Assocs.second <- pair.1
            )
            let SQLITE_CONSTRAINT_CHECK = 19
            do {
                try db.run(q)
            } catch let Result.error(_, code, _) where ignoreCheckErrors && code == SQLITE_CONSTRAINT_CHECK {
            }
        }
    }

    public func assocCount() throws -> Int {
        return try db.scalar(Assocs.table.count)
    }

    internal func getAllAssocs() throws -> [(Int64, Int64)] {
        let q = Assocs.table.filter(Assocs.first < Assocs.second)
        return try db.prepare(q).map { row in
            (try row.get(Assocs.first),
             try row.get(Assocs.second))
        }
    }

    fileprivate struct InitialMigration: Migration {
        var version: Int64 = 1
        let db: SQL

        init(db: SQL) {
            self.db = db
        }

        func migrateDatabase(_ db: Connection) throws {

            try db.run(List.table.create { t in
                t.column(List.id, primaryKey: .autoincrement)
                t.column(List.name,
                         unique: true,
                         check: List.name != "")
            })

            let lid = try self.db.createList(named: "Inventory")

            guard lid == SQL.idOfInventoryList else {
                fatalError("inventory creation failure: got id \(lid) but expected \(SQL.idOfInventoryList)")
            }

            try db.run(Entries.table.create { t in

                t.column(Entries.ingredientID)
                t.column(Entries.listID)
                t.column(Entries.state)
                t.column(Entries.updatedAt)

                t.check(Entries.state == Entries.State.available.rawValue
                            || Entries.state == Entries.State.outOfStock.rawValue
                            || Entries.state == Entries.State.removed.rawValue
                )
                t.foreignKey(Entries.listID,
                             references: List.table, List.id,
                             delete: .cascade
                )
                t.unique(
                    Entries.listID,
                    Entries.ingredientID
                )
            })

            try db.run(Entries.table.createIndex(Entries.listID))

            // TODO not needed anymore. can probably delete
            try db.run(Assocs.table.create { t in
                t.column(Assocs.first)
                t.column(Assocs.second)
                t.primaryKey(Assocs.first, Assocs.second)
            })
            try [Assocs.first, Assocs.second].forEach {
                try db.run(Assocs.table.createIndex($0))
            }
        }
    }
}
