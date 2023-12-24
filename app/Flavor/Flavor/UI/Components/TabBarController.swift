//
//  TabBarController.swift
//  Flavor
//
//  Created by Brian Tiger Chow on 11/21/21.
//

import Foundation
import UIKit
import SFSafeSymbols

class TabBarController: UITabBarController {

    override func viewDidLoad() {
        super.viewDidLoad()

        let search = DI.container.resolve(OmniSearchViewController.self)!
        search.tabBarItem = UITabBarItem(
            title: R.string.localizable.searchTabItem(),
            image: UIImage(systemSymbol: SFSymbol.magnifyingglassCircle),
            selectedImage: UIImage(systemSymbol: SFSymbol.magnifyingglassCircleFill)
        )

        let myStuff = DI.container.resolve(MyStuffViewController.self)!
        myStuff.tabBarItem = UITabBarItem(
            title: R.string.localizable.myStuffTabItem(),
            image: UIImage(systemSymbol: SFSymbol.heartTextSquare),
            selectedImage: UIImage(systemSymbol: SFSymbol.heartTextSquareFill)
        )

        viewControllers = [search, myStuff]
    }
}
