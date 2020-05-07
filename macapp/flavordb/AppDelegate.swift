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
    
    var window: NSWindow!
    let vc = RootViewController()
    
    
    func applicationDidFinishLaunching(_ aNotification: Notification) {
        
        let w = 1000
        let h = Int(Double(w) / GoldenRatio)
        // Create the window and set the content view. 
        window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: w, height: h),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered, defer: false)
        window.center()
        window.backgroundColor = .blue
        window.setFrameAutosaveName("Main Window")
        window.contentViewController = RootViewController()
        window.makeKeyAndOrderFront(nil)
    }
    
    func applicationWillTerminate(_ aNotification: Notification) {
        // Insert code here to tear down your application
    }
}
