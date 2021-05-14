//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

class Coordinator: NSObject {

    private let store: Store
    private var initial: InitialModel
    private var many: ManyModel
    private var dataSource: TableDataSource?
    unowned var parent: UITableViewController! {
        didSet {
            if let nc = self.parent.navigationController {
                initial.configure(nc)
                nc.visibleViewController?.title = strategy.navigationTitle
            }
        }
    }

    init(store: Store) {
        let initial = InitialModel(store: store)
        self.store = store
        self.initial = initial
        self.many = ManyModel(store: store)

        super.init()
    }

    private var selection: Set<GID> = [] {
        didSet {
            DispatchQueue.main.async {
                self.strategy.update(selection: self.selection)

                if let nc = self.parent.navigationController {
                    self.strategy.configure(nc)
                    nc.visibleViewController?.title = self.strategy.navigationTitle
                }

                let snapshot = self.strategy.snapshot()
                self.dataSource?.apply(snapshot, animatingDifferences: true)
            }
        }
    }

    var strategy: SnapshotStrategy {
        if isMany {
            return many
        }
        return initial
    }

    var isMany: Bool {
        !selection.isEmpty
    }

    // MARK: - DataSource
    
    func didSelect(ingredient g: Ingredient) {
        selection.insert(g.id)
    }

    // MARK: - TableView

    func manage(tableView: UITableView) {
        dataSource = TableDataSource.manage(tableView: tableView, coordinator: self)

        // NB(btc): async because of warning in logs when performed synchronously in this location:
        // "UITableView was told to layout its visible cells and other contents without being in the view hierarchy"
        DispatchQueue.main.async {
            let snapshot = self.strategy.snapshot()
            self.dataSource?.apply(snapshot)
        }
    }
}

extension Coordinator: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        let text = searchController.searchBar.text ?? ""
        strategy.updateSearchResults(text)
    }
}
