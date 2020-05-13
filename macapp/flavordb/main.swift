//
//  main.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/7/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

func makeMainMenu() -> NSMenu {
    let mainMenu            = NSMenu() // `title` really doesn't matter.

    mainMenu.addItem({
        let t = NSMenuItem(title: "Application", action: nil, keyEquivalent: "") // `title` really doesn't matter.

        t.submenu = {

            let t1 = NSMenu() // `title` really doesn't matter.
            t1.addItem(withTitle: "About \(AppName)", action: nil, keyEquivalent: "")

            t1.addItem(NSMenuItem.separator())

            t1.addItem(withTitle: "Preferences...", action: nil, keyEquivalent: ",")

            t1.addItem(NSMenuItem.separator())

            t1.addItem(withTitle: "Hide Me", action: #selector(NSApplication.hide(_:)), keyEquivalent: "h")
            t1.addItem({ () -> NSMenuItem in
                let m = NSMenuItem(title: "Hide Others", action: #selector(NSApplication.hideOtherApplications(_:)), keyEquivalent: "h")
                m.keyEquivalentModifierMask = [.command, .option]
                return m
                }())
            t1.addItem(withTitle: "Show All", action: #selector(NSApplication.unhideAllApplications(_:)), keyEquivalent: "")

            t1.addItem(NSMenuItem.separator())

            let appServicesMenu     = NSMenu()
            NSApp.servicesMenu      = appServicesMenu
            t1.addItem(withTitle: "Services", action: nil, keyEquivalent: "").submenu = appServicesMenu

            t1.addItem(NSMenuItem.separator())

            t1.addItem(withTitle: "Quit \(AppName)", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")

            return t1
        }()
        return t
        }())

    mainMenu.addItem({
        let t = NSMenuItem(title: "File", action: nil, keyEquivalent: "")
        t.submenu = {
            let t1 = NSMenu(title: "File")
            t1.addItem(withTitle: "New List", action: #selector(NSDocumentController.newDocument(_:)), keyEquivalent: "n")
            return t1
        }()
        return t
        }())
    return mainMenu
}

NSApplication.shared.mainMenu = makeMainMenu() // b4 setting delegate
let d = AppDelegate()
NSApplication.shared.delegate = d
NSApplication.shared.run()
