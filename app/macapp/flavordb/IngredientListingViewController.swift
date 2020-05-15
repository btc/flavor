//
//  IngredientListingViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine
import KitchenCommon

class IngredientListingViewController: NSViewController  {

    let store: Store
    
    let heading: NSTextField
    let list: IngredientListingView
    
    var sub: AnyCancellable?
    
    init(_ name: String, store: Store, publisher p: AnyPublisher<Array<Ingredient>, Never>) {
        self.store = store
        heading = NSTextField(labelWithString: name)
        list = IngredientListingView(
            store: store,
            publisher: p.eraseToAnyPublisher(),
            titleKeyPath: \.titleNormalized)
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
        
        heading.textColor = .white

        view.addSubview(list)
        view.addSubview(heading)
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()

        heading.sizeToFit()
        
        list.frame = view.bounds
            .minus(height: heading.frame.height + DefaultPadding)
        heading.frame = view.bounds
            .minus(height: list.frame.height)
            .offsetBy(dx: 0, dy: list.frame.height)
    }
}
