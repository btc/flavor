//
//  Constants.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation

let AppName = "flavorDB"
let GoldenRatio: CGFloat = 1.61803398875
let TextyHeightDefault: CGFloat = 36
let DefaultPadding: CGFloat = 10

extension CGRect {
    func minus(width w: CGFloat) -> CGRect {
        return self.insetBy(dx: w/2, dy: 0).offsetBy(dx: -w/2, dy: 0)
    }
    
    func minus(height h: CGFloat) -> CGRect {
        return self.insetBy(dx: 0, dy: h/2).offsetBy(dx: 0, dy: -h/2)
    }
    
    func divided(
        _ numer: CGFloat,
        of denom: CGFloat,
        wrt edge: CGRectEdge,
        withPadding p: CGFloat = 0) ->(CGRect, CGRect) {
        
        let isVertical = [.minXEdge, .maxXEdge].contains(edge)
        let isMax = [.maxXEdge, .maxYEdge].contains(edge)
        if isMax {
           // fatalError("not implemented")
        }
        let dim = isVertical ? width : height
        let padCorrect = isMax ? -1.0 : 1.0
        let (s, r) = divided(
            atDistance: (dim * numer / denom) - (p*CGFloat(padCorrect))/2,
            from: edge)
        let rem = isVertical
            ? r.offsetBy(dx: p, dy: 0).minus(width: p)
            : r.offsetBy(dx: 0, dy: p).minus(height: p)
        return (s, rem)
    }
}
