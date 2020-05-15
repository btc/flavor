//
//  IngredientTableViewCell.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/14/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Combine
import Cocoa
import KitchenCommon

class IngredientTableViewCell: NSView {
    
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

    var sub: AnyCancellable?

    var state: SQL.Entries.State = .removed {
        didSet {
            inventoryToggle.state =
                state == .removed ?
                .off : state == .available ?
                .on : .mixed
        }
    }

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
        let s: SQL.Entries.State =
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
        sub?.cancel()
    }

    override func layout() {
        super.layout()
        let (toggle, field) = bounds.divided(bounds.height + DefaultPadding/2, of: bounds.width, wrt: .minXEdge, withPadding: 0)
        textField.frame = field
        inventoryToggle.frame = toggle
    }
}

class EntryStateButton: NSButton {

    override class var cellClass: AnyClass? {
        get {
            return Cell.classForCoder()
        }
        set(newValue) {
            super.cellClass = newValue
        }
    }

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
}
