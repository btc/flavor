//
//  RootView.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/7/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Foundation
import AppKit

class RootViewController: NSViewController {
    
    let store: Store
    
    let searchVC: SearchViewController
    
    let listings: ListingStackViewController
    
    let detailVC: DetailViewController
    
    init(store: Store) {
        self.store = store
        searchVC = SearchViewController(store: store)
        listings = ListingStackViewController(store: store)
        detailVC = DetailViewController(store: store)
        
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
        view.layer?.backgroundColor = NSColor(red: 0.13, green: 0.75, blue: 0.42, alpha: 0.3).cgColor
        
        self.view = view
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(searchVC)
        addChild(listings)
        addChild(detailVC)
        view.addSubview(searchVC.view)
        view.addSubview(listings.view)
        view.addSubview(detailVC.view)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds.insetBy(dx: Pad, dy: Pad) // for whole group
        
        let (listingsRect, rem) = b.divided(1, of: 5, wrt: .minXEdge, withPadding: Pad)
        
        listings.view.frame = listingsRect
        
        let (search, detail) = rem.divided(1, of: 2, wrt: .minXEdge, withPadding: Pad)
        searchVC.view.frame = search
        detailVC.view.frame = detail
    }
}
