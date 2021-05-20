//
//  TableItem.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/19/21.
//

import Foundation
import KitchenCommon

enum TableItem: Hashable {
    case ingredient(Ingredient)
    case recipe(Recipe)
}
