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

class IngredientListingView: NSView {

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
        publisher p: AnyPublisher<[Ingredient], Never>,
        titleKeyPath keyPath: KeyPath<Ingredient, String>
    ) {
        titleKeyPath = keyPath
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
        let VIEW_ID1 = NSUserInterfaceItemIdentifier(rawValue: "VIEW_ID1")
        let v1 = tableView.makeView(withIdentifier: VIEW_ID1, owner: nil) ?? Cell()

        if let cell = v1 as? Cell {
            cell.identifier = VIEW_ID1
            cell.textField.stringValue = ingredients[row][keyPath: titleKeyPath]
            cell.ingredientID = ingredients[row].id
            cell.delegate = delegate
            cell.listID = DB.idOfInventoryList
        }
        return v1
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

    class Cell: NSView {

        var delegate: IngredientActionDelegate?
        var listID: Int64?
        var ingredientID: Int64?

        let textField: NSTextField = {
            let v = NSTextField()
            v.backgroundColor = .clear
            v.isBordered = false
            v.lineBreakMode = .byTruncatingTail
            return v
        }()

        let inventoryToggle: NSButton = {
            let v = EntryStateButton()
            v.setButtonType(.switch)
            v.allowsMixedState = true // for out of stock
            v.title = ""
            return v
        }()

        var tracking: NSTrackingArea? // needed? TODO remove

        init() {
            super.init(frame: .zero)

            addSubview(textField)

            inventoryToggle.action = #selector(toggled)
            inventoryToggle.target = self
            addSubview(inventoryToggle)

            let t = NSTrackingArea(rect: bounds,
                                   options: [.mouseEnteredAndExited, .activeAlways],
                                   owner: self,
                                   userInfo: nil)
            tracking = t
            addTrackingArea(t)
        }

        required init?(coder: NSCoder) {
            fatalError("init(coder:) has not been implemented")
        }

        @objc func toggled() {

            guard let gid = ingredientID, let lid = listID, let d = delegate else {
                print("missing component")
                return
            }
            let ts = inventoryToggle.state
            let s: DB.Entries.State =
                ts == .on ?
                    .available
                    : ts == .mixed ?
                        .outOfStock : .removed

            try? d.updateEntry(list: lid, ingredient: gid, state: s)
        }

        override func prepareForReuse() {
            super.prepareForReuse()
            inventoryToggle.state = .off
            textField.stringValue = ""
        }

        override func layout() {
            super.layout()
            let (toggle, field) = bounds.divided(bounds.height + DefaultPadding/2, of: bounds.width, wrt: .minXEdge, withPadding: 0)
            textField.frame = field
            inventoryToggle.frame = toggle
        }

        override func mouseEntered(with event: NSEvent) {
            inventoryToggle.isHidden = false
            // TODO show button
        }

        override func mouseExited(with event: NSEvent) {
            inventoryToggle.isHidden = true
            // TODO hide button
        }
    }

    class EntryStateButton: NSButton {
        class Cell: NSButtonCell {

            private var next: NSControl.StateValue {
                get {
                    return [
                    .off: .on,
                    .mixed: .off,
                    .on: .mixed,
                    ][state] ?? .off
                    // instead of default: off -> mixed -> on -> off
                }
            }

            override var nextState: Int {
                get {
                    return next.rawValue
                }
            }
        }

        override class var cellClass: AnyClass? {
            get {
                return Cell.classForCoder()
            }
            set(newValue) {
                super.cellClass = newValue
            }
        }
    }
}
