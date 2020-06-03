//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import Combine

public protocol Indexer {
    func index(ingredients: [Ingredient]) throws
    func search(query: String) throws -> [Int64]
}

public protocol IngredientActionDelegate {
    func didSelect(ingredient: Ingredient)
    func updateEntry(list id: Int64, ingredient g: Int64, state: SQL.Entries.State) throws
}

public typealias GID = Int64

public class Store: NSObject {

    private let searcher: Indexer

    private let sql: SQL
    
    private var idToIng = Dictionary<GID, Ingredient>()
    private var titleNormToIng = Dictionary<String, Ingredient>()
    
    static public let protos: TransferContainer = Protos

    private var cliqueMemberships = Dictionary<GID, Set<Int>>()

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
                .keys.compactMap { idToIng[$0] }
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

    internal func initCliqueMemberships() {
        for g in Protos.ingredients {
            cliqueMemberships[g.id] = Set()
        }
        for (index, clique) in Protos.cliques.enumerated() {
            for id in clique.ids {
                cliqueMemberships[id]?.insert(index)
            }
        }
    }

    public func getCliquesDescriptions(forIngredients gids: GID...) -> [[String]] {
        return getCliquesDescriptions(forIngredients: gids)
    }

    public func getCliquesDescriptions(forIngredients gids: [GID]) -> [[String]] {

        let memberships = gids.compactMap { cliqueMemberships[$0] }
        let union = memberships.reduce(into: Set<Int>()) { result, curr in
            result.formUnion(curr)
        }
        let intersection = memberships.reduce(into: union) { result, curr in
            result.formIntersection(curr)
        }
        let cliques: [[Int64]] = intersection.map { Protos.cliques[$0].ids }
        return cliques.map { clique in
            clique.map { id in
                idToIng[id]!.titleNormalized
            }.sorted()
        }
    }
    
    fileprivate func populateDB() {
        try! searcher.index(ingredients: Store.protos.ingredients)
        Store.protos.ingredients.forEach { p in idToIng[p.id] = p }
        Store.protos.ingredients.forEach { p in titleNormToIng[p.titleNormalized] = p }
    }
    
    public init(db: URL? = nil, searcher: Indexer? = nil) throws {
        let db = try SQL.open(path: db?.absoluteString)
        self.sql = db
        self.searcher = searcher ?? db
        super.init()
        populateDB()
        initCliqueMemberships()
        listUpdates = try loadViewModel(forListWithID: SQL.idOfInventoryList)
    }

    public func close() {
        sql.close()
    }

    public func findIngredient(withTitleNorm title: String) -> Ingredient? {
        return titleNormToIng[title]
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
        return r.map { idToIng[$0]! }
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
        selected = idToIng[g]
        try sql.updateEntry(list: id, ingredient: g, state: state)
        listUpdates = try loadViewModel(forListWithID: id)
    }

    public func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}
