//
//  IngredientListingsViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import KitchenCommon

class ListingStackViewController: NSViewController {
    
    let store: Store
    
    let stack: NSStackView
    
    let activeListing: NSViewController
    let history: NSViewController
    
    init(store: Store) {
        self.store = store
        stack = NSStackView()
        activeListing = DynamicListingViewController("Inventory",
                                                     store: store,
                                                     publisher: store.$inventory.eraseToAnyPublisher())
        history = HistoryViewController("History",
                                        store: store,
                                        publisher: store.$history.eraseToAnyPublisher()
        )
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
        
        addChild(activeListing)
        stack.addSubview(activeListing.view)
        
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
        activeListing.view.frame = inv // above
        history.view.frame = his // beneath
    }
}
