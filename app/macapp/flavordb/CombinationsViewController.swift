//
//  CombinationsViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/15/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import KitchenCommon

class CombinationsViewController: NSViewController {

    let store: Store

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
        // Do view setup here.
    }
}
