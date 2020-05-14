//
//  AppDelegate.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import AppKit
import KitchenCommon

// TODO try adding toolbar: https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/NSToolbar/main.swift

// TODO try Autolayout with https://github.com/SnapKit/SnapKit

// TODO: Store and retrieve API key for sync in Keychain:
// https://developer.apple.com/documentation/security/keychain_services/keychain_items/using_the_keychain_to_manage_user_secrets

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

    let store: Store = {
        // TODO cleaner initialization
        let url = try! dbPath()
        let searcher = DFSearchIndexer()
        let store = try! Store(db: url, searcher: searcher)
        return store
    }()

    func applicationDidFinishLaunching(_ aNotification: Notification) {

        window.contentViewController = RootViewController(store: store)
        window.makeKeyAndOrderFront(nil)
    }
    
    func applicationWillTerminate(_ aNotification: Notification) {
        // Insert code here to tear down your application
    }

    private static func dbPath() throws -> URL {
        let dbName = "db.sqlite"
        return try FileManager.default.url(
            for: .applicationSupportDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: false).appendingPathComponent(dbName)
    }
}
