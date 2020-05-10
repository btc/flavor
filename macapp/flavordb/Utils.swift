//
//  Constants.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation

let GoldenRatio: CGFloat = 1.61803398875
let TextyHeightDefault: CGFloat = 36
let Pad: CGFloat = 10


func take(
    _ numer: CGFloat,
    of denom: CGFloat,
    wrt edge: CGRectEdge,
    from r: CGRect) ->(CGRect, CGRect) {
    
    var dim = r.height
    if [.minXEdge, .maxXEdge].contains(edge) {
        dim = r.width
    }
    return r.divided(atDistance: dim * numer / denom, from: edge)
}

extension CGRect {
    func minus(width w: CGFloat) -> CGRect {
        return self.insetBy(dx: w/2, dy: 0).offsetBy(dx: -w/2, dy: 0)
    }
}
