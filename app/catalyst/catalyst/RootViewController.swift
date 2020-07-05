//
//  RootViewController.swift
//  catalyst
//
//  Created by Brian Tiger Chow on 5/14/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import UIKit

class RootViewController: UITabBarController {

    override func viewDidLoad() {
        super.viewDidLoad()

        let listsVC = UINavigationController(rootViewController: ListsViewController())
        listsVC.tabBarItem = UITabBarItem(tabBarSystemItem: .bookmarks, tag: 3)

        let searchVC = UINavigationController(rootViewController: BrowseViewController())
        searchVC.tabBarItem = UITabBarItem(tabBarSystemItem: .search, tag: 1)

        let historyVC = UINavigationController(rootViewController: HistoryViewController())
        historyVC.tabBarItem = UITabBarItem(tabBarSystemItem: .history, tag: 4)

        viewControllers = [listsVC, searchVC, historyVC]
        selectedViewController = searchVC
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
    }
}
