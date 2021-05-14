//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

protocol Strategy {
    func noop()
}

extension Strategy {
    func noop() {}
}

enum TableSection: Hashable {
    case initial(String)
    case many(Int)
}

class Coordinator {

    private let store: Store
    private let initial: InitialModel
    private let many: ManyModel

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel()
    }

    var dataSource: TableDataSource? {
        didSet {
            dataSource?.coordinator = self
            dataSource?.viewModel = initial // TODO rm

            // NB(btc): async because of warning in logs when performed synchronously in this location:
            // "UITableView was told to layout its visible cells and other contents without being in the view hierarchy"
            DispatchQueue.main.async { [weak self] in
                self?.dataSource?.applyInitialSnapshot()
            }
        }
    }

    private var selection = Set<GID>()

    private var strategy: Strategy {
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
    }
}
