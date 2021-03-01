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

    lazy var ingredients: [Ingredient] = { store.search("") }()

    var columns: [[Ingredient]] = []

    // How many rows?
    //
    func browser(_ sender: NSBrowser, numberOfRowsInColumn column: Int) -> Int {

        print(column)

        if columns.isEmpty {
            columns.append(ingredients)
        }

        if column == 0 {
            return columns[0].count
        }

        let prev = column - 1
        let selectedRow = sender.selectedRow(inColumn: prev)
        let ingredientsInPrevColumn = columns[prev]
        let selectedIng = ingredientsInPrevColumn[selectedRow]
        let affinities = Set(selectedIng.assocsIds)

        let intersection = ingredientsInPrevColumn
            .map { $0.id }
            .filter { affinities.contains($0) }
            .filter { $0 != selectedIng.id }
            .map { store.findIngredient(withID: $0)! }

        if column < columns.endIndex {
            columns[column] = intersection
        } else {
            columns.append(intersection)
        }

        return columns[column].count
    }

    // What's the text to display?
    //
    func browser(_ sender: NSBrowser, willDisplayCell cell: Any, atRow row: Int, column: Int) {

        guard let c = cell as? NSBrowserCell else {
            return
        }

        c.title = columns[column][row].titleNormalized
    }
}

