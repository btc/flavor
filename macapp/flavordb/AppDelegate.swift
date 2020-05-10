//
//  AppDelegate.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import AppKit

class AppDelegate: NSObject, NSApplicationDelegate {
    
    let window: NSWindow = {
        let wi = 1000
        let h = Int(Double(wi) / GoldenRatio)
        // NB(btc): for some reason this setting of the size has no effect
        let w = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: wi, height: h),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered, defer: false)
        w.center()
        w.backgroundColor = .lightGray
        w.setFrameAutosaveName("Main Window")
        return w
    }()
    
    let store = Store()
    
    func applicationDidFinishLaunching(_ aNotification: Notification) {
        
        window.contentViewController = RootViewController(store: store)
        window.makeKeyAndOrderFront(nil)
    }
    
    func applicationWillTerminate(_ aNotification: Notification) {
        // Insert code here to tear down your application
    }
}
