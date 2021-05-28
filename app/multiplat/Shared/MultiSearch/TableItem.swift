//
//  TableItem.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/19/21.
//

import Foundation
import KitchenCommon

enum TableItem: Hashable {
    case ingredient(IngredientItem)
    case recipe(RecipeItem)
}

struct IngredientItem: Hashable {
    let titleNormalized: String
    let id: GID

    init(g: Ingredient) {
        id = g.id
        titleNormalized = g.titleNormalized
    }
}

struct RecipeItem: Hashable {
    let id: RID
    let url: URL?
    let title: String
    let image: URL?
    var secondaryText: String

    init(_ r: Recipe) {
        id = r.id
        title = r.title
        url = r.url
        image = r.image
        secondaryText = ""
    }
}
