//
//  IngredientListingView.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine
import KitchenCommon

// TODO(btc): explore how it might be possible to delay the removal of items in
// list from view for a few seconds to allow user to change their mind, without
// it being jarring. maybe this is something for the diffable delegate in the
// UIKit domain. sure something is possible in AppKit domain as well..

class IngredientListingView: NSView {

    let store: Store

    var delegate: IngredientActionDelegate?

    var ingredients = [Ingredient]() {
        didSet {
            table.reloadData()
        }
    }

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

    var sub: AnyCancellable? // TODO handle unsubscription

    let titleKeyPath: KeyPath<Ingredient, String>

    init(
        store: Store,
        publisher p: AnyPublisher<[Ingredient], Never>,
        titleKeyPath keyPath: KeyPath<Ingredient, String>
    ) {
        titleKeyPath = keyPath
        self.store = store
        super.init(frame: .zero)
        scroll.documentView = table
        table.dataSource = self
        table.delegate = self
        addSubview(scroll)
        sub = p
            .receive(on: RunLoop.main)
            .assign(to: \.ingredients, on: self)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func layout() {
        super.layout()
        scroll.frame = bounds
        table.reloadData()
    }
}

extension IngredientListingView: NSTableViewDelegate, NSTableViewDataSource {
    func numberOfRows(in tableView: NSTableView) -> Int {
        return ingredients.count
    }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {

        let identifier = NSUserInterfaceItemIdentifier(rawValue: IngredientTableViewCell.className())

        let v = tableView.makeView(withIdentifier: identifier, owner: nil)
            ?? IngredientTableViewCell.init()

        if let cell = v as? IngredientTableViewCell {

            let lid = SQL.idOfInventoryList
            let gid = ingredients[row].id

            cell.identifier = identifier
            cell.textField.stringValue = ingredients[row][keyPath: titleKeyPath]
            cell.ingredientID = gid
            cell.delegate = delegate
            cell.listID = lid
            cell.sub = store.publisher(forList: lid, ingredient: gid)
                .receive(on: RunLoop.main)
                .sink {
                    cell.state = $0
                }
        }
        return v
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        let i = table.selectedRow
        guard i >= 0 else {
            return
        }
        let g = ingredients[i]

        // must deselect. otherwise, a subtle bug:
        // when results modified, selection remains.
        // so, `selectionDidChange` is not triggered if user attempts
        // to select a search result in the position as the previous selection
        table.deselectRow(i)

        // TODO see if there's a cleaner way to do this
        delegate?.didSelect(ingredient: g)
    }
}
