//
//  IngredientListingsViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa

class ListingStackViewController: NSViewController {
    
    let store: Store
    
    let stack: NSStackView
    let scroll: NSScrollView
    let table: NSTableView
    
    init(store: Store) {
        self.store = store
        stack = NSStackView()
        scroll = NSScrollView()
        table = NSTableView()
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
        
        table.headerView = nil
        table.dataSource = self
        table.addTableColumn({
            let n = "ingredient"
            let col = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(rawValue: n))
            return col
            }())
        scroll.documentView = table
        stack.addSubview(scroll)
        view.addSubview(stack)
        stack.addArrangedSubview(scroll)
    }
    override func viewDidLayout() {
        super.viewDidLayout()
        stack.frame = view.bounds
        scroll.frame = stack.bounds
    }
}

extension ListingStackViewController: NSTableViewDataSource {
    func numberOfRows(in tableView: NSTableView) -> Int {
        return store.protos.ingredients.count
    }
    
    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        // TODO replace with rich inventory item view
        return store.protos.ingredients[row].titleNormalized
    }
}
