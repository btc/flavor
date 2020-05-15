//
//  SearchViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/9/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import KitchenCommon
import Cocoa
import Combine

// TODO while focused on table, pressing escape moves focuses search field
// TODO down arrow moves to results/table
// TODO from search field, tab moves to results
// TODO in results `i` toggles in inventory from [absent -> in stock -> out of stock -> in stock]

class SearchViewController: NSViewController {
    
    let store: Store
    
    // TODO: idea: pressing enter should load the top search result into the detail view
    
    let searchField: NSSearchField = {
        let v = NSSearchField()
        return v
    }()

    let list: IngredientListingView

    init(store: Store) {
        self.store = store

        let p = NotificationCenter.default
            .publisher(for: NSControl.textDidChangeNotification, object: searchField)
            .map(\.object)
            .map({ ($0 as! NSSearchField) })
            .map({ $0.stringValue })
            .map({ store.search($0) })
            .merge(with: Just(Store.protos.ingredients)) // initially, display all
            .eraseToAnyPublisher()

        list = IngredientListingView(
            store: store,
            publisher: p,
            titleKeyPath: \.titleOriginal)
        list.delegate = store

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

        view.addSubview(list)
        view.addSubview(searchField)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = view.bounds
        
        searchField.sizeToFit() // to discover ideal height, will be discared upon setting of frame
        let fieldHeight = searchField.frame.height
        
        searchField.frame = NSMakeRect(0, b.height - fieldHeight, b.width, fieldHeight)
        
        list.frame = NSMakeRect(0, 0, b.width, b.height - fieldHeight - DefaultPadding)
    }

    override func viewDidAppear() {
        super.viewDidAppear()
        searchField.window?.makeFirstResponder(searchField)
    }
}
