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

    var navigationTitle: String { strategy.navigationTitle }

    var mode: Mode { selection.isEmpty ? .initial : .many }

    private let store: Store

    private var initial: InitialModel

    private var many: ManyModel

    var dataSource: TableDataSource?

    weak var observer: CoordinatorObserver?

    private var animatingDifferences: Bool { mode == .many }

    private var query: String? {
        didSet {
            self.update()
        }
    }

    private var selection: MatrixStore.Selection {
        didSet {
            self.update() // TODO async?
        }
    }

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

    func clearSelection() {
        selection.clear()
    }

    func didSelect(item: TableItem) {
        switch item {
        case let .ingredient(g):
            selection.insert(g.id)
        case let .recipe(r):
            observer?.recipeSelected(r: r)
        }
    }

    func didDeselect(item: TableItem) {
        switch item {
        case let .ingredient(g):
            selection.remove(g.id)
        case .recipe:
            print("shouldn't be able to deselect")
        }
    }

    // MARK: - TableView

    func manage(tableView: UITableView) {
        dataSource = TableDataSource.manage(tableView: tableView, coordinator: self)
        update()
    }

    // MARK: - Snapshotting

    private func update() {
        DispatchQueue.main.async {
            let recipes = self.store.recipes.search(ingredients: Array(self.selection.gids))
            let top = recipes.prefix(5)
            for r in top {
                print(self.store.recipes.name(ofRecipe: r) ?? "has no name")
                print(self.store.recipes.url(ofRecipe: r) ?? "has no url")
                print("\n")
                print("\n")
            }
            self.strategy.update(searchQuery: self.query ?? "")
            self.strategy.update(selection: self.selection)
            let snapshot = self.strategy.snapshot()
            self.dataSource?.apply(snapshot,
                                   animatingDifferences: self.animatingDifferences)
            self.observer?.coordinatorChanged()
        }
    }
}
