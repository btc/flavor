//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import Combine
import SQLite
import SwiftUI

public protocol Indexer {
    func index(ingredients: [Ingredient]) throws
    func search(query: String) throws -> [Int64]
}

public protocol IngredientActionDelegate {
    func didSelect(ingredient: Ingredient)
    func updateEntry(list id: Int64, ingredient g: Int64, state: SQL.Entries.State) throws
}

public class Store: NSObject, ObservableObject {

    private let searcher: Indexer

    private let sql: SQL

    public let inventory: InventoryStore

    public let collections: CollectionsStore

    #if os(macOS)
    public let legacy: LegacyStore
    #endif

    static public let protos: TransferContainer = Protos

    @Published
    private var listUpdates: ListViewModel? {
        didSet {
            guard let update = listUpdates else {
                return
            }
            legacyInventory = update.entries
                .filter {
                    $0.value.0 != .removed ||
                    $0.value.1.timeIntervalSinceNow > -5 // (seconds)
            }
            .keys.compactMap { MatrixStore.ingredient(withGID: $0) }
                .sorted(by: { $0.titleNormalized < $1.titleNormalized })
        }
    }

    @Published
    public private(set) var legacyInventory = [Ingredient]() // NB: O(n) inserts in this iteration

    @Published
    public private(set) var history = [Ingredient]()

    @Published
    public var selected: Ingredient? {
        didSet(prev) {
            guard let s = selected else {
                return
            }

            if let i = history.firstIndex(where: { $0.id == s.id }) {
                history.remove(at: i)
            }
            history.insert(s, at: 0)
        }
    }

    public init(url: URL? = nil, searcher: Indexer? = nil) throws {
        let location: Connection.Location? = {
            guard let url = url else {
                return nil
            }
            return .uri(url.absoluteString)
        }()
        let db = try SQL.open(path: location)
        self.sql = db
        self.searcher = searcher ?? db

        #if os(macOS)
        self.legacy = LegacyStore()
        #endif

        self.inventory = try InventoryStore()
        self.collections = CollectionsStore(sql: self.inventory.db) // TODO refactor SQL out of inventory

        super.init()
        try self.searcher.index(ingredients: Protos.ingredients)
        listUpdates = try loadViewModel(forListWithID: SQL.idOfInventoryList)
    }

    public func close() {
        sql.close()
    }

    public func getAllPairings() throws -> [(PID, [GID])] {
        try sql.retrievePairings().map { ($0.id, $0.ingredientIDs) }
    }

    public func removePairing(id: PID) throws {
        try collections.removePairing(id: id)
    }

    public func findIngredient(withID gid: GID) -> Ingredient? {
        return MatrixStore.ingredient(withGID: gid)
    }

    public func publisher(
        forList id: Int64) -> AnyPublisher<ListViewModel, Never> {

        return $listUpdates.compactMap { $0 }
            .filter { $0.id == id }
            .eraseToAnyPublisher()
    }

    public func publisher(
        forList lid: Int64, ingredient gid: Int64) -> AnyPublisher<SQL.Entries.State, Never> {

        return publisher(forList: lid)
            .compactMap { $0.entries[gid]?.0 }
            .eraseToAnyPublisher()
    }

    public func search(_ query: String) -> [Ingredient] {
        if query.isEmpty {
            return Store.protos.ingredients
        }
        let r = try! searcher.search(query: query)
        return r.compactMap { MatrixStore.ingredient(withGID: $0) }
    }

    func loadViewModel(forListWithID id: Int64) throws -> ListViewModel {


        guard let name = try sql.get(list: id)?.get(SQL.List.name) else {
            fatalError("FIXME remove this crash")
        }

        // NB: this initial implementation is inefficient but that's okay.
        // it is possible to refine it while keeping the "public API"
        // of Combine publishers the same. :pp:
        let es = try sql.allEntries(forList: id, includingRemoved: true)
            .reduce(into: Dictionary<Int64, (SQL.Entries.State, Date)>()) { dict, row in
                let id = try! row.get(SQL.Entries.ingredientID)
                let state =  SQL.Entries.State(rawValue: try row.get(SQL.Entries.state))
                let timestamp = try! row.get(SQL.Entries.updatedAt)
                dict[id] = (state!, timestamp)
        }

        return ListViewModel(name: name, id: id, entries: es)
    }
}

extension Store: IngredientActionDelegate {
    public func updateEntry(list id: Int64, ingredient g: Int64, state: SQL.Entries.State) throws {
        selected = MatrixStore.ingredient(withGID: g)
        try sql.updateEntry(list: id, ingredient: g, state: state)
        listUpdates = try loadViewModel(forListWithID: id)
    }

    public func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}
