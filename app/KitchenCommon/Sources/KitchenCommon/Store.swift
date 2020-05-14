//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation

public protocol Indexer {
    func index(ingredients: [Ingredient]) throws
    func search(query: String) throws -> [Int64]
}

public protocol IngredientSelectionDelegate {
    func didSelect(ingredient: Ingredient)
}

public class Store: NSObject {

    private let searcher: Indexer

    internal let db: DB
    
    private var idToIng = Dictionary<Int64, Ingredient>()
    
    static public let protos: TransferContainer = {
        let protodata = Bundle.main.url(
            forResource: "ingredients",
            withExtension: "protodata")!
        do {
            let blob = try Data(contentsOf: protodata)
            let data = try TransferContainer(serializedData: blob)
            return data
        } catch {
            fatalError("protos might be corrupt")
        }
    }()
    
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
    
    public init(db: URL, searcher: Indexer? = nil) throws {
        let db = try DB.open(path: db.absoluteString)
        self.db = db
        self.searcher = searcher  ?? db
        super.init()
        populateDB()
    }

    public func close() {
        db.close()
    }

    private func dbPath() -> URL {
        let dbName = "db.sqlite"
        return try! FileManager.default.url(
            for: .applicationSupportDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: false).appendingPathComponent(dbName)
    }

    public func search(_ query: String) -> [Ingredient] {
        if query.isEmpty {
            return Store.protos.ingredients
        }
        let r = try! searcher.search(query: query)
        return r.map({ idToIng[$0]! })
    }
    
    func addToInventory(ingredientWithID id: Int64) {
        guard let g = idToIng[id] else {
            fatalError()
        }
        
        if inventory.contains(where: { $0.id == g.id }) {
            return
        }
        inventory.append(g)
        inventory.sort(by: { a, b in a.titleNormalized < b.titleNormalized })
    }

    func removeFromInventory(ingredientWithID id: Int64) {
        guard let g = idToIng[id] else {
            fatalError()
        }

        if inventory.contains(where: { $0.id == g.id }) {
            return
        }
        inventory.append(g)
        inventory.sort(by: { a, b in a.titleNormalized < b.titleNormalized })
    }
}

extension Store: IngredientSelectionDelegate {
    public func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}
