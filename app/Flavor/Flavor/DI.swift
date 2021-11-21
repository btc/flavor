//
//  DI.swift
//  Flavor
//
//  Created by Brian Tiger Chow on 11/21/21.
//

import KitchenCommon
import Swinject

class DI {
    static let container: Container = {
        let container = Container()
        container.register(Store.self) { _ in try! Store() }
        container.register(TabBarController.self) { _ in TabBarController() }
        // UINavigationController(rootViewController: MyStuffViewController(store: store))
        return container
    }()
}
