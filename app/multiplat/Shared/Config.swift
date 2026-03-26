//
//  Config.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/4/21.
//

import Foundation
import UIKit
import SwiftUI

struct Config {
    static let myStuffSymbol = "heart.text.square"
    static let myStuffSymbolFill = "heart.text.square.fill"
    static let collectionsSymbol = "bookmark"
    static let collectionsSymbolFill = "bookmark.fill"
    static let inventorySymbol = "bag"
    static let inventorySymbolRemove = "bag.badge.minus"
    static let inventorySymbolAdd = "bag.badge.plus"
    static let inventorySymbolFill = "bag.fill"
    static let grocerySymbol = "cart"
    static let grocerySymbolAdd = "cart.badge.plus"
    static let grocerySymbolFill = "cart.fill"
    static let secondaryTextColor: Color = .secondaryLabel
    static let secondaryTextUIColor: UIColor = .secondaryLabel
    struct Multi {
        static let rowTextTransform: (String) -> String = { $0.lowercased() }
        static let selectionRowColor: UIColor = .systemGray6
        static let tableStyle: UITableView.Style = .plain
        static let actionHeaderHeight: CGFloat = 40
        static let standardHeaderHeight: CGFloat = 40
        static let numRecipesOnHome = 2
    }
    struct Cliques {
        static let modeKey = "CliquesViewMode"
        static let recipeCountKey = "CliquesRecipeCount"
    }
    static let numRecipesInRecipeList = 100
    static let recipeImageMaxWidth: CGFloat = 80
    static let recipeImageMaxHeight: CGFloat = 50
    static var recipeImageMaxSize: CGSize {
        CGSize(width: recipeImageMaxWidth, height: recipeImageMaxHeight)
    }
}
