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
        container.register(MyStuffViewController.self) { _ in MyStuffViewController() }
        container.register(OmniSearchViewController.self) { r in
            OmniSearchViewController(
                sharePairings: r.resolve(SharePairings.self)!
            )
        }
        container.register(SharePairings.self) { _ in SharePairings() }
        return container
    }()
}
