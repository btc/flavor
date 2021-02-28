//
//  AppDelegate.swift
//  mac2
//
//  Created by Brian Tiger Chow on 2/28/21.
//

import Cocoa
import SwiftUI
import KitchenCommon

@main
class AppDelegate: NSObject, NSApplicationDelegate {

    static private let dbPath: URL = try! FileManager.default.url(
        for: .applicationSupportDirectory,
        in: .userDomainMask,
        appropriateFor: nil,
        create: false).appendingPathComponent("db.sqlite")

    let store: Store = {
        // TODO cleaner initialization
        let url = dbPath
        let store = try! Store(db: url)
        return store
    }()

    var window: NSWindow!
    var delegate: MyDelegate!

    func applicationDidFinishLaunching(_ aNotification: Notification) {

        print("applicationDidFinishLaunching")

        let browser = NSBrowser()
        browser.isTitled = false
        browser.minColumnWidth = 150
        delegate = MyDelegate()
        delegate.store = store
        browser.delegate = delegate

        // Create the window and set the content view.
        window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 1080, height: 720),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.center()

        // TODO figure out title bar aesthetics
        window.titlebarAppearsTransparent = true
        window.titleVisibility = .visible

        // when fullSize is enabled, the titles end up in the top.
        //window.styleMask.insert(NSWindow.StyleMask.fullSizeContentView)

        window.setFrameAutosaveName("Main Window")
        window.contentView = browser
        window.makeKeyAndOrderFront(nil)
    }

    func applicationWillTerminate(_ aNotification: Notification) {
        // Insert code here to tear down your application
    }


}

// TODO where is ingredient selection handled?
// TODO get rid of the column titles

class MyDelegate: NSObject, NSBrowserDelegate {

    var store: Store!

    var columnData = [[Ingredient]]()
    var columnSelections = [Int]()

    lazy var numIngredients: Int = { store.search("").count }()

    lazy var ings: [Ingredient] = { store.search("") }()


    func browser(_ sender: NSBrowser, numberOfRowsInColumn column: Int) -> Int {

        if column == 0 {
            return numIngredients
        }

        for i in 0..<column {
            let selected = sender.selectedRow(inColumn: i)
            if i < columnSelections.endIndex {
                columnSelections[i] = selected
            } else if i == columnSelections.endIndex {
                columnSelections.append(selected)
            } else {
                print("ERROR: WEIRD_BOUND")
            }
        }

        var gs = [GID]()
        for col in 0..<column {
            if col == 0 {
                let ings = store.search("")
                let selected = columnSelections[col]
                let g = ings[selected]
                gs.append(g.id)
                store.getIntersection(gs)
            }
        }

        // TODO decide number of ingredients in this row
        // well what is the ingredient?
        // the ingr

        // TODO get selections in previous columns
        // TODO return the number of ingredients that ought to be displayed in that column based on the current ingredient selection
        return 1
    }

    func browser(_ sender: NSBrowser, titleOfColumn column: Int) -> String? {

        return nil // TODO this doesnt work for preventing the column title from appearing
    }

    func browser(_ sender: NSBrowser, selectRow row: Int, inColumn column: Int) -> Bool {
        print("selectRow")
        // TODO modify the ingredient selection to recompute rightward columns
        return true
    }

    func browser(_ sender: NSBrowser, willDisplayCell cell: Any, atRow row: Int, column: Int) {

        guard let c = cell as? NSBrowserCell else {
            return
        }
        c.title = "TODO"
        if column == 0 {
            c.title = ings[row].titleNormalized
        }
        // TODO get title from the store?
    }
}

