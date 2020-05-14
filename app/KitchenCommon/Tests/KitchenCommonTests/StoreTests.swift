//
//  StoreTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/13/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import XCTest
@testable import KitchenCommon

class StoreTests: XCTestCase {

    override func setUpWithError() throws {
    }
    
    override func tearDownWithError() throws {
    }
    
    func testInventoryAdd() throws {
        let (s, close) = try makeTempStore()
        defer { close() }
        guard let g = Store.protos.ingredients.first else {
            XCTFail()
            return
        }
        s.addToInventory(ingredientWithID: g.id)
        s.removeFromInventory(ingredientWithID: g.id)
    }
    
    func testStoreCreationLatency() throws {
        var f = {}
        self.measure {
            let (_, close) = try! makeTempStore()
            f = close
        }
        f()
    }
}
