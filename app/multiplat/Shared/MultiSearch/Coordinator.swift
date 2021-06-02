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

    func manage(view: UITableView) {
        dataSource = TableDataSource.manage(tableView: view, coordinator: self)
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

    func update(contentConfiguration config: UIListContentConfiguration, forItem item: TableItem) -> UIListContentConfiguration {

        var config = config

        switch item {
        case let .ingredient(g):
            config.text = g.titleNormalized.uppercased()

        case let .recipe(r):

            let (intersection, ingredients) = selectionIntersection(withRecipe: r.id)
            let desc = intersection
                .map {
                    $0.titleNormalized
                }
                .joined(separator: ", ")

            config.text = r.title
            config.secondaryText = "\(intersection.count) of the \(ingredients.count) in recipe \n(\(desc))"
            config.secondaryTextProperties.color = .secondaryLabel

            config.imageProperties.maximumSize = CGSize(width: 80, height: 50)
            config.imageProperties.reservedLayoutSize = CGSize(width: 80, height: 0)

            if let image = images[.recipe(r)] {
                config.image = image

            } else {
                config.image = #imageLiteral(resourceName: "RecipePlaceholder")
                
                fetch(identifier: item) { [weak self] in

                    guard let dataSource = self?.dataSource,
                          var snapshot = self?.dataSource?.snapshot() else {
                        fatalError("coordinator must remain in scope and possess a dataSource")
                    }
                    let containsItem = snapshot.indexOfItem(item) != nil
                    if containsItem {
                        snapshot.reloadItems([item])
                        dataSource.apply(snapshot, animatingDifferences: true)
                    }
                }
            }
        }
        return config
    }


    // MARK: - Fetch

    func prefetchItemsAt(indexPaths: [IndexPath]) {
        guard let dataSource = dataSource else { return }
        indexPaths
            .map(dataSource.itemIdentifier)
            .compactMap({$0})
            .forEach({
                fetch(identifier: $0)
            })
    }

    func fetch(identifier: TableItem, reload: Bool = false, completion: (() -> Void)? = nil) {
        guard case let .recipe(r) = identifier, let url = r.image else {
            return
        }
        if url.absoluteString.hasSuffix(".png?1") {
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

    func showRecipes() {
        observer?.showRecipes()
    }
}
