//
//  CGRectTests.swift
//  flavordbTests
//
//  Created by Brian Tiger Chow on 5/11/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import XCTest
@testable import flavordb

class CGRectTests: XCTestCase {
    
    override func setUpWithError() throws {
        // Put setup code here. This method is called before the invocation of each test method in the class.
    }
    
    override func tearDownWithError() throws {
        // Put teardown code here. This method is called after the invocation of each test method in the class.
    }
    
    func testPaddingDoesntAffectFstMinInAffectedDimension() throws {
        for padding in [0,1] {
            let space = CGRect(x: 0, y: 0, width: 4, height: 4)
            let (fst, snd) = space.divided(1, of: 4, wrt: .minXEdge, withPadding: CGFloat(padding))

            XCTAssertEqual(fst.minY, 0)
            XCTAssertEqual(snd.minY, 0)

            XCTAssertEqual(fst.minX, 0) // primary test
        }
    }
}
