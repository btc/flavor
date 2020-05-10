//
//  flavordbTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import XCTest
@testable import flavordb

class flavordbTests: XCTestCase {
    
    override func setUpWithError() throws {
        // Put setup code here. This method is called before the invocation of each test method in the class.
    }
    
    override func tearDownWithError() throws {
        // Put teardown code here. This method is called after the invocation of each test method in the class.
    }
    
    func testIngredientSearchResults() throws {
        let s = Store()
        self.measure {
            XCTAssertEqual(s.search("carrots").count, 1)
        }
    }
    
    func testPerformanceExample() throws {
        // This is an example of a performance test case.
        self.measure {
            // Put the code you want to measure the time of here.
        }
    }
    
}
