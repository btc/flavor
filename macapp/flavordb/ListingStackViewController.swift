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
    
    let inventory: IngredientListingViewController // top one, doesnt respond to scrolling
    let starred: IngredientListingViewController // bottom one, doesnt respond to scrolling
    
    let scroll: NSScrollView
    let table: NSTableView
    
    
    init(store: Store) {
        self.store = store
        stack = NSStackView()
        scroll = NSScrollView()
        table = NSTableView()
        inventory = IngredientListingViewController(store: store)
        starred = IngredientListingViewController(store: store)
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
        
        // SCROLL / RAW
        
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
        
        // COMPOSITE / EXTRACTED
        
        addChild(inventory)
        stack.addSubview(inventory.view)
        
        addChild(starred)
        stack.addSubview(starred.view)
        
        // STACK
        
        view.addSubview(stack)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds
        stack.frame = b
        
        let d = stack.bounds.divided(atDistance: stack.bounds.height / 2, from: .minYEdge)
        scroll.frame = d.slice
        inventory.view.frame = d.remainder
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
