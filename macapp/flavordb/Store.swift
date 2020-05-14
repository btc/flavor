//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import DFSearchKit

// TODO
// try full text in sqlite
// https://www.sqlite.org/fts5.html
// https://github.com/stephencelis/SQLite.swift/blob/master/Documentation/Index.md#full-text-search

class Store: NSObject {
    
    private let searcher: Indexer
    
    private var idToProto = Dictionary<Int64, Ingredient>()
    
    let protos: TransferContainer = {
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
    private(set) var inventory = [Ingredient]() // NB: O(n) inserts in this iteration

    @Published
    private(set) var history = [Ingredient]()
    
    @Published
    var selected: Ingredient? {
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
        try! searcher.index(ingredients: protos.ingredients)
        protos.ingredients.forEach({ p in idToProto[p.id] = p })
    }
    
    override init() {
        searcher = DFSearchIndexer()
        super.init()
        populateDB()
    }

    func search(_ query: String) -> [Ingredient] {
        if query.isEmpty {
            return protos.ingredients
        }
        let r = try! searcher.search(query: query)
        return r.map({ idToProto[$0]! })
    }
    
    func addToInventory(ingredientWithID id: Int64) {
        guard let g = idToProto[id] else {
            fatalError()
        }
        
        if inventory.contains(where: { $0.id == g.id }) {
            return
        }
        inventory.append(g)
        inventory.sort(by: { a, b in a.titleNormalized < b.titleNormalized })
    }

    func removeFromInventory(ingredientWithID id: Int64) {
        guard let g = idToProto[id] else {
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
    func didSelect(ingredient: Ingredient) {
        selected = ingredient
    }
}

protocol Indexer {
    func index(ingredients: [Ingredient]) throws
    func search(query: String) throws -> [Int64]
}

class DFSearchIndexer: Indexer {

    private let searchIndex: DFSearchIndex // TODO rename DF

    var urlToID = Dictionary<String, Int64>()

    init() {
        searchIndex = DFSearchIndex.Memory()!
    }

    func index(ingredients: [Ingredient]) throws {
        for p in ingredients {
            let s = p.titleOriginal
            guard searchIndex.add(textURL: url(forID: p.id), text: s, canReplace: false) else {
                fatalError()
            }
        }
        searchIndex.flush()
        ingredients.forEach { p in
            urlToID[url(forID: p.id)] = p.id
        }
    }

    func search(query: String) throws -> [Int64] {
        let r = searchIndex.search("*\(query)*",
            limit: 1000,
            timeout: .infinity,
            options: SKSearchOptions(kSKSearchOptionDefault))
        return r.map({ urlToID[$0.url.absoluteString]! })
    }

    private func url(forID id: Int64) -> String {
        return "doc-url://\(id)"
    }
}
