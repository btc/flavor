//
//  DB.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

import SQLiteMigrationManager
import SQLite

public class DB: Indexer {

    struct List {
        static let table = Table("lists")
        static let id = Expression<Int64>("id")
        static let name = Expression<String>("name")
    }

    struct Entries {

        enum State: Int64 {
            case available = 0
            case outOfStock = 1
        }

        static let table = Table("list_entries")
        static let ingredient_id = Expression<Int64>("ingredient_id")
        static let list_id = Expression<Int64>("list_id")
        static let state = Expression<Int64>("entry_state")
        static let updated_at = Expression<Date>("updated_at")
    }

    struct IngredientsFTS {
        static let table = VirtualTable("ings_fts")
        static let id = Expression<Int64>("id")
        static let titleOriginal = Expression<String>("title_original")
    }

    private var db: Connection!

    static func open(path: String, ingredients: [Ingredient] = [Ingredient]()) throws -> DB  {
        let conn = try Connection(path)
        try conn.execute("PRAGMA foreign_keys = ON;")

        let migrations = SQLiteMigrationManager(
            db: conn,
            migrations: [
                InitialMigration(),
            ],
            bundle: Bundle.main)

        if !migrations.hasMigrationsTable() {
            try migrations.createMigrationsTable()
        }
        if migrations.needsMigration() {
            try migrations.migrateDatabase()
        }

        return DB(sqlite: conn)
    }

    private init(sqlite: Connection) {
        self.db = sqlite
    }

    func close() {
        db = nil
    }

    func createList(named name: String) throws -> Int64 {
        return try db.run(List.table.insert(
            List.name <- name
        ))
    }

    func delete(list id: Int64) throws {
        try db.run(List.table.filter(List.id == id).delete())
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
        return try db.scalar(DB.List.table.count).datatypeValue
    }

    func get(list id: Int64) throws -> Row? {
        return try db.pluck(List.table.filter(List.id == id))
    }

    func allLists() throws -> AnySequence<Row> {
        return try db.prepare(List.table)
    }



    func addEntry(list lid: Int64,
                       ingredient gid: Int64,
                       state: Entries.State = .available) throws {
        let q = Entries.table.insert(
            Entries.ingredient_id <- gid,
            Entries.list_id <- lid,
            Entries.state <- state.rawValue,
            Entries.updated_at <- Date()
        )
        try db.run(q)
    }

    func getEntry(list id: Int64, ingredient gid: Int64) throws -> Row? {
        let q = Entries.table.filter(
            Entries.list_id == id && Entries.ingredient_id == gid
        )
        return try db.pluck(q)
    }

    func allEntries(forList id: Int64) throws -> AnySequence<Row> {
        let q = Entries.table.filter(Entries.list_id == id)
        return try db.prepare(q)
    }

    func updateEntry(list id: Int64, ingredient g: Int64, state: Entries.State) throws {
        let n = try db.run(Entries.table
            .filter(Entries.list_id == id && Entries.ingredient_id == g)
            .update(
                Entries.state <- state.rawValue.datatypeValue,
                Entries.updated_at <- Date()
            )
        )
        if n != 1 {
            fatalError()
        }
    }

    func removeEntry(list lid: Int64, ingredient gid: Int64) throws {
        let p = Entries.ingredient_id == gid && Entries.list_id == lid
        try db.run(Entries.table.filter(p).delete())
    }

    func entryCount(list lid: Int64) throws -> Int64 {
        let p = Entries.list_id == lid
        return try db.scalar(DB.Entries.table.filter(p).count).datatypeValue
    }

    public func search(query: String) throws -> [Int64] {
        let q = IngredientsFTS.table
            .where(
                DB.IngredientsFTS.table.match("*\(query)*")
            )
            .order([IngredientsFTS.titleOriginal.asc])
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
                .column(IngredientsFTS.titleOriginal)
                .column(IngredientsFTS.id, [.unindexed])

            try db.run(IngredientsFTS.table.create(.FTS4(config)))

            try db.transaction {
                try ingredients.forEach {
                    try db.run(IngredientsFTS.table.insert(
                        IngredientsFTS.titleOriginal <- $0.titleOriginal,
                        IngredientsFTS.id <- $0.id
                    ))
                }
            }
        }
    }

    fileprivate struct InitialMigration: Migration {
        var version: Int64 = 1

        func migrateDatabase(_ db: Connection) throws {

            try db.run(List.table.create { t in
                t.column(List.id, primaryKey: .autoincrement)
                t.column(List.name,
                         unique: true,
                         check: List.name != "")
            })

            try db.run(Entries.table.create { t in

                t.column(Entries.ingredient_id)
                t.column(Entries.list_id)
                t.column(Entries.state)
                t.column(Entries.updated_at)

                t.check(Entries.state == Entries.State.available.rawValue
                    || Entries.state == Entries.State.outOfStock.rawValue
                )
                t.foreignKey(Entries.list_id,
                             references: List.table, List.id,
                             delete: .cascade
                )
                t.unique(
                    Entries.list_id,
                    Entries.ingredient_id
                )
            })
            try db.run(Entries.table.createIndex(Entries.list_id))
        }
    }

}

