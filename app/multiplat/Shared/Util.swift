//
//  Util.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/11/21.
//

import KitchenCommon
import UIKit

func testIngredients() -> [Ingredient] {
    let a = Ingredient(id: 0, titleNormalized: "banana")
    let b = Ingredient(id: 1, titleNormalized: "honey")
    return [a, b]
}

var i: Int64 = 0

func ing(_ s: String) -> Ingredient {
    i += 1
    let g = Ingredient(id: i, titleNormalized: s)
    return g
}

#if canImport(UIKit)
extension UIApplication {
    func endEditing() {
        sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
    }
}
#endif
