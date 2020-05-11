//
//  IngredientListingViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine

class IngredientListingViewController: NSViewController {
    let store: Store

    let scroll: NSScrollView
    let table: NSTableView
    
    var sub: AnyCancellable?
    
    init(store: Store) {
        self.store = store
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
        table.gridColor = .lightGray
        table.gridStyleMask = .solidHorizontalGridLineMask
        table.addTableColumn({
            let n = "ingredient"
            let col = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(rawValue: n))
            return col
            }())
        scroll.documentView = table
        
        view.addSubview(scroll)
        
        sub = store.$inventory
            .receive(on: RunLoop.main)
            .sink(receiveValue: { _ in self.table.reloadData() })
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        scroll.frame = view.bounds
        // NB: don't set table.frame. that'd be a bug.
    }
}


extension IngredientListingViewController: NSTableViewDataSource {
    func numberOfRows(in tableView: NSTableView) -> Int {
        return store.inventory.count
    }
    
    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        // TODO replace with rich inventory item view
        return store.inventory[row].titleNormalized
    }
}
