//
//  IngredientTableViewController.swift
//  catalyst
//
//  Created by Brian Tiger Chow on 7/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import UIKit
import KitchenCommon
import Combine

protocol IngredientTableViewControllerDelegate {
    func didSelectIngredient(_ ingredient: Ingredient)
}

class IngredientTableViewController: UITableViewController {

    let cellIdentifier = "cell"

    var sub: AnyCancellable?

    var delegate: IngredientTableViewControllerDelegate?
    
    var ingredients = [Ingredient]() {
        didSet {
            tableView.reloadData()
        }
    }

    init() {
        super.init(style: .plain)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        sub = Datastore.$history.assign(to: \.ingredients, on: self)
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        return ingredients.count
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        var cell = tableView.dequeueReusableCell(withIdentifier: cellIdentifier)
        if cell == nil {
            cell = UITableViewCell(style: .default, reuseIdentifier: cellIdentifier)
        }
        cell?.textLabel?.text = ingredients[indexPath.row].titleOriginal
        return cell!
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let g = ingredients[indexPath.row]
        delegate?.didSelectIngredient(g)
    }
}
