//
//  SearchViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

class SearchViewController: NSViewController, NSTableViewDelegate {
    
    let store: Store
    
    let field: NSSearchField = {
        let v = NSSearchField()
        v.isSelectable = true
        return v
    }()
    
    let results: NSTableView = {
        let v = NSTableView()
        return v
    }()
    
    let scroll: NSScrollView = {
        let v = NSScrollView()
        return v
    }()
    
    var contents = [Ingredient]() {
        didSet {
            results.reloadData()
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
        
        view.wantsLayer = true
        view.layer?.borderWidth = 2
        view.layer?.borderColor = NSColor.blue.cgColor
        
        results.delegate = self
        results.dataSource = self
        results.addTableColumn({
            let n = "ingredient"
            let col = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(rawValue: n))
            col.title = n
            return col
        }())
        scroll.documentView = results
        view.addSubview(scroll)
        
        field.delegate = self
        view.addSubview(field)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds
        let pad: CGFloat = 18.0
        
        field.sizeToFit() // to discover ideal height, will be discared upon setting of frame
        let fieldHeight = field.frame.height
        field.frame = NSMakeRect(0 + pad, b.height - fieldHeight - pad, b.width - 2 * pad, fieldHeight)
        
        scroll.frame = NSMakeRect(0, 0, b.width, b.height - 2 * pad - fieldHeight)
        
        results.frame = scroll.bounds
    }
}

extension SearchViewController: NSSearchFieldDelegate {
    func controlTextDidChange(_ obj: Notification) {
        contents = store.search(field.stringValue)
    }
}

extension SearchViewController: NSTableViewDataSource {
    func numberOfRows(in tableView: NSTableView) -> Int {
        return contents.count
    }
    
    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        // TODO replace with linkable view which displays whether the item is in the inventory
        return contents[row].titleOriginal
    }
}
