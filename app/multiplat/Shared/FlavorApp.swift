//
//  multiplatApp.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//

import SwiftUI
import KitchenCommon

@main
struct FlavorApp: App {
    @StateObject static var store = try! Store()
    
    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(Self.store)
        }
    }
}

func testIngredients() -> [Ingredient] {
    var a = Ingredient()
    a.titleNormalized = "banana"
    a.id = 0
    
    var b = Ingredient()
    b.titleNormalized = "honey"
    b.id = 1
    return [a, b]
}

var i: Int64 = 0

func ing(_ s: String) -> Ingredient {
    i += 1
    var g = Ingredient()
    g.titleNormalized = s
    g.id = i
    return g
}

#if canImport(UIKit)
extension UIApplication {
    func endEditing() {
        sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
    }
}
#endif
