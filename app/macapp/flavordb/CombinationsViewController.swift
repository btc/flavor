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
import SwiftUI

// TODO add the ability to filter/restrict to only items in inventory,
// both in autocomplete and in results/suggestions

// TODO add ability to hide the token/query ingredients from results view, so
// there is less visual noise

// TODO double-click result row to add them all to query? but note that since they
// are a max clique, they are unique and no further results can be added.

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

    let swiftUIListView: NSHostingView<CliqueList> = {
        var results = [
            ["apples", "kale"],
            ["kale", "broccoli"],
        ]
        let swiftUIView = CliqueList(results: results)
        let v = NSHostingView(rootView: swiftUIView)
        return v
    }()

    var descriptions: [String] = [] {
        didSet {
            DispatchQueue.main.sync {
                table.reloadData()
            }
        }
    }

    var publisher: PassthroughSubject<[Ingredient], Never>
    var sub: AnyCancellable?
    var tokenSub: AnyCancellable?

    init(store: Store) {
        self.store = store
        publisher = PassthroughSubject()
        super.init(nibName: nil, bundle: nil)

        let findCliques: ([Ingredient]) -> [String] = { gs in
            let ids = gs.map { $0.id }
            let results = store.getCliquesDescriptions(forIngredients: ids)
            return results.map { $0.joined(separator: " + ") }
        }

        // TODO move to did appear etc so not computed when not visible
        sub = store.$selected
            .compactMap { $0 } // drop nil ones
            .map { [$0] } // put in list
            .assign(to: \.objectValue, on: tokens)

        tokenSub = tokens.publisher(for: \.objectValue, options: .new)
            .compactMap { $0 as? [Any] }
            .map { $0.compactMap { x in x as? Ingredient } } // filter out String elems
            .merge(with: publisher)
            .map(findCliques)
            .receive(on: DispatchQueue.global(qos: .userInteractive))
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
        view.addSubview(swiftUIListView)
    }

    @objc func tokenChanged() {
        guard let existing = tokens.objectValue as? [Ingredient] else {
            fatalError("objectValue shouldn't contain anything but ingredients")
        }
        publisher.send(existing)
    }

    override func viewDidLayout() {
        super.viewDidLayout()

       let (remainder, top) = view.bounds.divided(
            view.bounds.height - tokens.intrinsicContentSize.height*2,
            of: view.bounds.height,
            wrt: .minYEdge,
            withPadding: 10)


        tokens.frame = top

        (swiftUIListView.frame, scroll.frame) = remainder.divided(
            remainder.height/2,
            of: remainder.height,
            wrt: .minYEdge, withPadding: 10)

    }

    func numberOfRows(in tableView: NSTableView) -> Int {
        return descriptions.count
    }

    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        return descriptions[row]
    }

}

extension CombinationsViewController: NSTokenFieldDelegate, NSTokenFieldCellDelegate {
    func tokenField(_ tokenField: NSTokenField, completionsForSubstring substring: String, indexOfToken tokenIndex: Int, indexOfSelectedItem selectedIndex: UnsafeMutablePointer<Int>?) -> [Any]? {
        let results = store.search(substring).map { $0.titleNormalized }
        if let first = results.first {
            selectedIndex?.pointee = first.starts(with: substring) ? 0 : -1
        }
        return results
    }

    func tokenField(_ tokenField: NSTokenField, displayStringForRepresentedObject representedObject: Any) -> String? {
        guard let g = representedObject as? Ingredient else {
            guard let s = representedObject as? String else { return nil }
            return s

        }
        return g.titleNormalized
    }

    func tokenField(_ tokenField: NSTokenField, representedObjectForEditing editingString: String) -> Any? {
        if let found = store.findIngredient(withTitleNorm: editingString) {
            return found
        }
        return nil
    }

    func tokenField(_ tokenField: NSTokenField, styleForRepresentedObject representedObject: Any) -> NSTokenField.TokenStyle {
        return .default
    }

    func tokenField(_ tokenField: NSTokenField, shouldAdd tokens: [Any], at index: Int) -> [Any] {

        guard tokens.count == 1 else {
            // TODO remove fatalErrors in the app
            fatalError("expected count of 1")
        }

        // item must be an ingredient
        guard let g = tokens.first as? Ingredient else {
            return []
        }

        guard let existing = tokenField.objectValue as? [Ingredient] else {
            fatalError("objectValue shouldn't contain anything but ingredients")
        }

        for (i, other) in existing.enumerated() {
            if g.id == other.id {
                if i == index {
                    continue
                }
                return []
            }
        }

        tokenChanged()

        return tokens
    }

}
