//
//  RootView.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/7/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import AppKit

class RootViewController: NSViewController {
    
    let store: Store
    
    let splitVC: SplitViewController = {
        let vc = SplitViewController()
        return vc
    }()
    
    init (store: Store) {
        self.store = store
        super.init(nibName: nil, bundle: nil)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) not supported")
    }
    
    override func loadView() {
        // NB(btc): is this the right place to set the size of the window?
        let view = NSView(frame: NSMakeRect(0,0,800,600))
        self.view = view
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(splitVC)
        view.addSubview(splitVC.view)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout() // NB: does nothing
        splitVC.view.frame = view.bounds
    }
}
