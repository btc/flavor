//
//  ListsViewController.swift
//  catalyst
//
//  Created by Brian Tiger Chow on 7/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import UIKit

class ListsViewController: UIViewController {

    let table = UITableView()

    override func viewDidLoad() {
        super.viewDidLoad()

        navigationItem.title = "Lists"

        table.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(table)
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()

        table.frame = view.bounds
    }
}
