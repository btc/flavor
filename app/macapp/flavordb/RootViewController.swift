//
//  RootView.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/7/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Combine
import KitchenCommon
import Foundation
import AppKit

// TODO try to use NSSplitViewController
// https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/SplitViewExample/ExampleApplicationController.swift


class RootViewController: NSViewController {
    
    let store: Store
    
    let searchVC: SearchViewController
    
    let listings: ListingStackViewController

    let tabVC: NSTabViewController = NSTabViewController()
    let detailVC: DetailViewController
    let combinationsVC: NSViewController

    var indexSub: AnyCancellable?
    
    init(store: Store) {
        self.store = store
        searchVC = SearchViewController(store: store)
        listings = ListingStackViewController(store: store)
        detailVC = DetailViewController(store: store)
        combinationsVC = CombinationsViewController(store: store)

        super.init(nibName: nil, bundle: nil)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    
    override func loadView() {
        
        // the window's initial configuration
        
        let w = CGFloat(1000.0)
        let h = CGFloat(w / GoldenRatio)
        let view = NSView(frame: NSMakeRect(0, 0, w, h))
        view.wantsLayer = true
        view.layer?.backgroundColor = CGColor(red: 0.40, green: 0.54, blue: 0.14, alpha: 1.00)

        self.view = view
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()


        addChild(searchVC)
        view.addSubview(searchVC.view)

        addChild(listings)
        view.addSubview(listings.view)

        tabVC.addTabViewItem(NSTabViewItem(viewController: detailVC))
        tabVC.addTabViewItem(NSTabViewItem(viewController: combinationsVC))
        tabVC.tabViewItem(for: detailVC)?.label = "View Ingredient Details"
        tabVC.tabViewItem(for: combinationsVC)?.label = "Explore Flavor Cliques"
        tabVC.tabStyle = .segmentedControlOnTop
        addChild(tabVC)
        view.addSubview(tabVC.view)

        handleIndex()
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds.insetBy(dx: DefaultPadding, dy: DefaultPadding) // for whole group
        
        let (listingsRect, rem) = b.divided(1, of: 6, wrt: .minXEdge, withPadding: DefaultPadding)
        
        listings.view.frame = listingsRect
        
        let (searchRect, tabRect) = rem.divided(3, of: 10, wrt: .minXEdge, withPadding: DefaultPadding)
        searchVC.view.frame = searchRect
        tabVC.view.frame = tabRect
    }

    private func handleIndex() {
        let key = "\(self.className)/tabIndex"

        let lastIndex = UserDefaults.standard.integer(forKey: key)
        tabVC.selectedTabViewItemIndex = lastIndex

        indexSub = tabVC.publisher(for: \.selectedTabViewItemIndex)
            .sink {
                UserDefaults.standard.set($0, forKey: key)
            }
    }
}
