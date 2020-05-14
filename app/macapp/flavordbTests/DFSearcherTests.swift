//
//  DFSearcherTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/14/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import XCTest
import KitchenCommon
@testable import flavordb

class DFSearcherTests: XCTestCase {

    override func setUpWithError() throws {
        // Put setup code here. This method is called before the invocation of each test method in the class.
    }

    override func tearDownWithError() throws {
        // Put teardown code here. This method is called after the invocation of each test method in the class.
    }

    func testIndexUsingDFSearcher() throws {
        let s = Store()
        let db = DFSearchIndexer()

        self.measure {
            try! db.index(ingredients: s.protos.ingredients)
        }
    }
}
