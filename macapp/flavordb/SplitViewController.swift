//
//  SplitViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/8/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

class SplitViewController: NSSplitViewController {
    
    let inventoryVC = {
        return InventoryEtcViewController()
    }()
    
    class SearchViewController: NSViewController {
        override func loadView() {
            view = NSView()
            view.wantsLayer = true
            view.layer?.backgroundColor = NSColor.brown.cgColor
        }
        override func viewDidLoad() {
            super.viewDidLoad()
            print("search did load")
        }
    }
    
    class DiscoverViewController: NSViewController {
        override func loadView() {
            view = NSView()
            view.wantsLayer = true
            view.layer?.backgroundColor = NSColor.purple.cgColor
        }
        override func viewDidLoad() {
            super.viewDidLoad()
            print("discover did load")
        }
    }
    
    let searchVC = { () -> SearchViewController in
        let vc = SearchViewController()
        return vc
    }()
    
    let discoverVC : DiscoverViewController = {
        let vc = DiscoverViewController()
        return vc
    }()
    
    let searchDiscoverVC: NSTabViewController = {
        
        let searchVC = { () -> SearchViewController in
            let vc = SearchViewController()
            return vc
        }()
        
        let discoverVC : DiscoverViewController = {
            let vc = DiscoverViewController()
            return vc
        }()
        let vc = SearchAndDiscoverViewController()
//        vc.addChild(searchVC)
//        vc.addChild(discoverVC)
        return vc
    }()
    
    let detailVC = {
        return DetailViewController()
    }()
    
    override func viewDidLoad() {
        
        self.view.wantsLayer = true
        self.view.layer!.backgroundColor = CGColor.white
        
        splitView.dividerStyle = .paneSplitter
        
        self.splitView.isVertical = true
        
        let inventoryItem: NSSplitViewItem = NSSplitViewItem(viewController: inventoryVC)
        inventoryItem.holdingPriority = NSLayoutConstraint.Priority(rawValue: 200)
        inventoryItem.canCollapse = false // always visible
        inventoryItem.collapseBehavior = .preferResizingSiblingsWithFixedSplitView
        inventoryItem.minimumThickness = 300
        inventoryItem.maximumThickness = 500
        
        
        
        let searchItem: NSSplitViewItem = NSSplitViewItem(viewController: searchDiscoverVC)
        searchItem.holdingPriority = NSLayoutConstraint.Priority(rawValue: 199)
        searchItem.canCollapse = false // TODO(btc): add button
        searchItem.minimumThickness = 300
        
        let detailItem: NSSplitViewItem = NSSplitViewItem(viewController: detailVC)
        detailItem.holdingPriority = NSLayoutConstraint.Priority(rawValue: 199)
        detailItem.canCollapse = false
        detailItem.minimumThickness = 300
        
        addSplitViewItem(inventoryItem)

        addSplitViewItem(searchItem)
        
        addSplitViewItem(detailItem)
        
        let items: [(NSSplitViewItem, Int)] = [
            (detailItem, 80),
            (inventoryItem, 100),
            (searchItem, 80),
        ]
        for item in items {
//            item.0.viewController.view.widthAnchor.constraint(greaterThanOrEqualToConstant: CGFloat(item.1)).isActive = true
            
        }
        
        super.viewDidLoad()
        
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
//        let d1 = view.bounds.divided(atDistance: view.bounds.width/5, from: .minXEdge)
//        inventoryVC.view.frame = d1.slice
//
//        let d2 = d1.remainder.divided(atDistance: d1.remainder.width/2, from: .minXEdge)
//        searchVC.view.frame = d2.slice
//        detailVC.view.frame = d2.remainder
    }
}

class InventoryEtcViewController: NSViewController {
    override func loadView() {
        self.view = NSView()
        self.view.wantsLayer = true
        self.view.layer?.backgroundColor = NSColor.green.cgColor
    }
    override func viewDidLoad() {
        super.viewDidLoad()
    }
}

class SearchAndDiscoverViewController: NSTabViewController {
    
    
    class SearchViewController: NSViewController {
          override func loadView() {
              view = NSView()
              view.wantsLayer = true
              view.layer?.backgroundColor = NSColor.brown.cgColor
          }
          override func viewDidLoad() {
              super.viewDidLoad()
              print("search did load")
          }
      }
      
      class DiscoverViewController: NSViewController {
          override func loadView() {
              view = NSView()
              view.wantsLayer = true
              view.layer?.backgroundColor = NSColor.purple.cgColor
          }
          override func viewDidLoad() {
              super.viewDidLoad()
              print("discover did load")
          }
      }
      
      let searchVC = { () -> SearchViewController in
          let vc = SearchViewController()
          return vc
      }()
      
      let discoverVC : DiscoverViewController = {
          let vc = DiscoverViewController()
          return vc
      }()
      
      let searchDiscoverVC: NSTabViewController = {
          
          let searchVC = { () -> SearchViewController in
              let vc = SearchViewController()
              return vc
          }()
          
          let discoverVC : DiscoverViewController = {
              let vc = DiscoverViewController()
              return vc
          }()
          let vc = NSTabViewController()
          vc.addChild(searchVC)
          vc.addChild(discoverVC)
          return vc
      }()

    
    private func setupAndAdd(name: String, _ vc: NSViewController) {
        let item = NSTabViewItem(viewController: vc)
        item.label = name
        addTabViewItem(item)
    }
    
    override func loadView() {
        super.loadView()
        setupAndAdd(name: "Search", searchVC)
        setupAndAdd(name: "Discover", discoverVC)
    }
    
    override func viewDidLoad() {
        print("tvc did load")
        

        selectedTabViewItemIndex = 1

        super.viewDidLoad()

    }
    
    override func viewWillLayout() {
//        searchVC.view.frame = view.bounds
//        discoverVC.view.frame = view.bounds
    }
}

class DetailViewController: NSViewController {
    override func loadView() {
        self.view = NSView()
        self.view.wantsLayer = true
        self.view.layer?.backgroundColor = NSColor.red.cgColor
    }
    override func viewDidLoad() {
        super.viewDidLoad()
    }
}
