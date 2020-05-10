//
//  Store.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

class Store: NSObject {
    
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
    }
    
    override init() {
        super.init()
        populateDB()
    }
}
