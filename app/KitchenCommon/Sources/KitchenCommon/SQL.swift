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

public typealias CID = Int64
public typealias PID = Int64

public class SQL: Indexer {

    enum DBError: Error {
        case cannotDeleteInventory
        case nilPairingID
    }

    // MARK: - Common Types

    public static let idOfInventoryList: Int64 = 1

    struct Sync {
        static let removed = Expression<Bool>("removed")
        static let updatedAt = Expression<Date>("updated_at")
    }

    // MARK: - Collections Tables

    struct Collection {
        static let table = Table("collections")
        static let id = Expression<Int64>("id")
        static let name = Expression<String>("name")
    }

    struct Pairing {
        static let table = Table("pairings")
        static let id = Expression<Int64>("id")
        static let collection = Expression<Int64?>("collection_id")

        public struct Ingredients {
            static let table = Table("pairing_ingredients")
            static let pairingID = Expression<Int64>("pairing_id")
            static let ingredientID = Expression<Int64>("ingredient_id")
        }
    }

    // MARK: - Data Models

    public struct PairingData {
        public let id: PID
        public let ingredientIDs: [GID]
    }

    // MARK: - List Table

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
                CollectionsMigration(db: db),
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

    public func entriesWithState(forList id: Int64,
                                 state: Entries.State) throws -> [GID] {
        let q = Entries.table
            .filter(Entries.listID == id && Entries.state == state.rawValue)
            .select(Entries.ingredientID)
        return try db.prepare(q).map { row in
            row[Entries.ingredientID]
        }
    }

    public func recentlyChangedEntries(forList id: Int64,
                                       to state: Entries.State,
                                       within duration: TimeInterval) throws -> [GID] {
        let cutoff = Date().addingTimeInterval(-duration)
        let q = Entries.table
            .filter(Entries.listID == id
                    && Entries.state == state.rawValue
                    && Entries.updatedAt >= cutoff)
            .select(Entries.ingredientID)
        return try db.prepare(q).map { row in
            row[Entries.ingredientID]
        }
    }

    public func batchUpdateEntries(forList id: Int64,
                                   from: Entries.State,
                                   to: Entries.State) throws {
        try db.run(Entries.table
            .filter(Entries.listID == id && Entries.state == from.rawValue)
            .update(
                Entries.state <- to.rawValue,
                Entries.updatedAt <- Date()
            )
        )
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

    // MARK: - Collection Methods

    func allCollections() throws -> [CID] {
        let query = Collection.table
            .filter(Sync.removed == false)
            .select(Collection.id)
        return try db.prepare(query).map { row in
            row[Collection.id]
        }
    }

    func createCollection(named name: String) throws -> CID {
        return try db.run(Collection.table.insert(
            Collection.name <- name,
            Sync.updatedAt <- Date()
        ))
    }

    func removeCollection(id: CID) throws {
        try db.run(Collection.table
                    .filter(Collection.id == id)
                    .update(
                        Sync.removed <- true,
                        Sync.updatedAt <- Date()
                    )
        )
    }

    func removePairing(id: PID) throws {
        try db.run(Pairing.table
                    .filter(Pairing.id == id)
                    .update(
                        Sync.removed <- true,
                        Sync.updatedAt <- Date()
                    )
        )
    }

    func move(pairing: PID, toCollection c: CID) throws {
        let entry = Pairing.table.filter(
            Pairing.id == pairing
        )
        try db.run(entry.update(
            Pairing.collection <- c,
            Sync.updatedAt <- Date()
        ))
    }

    func savePairing(_ ingredients: [GID], collection: CID? = nil) throws -> Int64 {

        var pairingID: Int64? = nil

        try db.transaction {

            pairingID = try db.run(Pairing.table.insert(
                Pairing.collection <- collection,
                Sync.updatedAt <- Date()
            ))

            guard let pairingID = pairingID else {
                throw DBError.nilPairingID
            }

            for ingredientID in ingredients {
                try db.run(Pairing.Ingredients.table.insert(
                    Pairing.Ingredients.ingredientID <- ingredientID,
                    Pairing.Ingredients.pairingID <- pairingID,
                    Sync.updatedAt <- Date()
                ))
            }
        }

        guard let pairingID = pairingID else {
            throw DBError.nilPairingID
        }
        return pairingID
    }

    func retrievePairings() throws -> [PairingData] {
        var pairings = [PairingData]()

        let pairingIDs = try db.prepare(Pairing.table.select(Pairing.id).filter(Sync.removed == false))
        for pairing in pairingIDs {
            let pairingID = try pairing.get(Pairing.id)

            let ingredientsQuery = Pairing.Ingredients.table
                .filter(Pairing.Ingredients.pairingID == pairingID)
                .select(Pairing.Ingredients.ingredientID)

            var ingredientIDs = [GID]()
            for ingredient in try db.prepare(ingredientsQuery) {
                let ingredientID = try ingredient.get(Pairing.Ingredients.ingredientID)
                ingredientIDs.append(ingredientID)
            }

            let pairingData = PairingData(id: pairingID, ingredientIDs: ingredientIDs)
            pairings.append(pairingData)
        }

        return pairings
    }

    // MARK: - Migrations

    struct CollectionsMigration: Migration {
        var version: Int64 = 4
        let db: SQL

        init(db: SQL) {
            self.db = db
        }

        func addLWWElementSetColumns(_ t: TableBuilder) {
            t.column(Sync.removed, defaultValue: false)
            t.column(Sync.updatedAt)
        }

        func migrateDatabase(_ db: Connection) throws {


            try db.run(Collection.table.create { t in
                t.column(Collection.id, primaryKey: .autoincrement)
                t.column(Collection.name,
                         check: Collection.name != ""
                )

                addLWWElementSetColumns(t)
            })

            try db.run(Pairing.table.create { t in
                t.column(Pairing.id, primaryKey: .autoincrement)
                t.column(Pairing.collection, references: Collection.table, Collection.id)

                addLWWElementSetColumns(t)
            })

            try db.run(Pairing.Ingredients.table.create { t in
                t.column(Pairing.Ingredients.ingredientID)
                t.column(Pairing.Ingredients.pairingID, references: Pairing.table, Pairing.id)

                addLWWElementSetColumns(t)

                t.unique(Pairing.Ingredients.ingredientID,
                         Pairing.Ingredients.pairingID
                )
            })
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
