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

    var images: [TableItem: UIImage] = [:] // TODO impl

    private let store: Store

    private var initial: InitialModel

    private var many: ManyModel

    var dataSource: TableDataSource?

    weak var observer: CoordinatorObserver?

    private var animatingDifferences: Bool { mode == .many }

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

    // MARK: - MISC
    
    func selectionIntersection(withRecipe r: RID) -> ([Ingredient], [GID]) {
        let gs = store.recipes.ingredients(inRecipe: r)
        let isect = selection.gids.intersection(gs)
        let igs = store.matrix.ingredients(Array(isect))
        return (igs, gs)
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

    // MARK: - manage

    func manage(tableView: UITableView) {
        dataSource = TableDataSource.manage(tableView: tableView, coordinator: self)
        update()
    }

    // MARK: - Snapshotting

    private func update() {
        DispatchQueue.main.async {
            self.strategy.update(selection: self.selection)
            let snapshot = self.strategy.snapshot()
            self.dataSource?.apply(snapshot,
                                   animatingDifferences: self.animatingDifferences)
            if var next = self.dataSource?.snapshot() {
                if next.sectionIdentifiers.contains(.recipes) {
                    let items = next.itemIdentifiers(inSection: .recipes)
                    next.reloadItems(items)
                }
                self.dataSource?.apply(next)
            }
            self.observer?.coordinatorChanged()
        }
    }

    // MARK: - Fetch
    func fetch(identifier: TableItem, reload: Bool = false, completion: (() -> Void)? = nil) {
        guard case let .recipe(r) = identifier, let url = r.image else {
            return
        }
        let task = URLSession.shared.dataTask(with: url) { (data, _, _) in
            guard let data = data else {
                return
            }
            guard let image = UIImage(data: data) else {
                return
            }
            DispatchQueue.main.async {
                self.images[identifier] = image
                completion?()
            }
        }
        task.resume()
    }
}
