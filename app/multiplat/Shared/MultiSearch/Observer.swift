//
//  Observer.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/15/21.
//

import KitchenCommon

protocol CoordinatorObserver: AnyObject {
    func coordinatorChanged()
    func recipeSelected(r: Recipe)
    func inventoryChanged()
    func showRecipes()
    func shareSelection()
    func saveSelection()
    func shareRecipe(_ r: Recipe)
    func changeTabBar(hidden: Bool)
    func refreshTableView()
}

class Observation {
    private(set) weak var value: CoordinatorObserver?

    init(_ value: CoordinatorObserver?) {
        self.value = value
    }
}
