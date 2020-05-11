//
//  AppDelegate.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import AppKit


// TODO try Autolayout with https://github.com/SnapKit/SnapKit

// TODO try to make a menu to get Ctrl+N for new list, etc
// https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/ApplicationMenu/main.swift

class AppDelegate: NSObject, NSApplicationDelegate {
    
    let window: NSWindow = {
        // NB(btc): for some reason this setting of the size has no effect
        let w = NSWindow(
            contentRect: .zero, // NB: contentViewController takes responsibility
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        w.center()
        w.titleVisibility = .hidden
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
