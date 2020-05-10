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
    
    init(store: Store) {
        self.store = store
        searchVC = SearchViewController(store: store)
        super.init(nibName: nil, bundle: nil)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    
    override func loadView() {
        let wi: CGFloat = 1000
        let h = CGFloat(wi / GoldenRatio)
        let view = NSView(frame: NSMakeRect(0,0,wi,h))
        view.wantsLayer = true
        view.layer?.borderWidth = 2
        view.layer?.borderColor = NSColor.red.cgColor
        self.view = view
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(searchVC)
        view.addSubview(searchVC.view)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        searchVC.view.frame = view.bounds
    }
}
