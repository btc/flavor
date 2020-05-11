//
//  IngredientListingViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine

class IngredientListingViewController: NSViewController, NSTableViewDataSource, NSTableViewDelegate {
    
    var ingredients = [Ingredient]() {
        didSet {
            table.reloadData()
        }
    }
    let store: Store
    
    let heading: NSTextField
    let scroll: NSScrollView
    let table: NSTableView
    
    var sub: AnyCancellable?
    
    init(_ name: String, store: Store, publisher p: Published<[Ingredient]>.Publisher) {
        self.store = store
        heading = NSTextField(labelWithString: name)
        scroll = NSScrollView()
        
        // TODO try view-based: https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/NSTableViewExample/main.swift
        table = NSTableView()
        
        super.init(nibName: nil, bundle: nil)
        
        sub = p
            .receive(on: RunLoop.main)
            .assign(to: \.ingredients, on: self)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    
    override func loadView() {
        view = NSView()
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()
        
        heading.textColor = .white
        
        table.headerView = nil
        table.dataSource = self
        table.delegate = self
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
        view.addSubview(heading)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()

        heading.sizeToFit()
        
        scroll.frame = view.bounds
            .minus(height: heading.frame.height + DefaultPadding)
        heading.frame = view.bounds
            .minus(height: scroll.frame.height)
            .offsetBy(dx: 0, dy: scroll.frame.height)
    }
    
    func numberOfRows(in tableView: NSTableView) -> Int {
        return ingredients.count
    }
    
    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        // TODO replace with rich inventory item view
        return ingredients[row].titleNormalized
    }
    
    func tableViewSelectionDidChange(_ notification: Notification) {
        let i = table.selectedRow
        guard i >= 0 else {
            return
        }
        let g = ingredients[i]
        
        table.deselectRow(i)
        store.selected = g
    }
}
