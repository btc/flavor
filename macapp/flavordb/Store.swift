//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import DFSearchKit

class Store: NSObject {
    
    let searchIndex: DFSearchIndex
    
    var urlToProto = Dictionary<String, Ingredient>()
    
    let protos: List = {
        let protodata = Bundle.main.url(forResource: "ingredients", withExtension: "protodata")!
        do {
            let blob = try Data(contentsOf: protodata)
            let data = try List(serializedData: blob)
            return data
        } catch {
            fatalError()
        }
    }()
    
    fileprivate func populateDB() {
        for p in protos.ingredients {
            let s = p.titleOriginal
            guard searchIndex.add(textURL: url(forID: p.id), text: s, canReplace: false) else {
                fatalError()
            }
        }
        searchIndex.flush()
        for p in protos.ingredients {
            urlToProto[url(forID: p.id)] = p
        }
    }
    
    override init() {
        searchIndex = DFSearchIndex.Memory()!
        super.init()
        populateDB()
    }
    
    private func url(forID id: Int32) -> String {
        return "doc-url://\(id)"
    }
    
    func search(_ query: String) -> [Ingredient] {
        let r = searchIndex.search("*\(query)*",
            limit: 1000,
            timeout: .infinity,
            options: SKSearchOptions(kSKSearchOptionDefault))
        var response = [Ingredient]()
        
        for result in r {
            guard let p = urlToProto[result.url.absoluteString] else {
                fatalError()
            }
            response.append(p)
        }
        return response
    }
}
