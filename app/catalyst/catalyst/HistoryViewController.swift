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

class HistoryViewController: UIViewController {

    let table = IngredientTableViewController()

    override func viewDidLoad() {
        super.viewDidLoad()

        addChild(table)
        view.addSubview(table.view)
        table.delegate = self
        navigationItem.title = "History"
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        table.view.frame = view.bounds
    }
}

extension HistoryViewController: IngredientTableViewControllerDelegate {
    func didSelectIngredient(_ ingredient: Ingredient) {

        Datastore.didSelect(ingredient: ingredient)

        guard let nc = navigationController else {
            fatalError() // TODO remove with logging before any major release
        }
        let vc = IngredientDetailController(ingredient: ingredient)
        nc.pushViewController(vc, animated: true)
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
