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

    override func loadView() {
        let view = NSView(frame: NSMakeRect(0,0,100,100))
        view.wantsLayer = true
        view.layer?.borderWidth = 2
        view.layer?.borderColor = NSColor.red.cgColor
        self.view = view
    }
    override func viewDidLoad() {
        super.viewDidLoad()
        print("hi!")
    }
}
