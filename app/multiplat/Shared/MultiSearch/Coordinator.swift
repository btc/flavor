//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

class Coordinator {

    // MARK: - Types

    enum Mode {
        case initial
        case many
    }

    // MARK: - Props

    private let store: Store
    private var initial: InitialModel
    private var many: ManyModel
    private var dataSource: TableDataSource?

    private var query: String?

    // TODO consider refactoring so that the title is read from the coordinator instead
    // of the coordinator being aware of the controller. keep the view stuff separate,
    // in the view controller.
    weak var parent: UITableViewController? {
        didSet {
            if let nc = self.parent?.navigationController {
                nc.visibleViewController?.title = strategy.navigationTitle
            }
        }
    }

    private var selection: MatrixStore.Selection {
        didSet {
            DispatchQueue.main.async {
                self.strategy.update(selection: self.selection)

                if let nc = self.parent?.navigationController {
                    nc.visibleViewController?.title = self.strategy.navigationTitle
                }

                let snapshot = self.strategy.snapshot()
                self.dataSource?.apply(snapshot, animatingDifferences: true)
            }
        }
    }

    @inline(__always)
    var mode: Mode { selection.isEmpty ? .initial : .many }

    var strategy: SnapshotStrategy {
        if selection.isEmpty {
            return initial
        }
        return many
    }

    var selectedIngredients: [Ingredient] {
        selection.gids.map { gid in
            store.matrix.ingredient(withGID: gid)
        }
    }

    // MARK: - Init

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel(store: store)
        self.selection = MatrixStore.Selection()
    }

    // MARK: - Search

    func updateSearchResults(with query: String?) {
        self.query = query
    }

    // MARK: - DataSource
    
    func didSelect(ingredient g: Ingredient) {
        selection.insert(g.id)
    }

    func didDeselect(ingredient g: Ingredient) {
        selection.remove(g.id)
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
