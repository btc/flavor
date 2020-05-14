//
//  DFSearcher.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import KitchenCommon
import Foundation
import DFSearchKit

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
