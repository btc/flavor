//
//  CombinationsViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/15/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import KitchenCommon
import Combine

class CombinationsViewController: NSViewController, NSTableViewDataSource, NSTableViewDelegate {

    let store: Store

    let tokens: NSTokenField = {
        let v = NSTokenField()
        v.tokenizingCharacterSet = CharacterSet(charactersIn: "\t")
        return v
    }()

    let scroll: NSScrollView = {
        let v = NSScrollView()
        return v
    }()

    // TODO try view-based: https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/NSTableViewExample/main.swift
    let table: NSTableView = {
        let v = NSTableView()
        v.headerView = nil
        v.gridColor = .lightGray
        v.gridStyleMask = .solidHorizontalGridLineMask
        v.addTableColumn({
            let n = "ingredient"
            let col = NSTableColumn(
                identifier: NSUserInterfaceItemIdentifier(rawValue: n))
            return col
            }())
        return v
    }()

    var descriptions: [String] = [] {
        didSet {
            // TODO put selected item into the token field

            table.reloadData()
            tokens.objectValue = [store.selected]
        }
    }

    var sub: AnyCancellable?

    init(store: Store) {
        self.store = store
        super.init(nibName: nil, bundle: nil)


        // TODO move to did appear etc so not computed when not visible
        sub = store.$selected
            .subscribe(on: DispatchQueue.global(qos: .background))
            .receive(on: RunLoop.main)
            .compactMap { $0 }
            .map { store.getCliquesDescriptions(forIngredients: $0.id) }
            .map { descriptions in descriptions.map { $0.joined(separator: ", ") } }
            .assign(to: \.descriptions, on: self)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func loadView() {
        view = NSView()
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        // Do view setup here.
        scroll.documentView = table
        table.dataSource = self
        tokens.delegate = self
        view.addSubview(scroll)
        view.addSubview(tokens)
    }

    override func viewDidLayout() {
        super.viewDidLayout()
        (scroll.frame, tokens.frame) = view.bounds.divided(
            view.bounds.height - tokens.intrinsicContentSize.height*2,
            of: view.bounds.height,
            wrt: .minYEdge,
            withPadding: 10)
    }

    func numberOfRows(in tableView: NSTableView) -> Int {
        return descriptions.count
    }

    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        return descriptions[row]
    }

}

extension CombinationsViewController: NSTokenFieldDelegate, NSTokenFieldCellDelegate {
    func tokenField(_ tokenField: NSTokenField, displayStringForRepresentedObject representedObject: Any) -> String? {
        guard let g = representedObject as? Ingredient else {
            guard let s = representedObject as? String else { return nil }
            return s

        }
        return g.titleNormalized
    }
}
