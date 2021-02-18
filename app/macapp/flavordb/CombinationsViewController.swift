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
    // TODO
    /*
     public var body: some View {
         List(self.results, id: \.self) { r in
             ForEach(r.indices, id: \.self) { i in
                 if i != 0 { // between elements
                     Text("+")
                 }
                 Button(action: { print("clicked \(r[i])!")}, label: {
                     Text(r[i])
                 })
             }
         }


     whoami
     oam
     wh
     oam
     i
     whi
     wowoiww
     wwiowow
     wwoiwow
     wowiwwo
     wowiwow
     iwhoam
     oam
     iwh
     


     }
     */
    let table: NSTableView = {
        let v = NSTableView()
        if #available(macOS 11, *) {
            v.style = .fullWidth
        }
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

        // NB: the `tokenChanged()` callback is abused by being called for ALL
        // TokenFieldDelegate methods. performance issues are mitigated by
        // only triggering the publisher after activity ceases. this value has
        // not been measured. it is only a back of the envelope estimation.
        // 1 ms is probably not perceptible by the user
        // and 1 ms is probably way longer than the time between invocations of
        // the method.
        let debounce: RunLoop.SchedulerTimeType.Stride = .milliseconds(1)

        tokenSub = tokens.publisher(for: \.objectValue, options: .new)
            .compactMap { $0 as? [Any] }
            .map { $0.compactMap { x in x as? Ingredient } } // filter out String elems
            .merge(with: publisher.debounce(for: debounce, scheduler: RunLoop.main))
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

        scroll.frame = remainder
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
        tokenChanged()
        let results = store.search(substring).map { $0.titleNormalized }
        if let first = results.first {
            selectedIndex?.pointee = first.starts(with: substring) ? 0 : -1
        }
        return results
    }

    func tokenField(_ tokenField: NSTokenField, displayStringForRepresentedObject representedObject: Any) -> String? {
        tokenChanged()
        guard let g = representedObject as? Ingredient else {
            guard let s = representedObject as? String else { return nil }
            return s

        }
        return g.titleNormalized
    }

    func tokenField(_ tokenField: NSTokenField, representedObjectForEditing editingString: String) -> Any? {
        tokenChanged()
        if let found = store.findIngredient(withTitleNorm: editingString) {
            return found
        }
        return nil
    }

    func tokenField(_ tokenField: NSTokenField, styleForRepresentedObject representedObject: Any) -> NSTokenField.TokenStyle {
        tokenChanged()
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
