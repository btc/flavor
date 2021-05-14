//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

class Coordinator {

    private let store: Store
    private var initial: InitialModel
    private var many: ManyModel

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel(store: store)
    }

    var dataSource: TableDataSource? {
        didSet {
            dataSource?.coordinator = self

            // NB(btc): async because of warning in logs when performed synchronously in this location:
            // "UITableView was told to layout its visible cells and other contents without being in the view hierarchy"
            DispatchQueue.main.async { [weak self] in
                guard let this = self else {
                    return
                }
                let snapshot = this.strategy.snapshot()
                this.dataSource?.apply(snapshot)
            }
        }
    }

    private var selection: Set<GID> = [] {
        didSet {
            DispatchQueue.main.async {
                self.strategy.update(selection: self.selection)
                let snapshot = self.strategy.snapshot()
                self.dataSource?.apply(snapshot)
            }
        }
    }

    var strategy: SnapshotStrategy {
        if selection.isEmpty {
            return initial
        }
        return many
    }

    // MARK: - DataSource
    
    func didSelect(ingredient g: Ingredient) {
        selection.insert(g.id)
    }

    // MARK: - TableView

    func manage(tableView: UITableView) {
        dataSource = TableDataSource(tableView: tableView) {
            tableView, _, ingredient in

            let ident = "UITableViewCell" // TODO: extract
            let cell = tableView.dequeueReusableCell(
                withIdentifier: ident) ?? UITableViewCell()

            cell.textLabel?.text = ingredient.titleNormalized
            return cell
        }
        tableView.delegate = dataSource
    }
}
