//
//  CliquesTableViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 7/12/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import KitchenCommon
import Combine
import Cocoa

class CliquesTableViewController: NSViewController, NSTableViewDataSource, NSTableViewDelegate {

    let store: Store

    let scroll: NSScrollView = {
        let v = NSScrollView()
        return v
    }()

    // TODO try view-based: https://github.com/eonil/CocoaProgrammaticHowtoCollection/blob/2a2611cc751a1a7784570efae57e86adf40c29bb/ComponentUsages/NSTableViewExample/main.swift
    let table: NSTableView = {
        let v = NSTableView()
        if #available(macOS 16.0, *) {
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
            self.table.reloadData()
        }
    }

    var sub: AnyCancellable?

    init(store: Store) {
        self.store = store
        super.init(nibName: nil, bundle: nil)

        let findCliques: ([GID]) -> [String] = { ids in
            let results = store.getCliquesDescriptions(forIngredients: ids)
            return results.map { $0.joined(separator: " + ") }
        }

        let bg = DispatchQueue.global(qos: .userInteractive)
        sub = store.publisher(forList: SQL.idOfInventoryList)
            .subscribe(on: bg)
            .map { $0.entries.filter { $0.value.0 == .available }.map { $0.key } }
            .map(findCliques)
            .receive(on: RunLoop.main)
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
        view.addSubview(scroll)
    }

    override func viewDidLayout() {
        super.viewDidLayout()
        scroll.frame = view.bounds
    }

    func numberOfRows(in tableView: NSTableView) -> Int {
        return descriptions.count
    }

    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        return descriptions[row]
    }
}
