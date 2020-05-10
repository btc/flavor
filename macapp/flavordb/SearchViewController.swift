//
//  SearchViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

class SearchViewController: NSViewController {
    
    let store: Store
    
    let field: NSTextField = {
        let v = NSTextField()
        v.backgroundColor = .white
        return v
    }()
    
    init(store: Store) {
        self.store = store
        super.init(nibName: nil, bundle: nil)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    override func loadView() {
        view = NSView()
    }
    override func viewDidLoad() {
        super.viewDidLoad()
        view.wantsLayer = true
        view.layer?.borderWidth = 2
        view.layer?.borderColor = NSColor.blue.cgColor

        view.addSubview(field)
        print("did load")
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        let b = view.bounds
        let fieldH: CGFloat = 36.0
        let pad: CGFloat = 18.0
        field.frame = NSMakeRect(0 + pad, b.height - fieldH - pad, b.width - 2 * pad, fieldH)
    }
}
