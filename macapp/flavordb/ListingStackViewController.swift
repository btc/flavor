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
    
    let inventory: IngredientListingViewController
    let history: IngredientListingViewController

    init(store: Store) {
        self.store = store
        stack = NSStackView()
        inventory = IngredientListingViewController("Inventory",
                                                    store: store,
                                                    publisher: store.$inventory)
        history = IngredientListingViewController("History",
                                                  store: store,
                                                  publisher: store.$history)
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
                
        addChild(inventory)
        stack.addSubview(inventory.view)
        
        addChild(history)
        stack.addSubview(history.view)
        
        // STACK
        
        view.addSubview(stack)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds
        stack.frame = b
        
        let (his, inv) = stack.bounds.divided(1, of: 2, wrt: .minYEdge, withPadding: DefaultPadding)
        inventory.view.frame = inv // above
        history.view.frame = his // beneath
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
