//
//  HistoryViewController.swift
//  catalyst
//
//  Created by Brian Tiger Chow on 7/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Combine
import UIKit
import KitchenCommon

class HistoryViewController: UINavigationController {

    let table = IngredientTableViewController()

    init() {
        super.init(rootViewController: table)
        table.delegate = self
    }

    required init?(coder aDecoder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        navigationItem.title = "History"
    }
}

extension HistoryViewController: IngredientTableViewControllerDelegate {
    func didSelectIngredient(_ ingredient: Ingredient) {
        let vc = IngredientDetailController(ingredient: ingredient)
        pushViewController(vc, animated: true)
        Datastore.didSelect(ingredient: ingredient)
    }
}

fileprivate class IngredientDetailController: UIViewController {

    let ingredient: Ingredient

    init(ingredient: Ingredient) {
        self.ingredient = ingredient
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    override func loadView() {
        let v = IngredientDetailView()
        v.loadIngredientHtml(ingredient)
        view = v
    }
}
