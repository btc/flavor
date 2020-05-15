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
    func updateEntry(list id: Int64, ingredient g: Int64, state: DB.Entries.State) throws
}

public class Store: NSObject {

    private let searcher: Indexer

    private let db: DB
    
    private var idToIng = Dictionary<Int64, Ingredient>()
    
    static public let protos: TransferContainer = Protos

    @Published
    private var listUpdates: ListViewModel?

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
    
    fileprivate func populateDB() {
        try! searcher.index(ingredients: Store.protos.ingredients)
        Store.protos.ingredients.forEach({ p in idToIng[p.id] = p })
    }
    
    public init(db: URL? = nil, searcher: Indexer? = nil) throws {
        let db = try DB.open(path: db?.absoluteString)
        self.db = db
        self.searcher = searcher ?? db
        super.init()
        populateDB()
        listUpdates = try loadViewModel(forListWithID: DB.idOfInventoryList)
    }

    public func close() {
        db.close()
    }

    public func publisher(
        forList id: Int64) -> AnyPublisher<ListViewModel, Never> {
        
        return $listUpdates.compactMap({ $0 })
            .filter({ $0.id == id })
            .eraseToAnyPublisher()
    }

    public func publisher(
        forList lid: Int64, ingredient gid: Int64) -> AnyPublisher<DB.Entries.State, Never> {

        return publisher(forList: lid)
            .compactMap({ $0.entries[gid] })
            .eraseToAnyPublisher()
    }

    public func search(_ query: String) -> [Ingredient] {
        if query.isEmpty {
            return Store.protos.ingredients
        }
        let r = try! searcher.search(query: query)
        return r.map({ idToIng[$0]! })
    }

    func loadViewModel(forListWithID id: Int64) throws -> ListViewModel {


        guard let name = try db.get(list: id)?.get(DB.List.name) else {
            fatalError("FIXME remove this crash")
        }

        // NB: this initial implementation is inefficient but that's okay.
        // it is possible to refine it while keeping the "public API"
        // of Combine publishers the same. :pp:
        let es = try db.allEntries(forList: id, includingRemoved: true)
            .reduce(into: Dictionary<Int64, DB.Entries.State>()) { d, row in
                let k = try! row.get(DB.Entries.ingredient_id)
                let v = try! row.get(DB.Entries.state)
                d[k] = DB.Entries.State(rawValue: v)
        }

        inventory = es
            .filter({ $0.value != .removed })
            .keys.compactMap { idToIng[$0] }
            .sorted(by: { $0.titleNormalized < $1.titleNormalized })

        return ListViewModel(name: name, id: id, entries: es)
    }
}

extension Store: IngredientActionDelegate {
    public func updateEntry(list id: Int64, ingredient g: Int64, state: DB.Entries.State) throws {
        selected = idToIng[g]
        try db.updateEntry(list: id, ingredient: g, state: state)
        listUpdates = try loadViewModel(forListWithID: id)
    }

    public func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}
