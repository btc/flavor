//
//  SearchViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine

// TODO while focused on table, pressing escape moves focuses search field
// TODO down arrow moves to results/table
// TODO from search field, tab moves to results
// TODO in results `i` toggles in inventory from [absent -> in stock -> out of stock -> in stock]

class SearchViewController: NSViewController, NSTableViewDelegate {
    
    let store: Store
    
    // TODO: idea: pressing enter should load the top search result into the detail view
    
    let searchField: NSSearchField = {
        let v = NSSearchField()
        v.isSelectable = true
        return v
    }()
    var fieldSub: AnyCancellable?
    
    let table: NSTableView = {
        // TODO try view-based: https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/NSTableViewExample/main.swift
        let v = NSTableView()
        return v
    }()
    
    let scroll: NSScrollView = {
        let v = NSScrollView()
        return v
    }()
    
    var results = [Ingredient]() {
        didSet {
            table.reloadData()
        }
    }
        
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
        
        table.delegate = self
        table.dataSource = self
        table.addTableColumn({
            let n = "🍃"
            let col = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(rawValue: n))
            col.title = n // TODO hide title of column
            return col
            }())
        table.headerView = nil
        scroll.documentView = table
        view.addSubview(scroll)
        
        view.addSubview(searchField)

        // initially, display all ingredients
        results = store.protos.ingredients
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds
        
        searchField.sizeToFit() // to discover ideal height, will be discared upon setting of frame
        let fieldHeight = searchField.frame.height
        
        searchField.frame = NSMakeRect(0, b.height - fieldHeight, b.width, fieldHeight)
        
        scroll.frame = NSMakeRect(0, 0, b.width, b.height - fieldHeight - DefaultPadding)
    }
    
    override func viewWillAppear() {
        super.viewWillAppear()
        fieldSub = NotificationCenter.default
            .publisher(for: NSControl.textDidChangeNotification, object: searchField)
            .map(\.object)
            .map({ ($0 as! NSSearchField) })
            .map(\.stringValue)
            .map({ self.store.search($0) } )
            .receive(on: RunLoop.main) // because we update UI
            .assign(to: \SearchViewController.results, on: self)
    }
    
    override func viewWillDisappear() {
        super.viewWillDisappear()
        fieldSub?.cancel()
    }
    
    override func viewDidAppear() {
        super.viewDidAppear()
        searchField.window?.makeFirstResponder(searchField)
    }
}

extension SearchViewController: NSTableViewDataSource {
    func numberOfRows(in tableView: NSTableView) -> Int {
        return results.count
    }
    
    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        // TODO replace with linkable view which displays whether the item is in the inventory
        return results[row].titleOriginal
    }
    
    func tableViewSelectionDidChange(_ notification: Notification) {
        let i = table.selectedRow
        guard i >= 0 else {
            return
        }
        let g = results[i]
        store.selected = g

        // must deselect. otherwise, a subtle bug:
        // when results modified, selection remains.
        // so, `selectionDidChange` is not triggered if user attempts
        // to select a search result in the position as the previous selection
        table.deselectAll(nil)
    }
}
