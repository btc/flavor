//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import Combine
import SwiftUI

public protocol Indexer {
    func index(ingredients: [Ingredient]) throws
    func search(query: String) throws -> [Int64]
}

public protocol IngredientActionDelegate {
    func didSelect(ingredient: Ingredient)
    func updateEntry(list id: Int64, ingredient g: Int64, state: SQL.Entries.State) throws
}

public typealias GID = Int64

public class Store: NSObject, ObservableObject {

    private let searcher: Indexer

    private let sql: SQL

    private let mem: MemStore

    private let matrix: MatrixStore

    static public let protos: TransferContainer = Protos

    @Published
    private var listUpdates: ListViewModel? {
        didSet {
            guard let update = listUpdates else {
                return
            }
            inventory = update.entries
                .filter {
                    $0.value.0 != .removed ||
                    $0.value.1.timeIntervalSinceNow > -5 // (seconds)
            }
            .keys.compactMap { mem.findIngredient(withID: $0) }
                .sorted(by: { $0.titleNormalized < $1.titleNormalized })
        }
    }

    @Published
    public private(set) var inventory = [Ingredient]() // NB: O(n) inserts in this iteration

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


    public init(db: URL? = nil, searcher: Indexer? = nil) throws {
        let db = try SQL.open(path: db?.absoluteString)
        self.sql = db
        self.searcher = searcher ?? db

        self.mem = MemStore()
        self.matrix = MatrixStore()

        super.init()
        try! self.searcher.index(ingredients: MemStore.protos.ingredients)
        listUpdates = try loadViewModel(forListWithID: SQL.idOfInventoryList)
    }

    public func close() {
        sql.close()
    }

    public func findIngredient(withTitleNorm title: String) -> Ingredient? {
        return mem.findIngredient(withTitleNorm: title)
    }

    // returns the intersecting ingredients for the given set sorted lexico
    public func getIntersection(_ gids: [GID]) -> [Ingredient] {
        var s = matrix.newSelection()
        gids.forEach { s.insert($0) }
        let results = matrix.cliques(forSelection: s, withAnLeastNMatches: s.count)
        guard let fst = results.first else {
            return []
        }
        let gs: [Ingredient] = fst.ingredients.map {
            var g = Ingredient()
            g.id = $0
            g.titleNormalized = matrix.ingredientTitle(forID: $0)
            return g
        }
        .sorted { a, b in a.titleNormalized < b.titleNormalized }
        return gs
    }

    public func findIngredient(withID gid: GID) -> Ingredient? {
        return mem.findIngredient(withID: gid)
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
        return r.compactMap { mem.findIngredient(withID: $0) }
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

    public func getCliquesDescriptions(forIngredients gids: [GID]) -> [[String]] {
        return mem.getCliquesDescriptions(forIngredients: gids, omitInputs: true)
    }
}

extension Store: IngredientActionDelegate {
    public func updateEntry(list id: Int64, ingredient g: Int64, state: SQL.Entries.State) throws {
        selected = mem.findIngredient(withID: g)
        try sql.updateEntry(list: id, ingredient: g, state: state)
        listUpdates = try loadViewModel(forListWithID: id)
    }

    public func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}
