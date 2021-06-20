//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon
import SwipyCell

class Coordinator: SwipyCellDelegate {

    // MARK: - Types

    enum Mode {
        case initial
        case many
    }

    // MARK: - Props

    var navigationTitle: String { strategy.navigationTitle }

    var mode: Mode { selection.isEmpty ? .initial : .many }

    private(set) var images: [Recipe: UIImage] = [:] // TODO impl

    let store: Store

    private var initial: InitialModel

    private var many: ManyModel

    var dataSource: TableDataSource?

    weak var observer: CoordinatorObserver?

    private var animatingDifferences: Bool { mode == .many }

    private let selectionFeedback: UISelectionFeedbackGenerator = UISelectionFeedbackGenerator()

    private let notificationFeedback: UINotificationFeedbackGenerator = UINotificationFeedbackGenerator()

    private(set) var selection: MatrixStore.Selection { // TODO expose?
        didSet {
            selectionFeedback.selectionChanged()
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
            MatrixStore.ingredient(withGID: gid)
        }
    }

    private var didRecognizeIngredientSwipe = false

    // MARK: - Init

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel(store: store)
        self.selection = MatrixStore.Selection()
        selectionFeedback.prepare()
    }

    // MARK: - DataSource

    func changeTabBar(hidden: Bool) {
        observer?.changeTabBar(hidden: hidden)
    }

    func clearSelection() {
        selection.clear()
    }

    func shareSelection() {
        observer?.shareSelection()
    }

    func saveSelection() {
        observer?.saveSelection()
    }

    func shareRecipe(_ recipe: Recipe) {
        observer?.shareRecipe(recipe)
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

    // MARK: - Inventory

    func toggleInventory(_ g: Ingredient) {
        DispatchQueue.main.async {
            guard self.store.inventory.toggle(ingredient: g.id) else {
                self.notificationFeedback.notificationOccurred(.error)
                return
            }
            self.didUpdateInventory(ingredients: [g.id])
        }
    }

    func addSelectionToInventory() {
        DispatchQueue.main.async {
            for s in self.selection.gids {
                _ = self.store.inventory.add(ingredient: s)
            }
            self.didUpdateInventory(ingredients: self.selection.gids)
        }
    }

    private func didUpdateInventory(ingredients: [GID]) {
        let items: [TableItem] = MatrixStore.ingredients(ingredients)
            .map { .ingredient($0) }
        self.notificationFeedback.notificationOccurred(.success)
        self.dataSource?.setNeedsConfiguration(items: items)
        self.observer?.inventoryChanged()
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
                                   animatingDifferences: self.animatingDifferences) {
                if snapshot.sectionIdentifiers.contains(.recipes) {
                    let items = snapshot.itemIdentifiers(inSection: .recipes)
                    self.dataSource?.setNeedsConfiguration(items: items)
                }
            }
            self.observer?.coordinatorChanged()
        }
    }

    // MARK: - Fetch

    func prefetchItemsAt(indexPaths: [IndexPath]) {
        guard let dataSource = dataSource else { return }
        indexPaths
            .map(dataSource.itemIdentifier)
            .compactMap({$0})
            .forEach({
                guard case let .recipe(r) = $0 else {
                    return
                }
                fetch(recipe: r)
            })
    }

    func fetch(recipe r: Recipe, reload: Bool = false, completion: (() -> Void)? = nil) {
        guard let url = r.image else {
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
                self.images[r] = image
                completion?()
            }
        }
        task.resume()
    }

    func showRecipes() {
        observer?.showRecipes()
    }

    // MARK: - Cells

    func cell(for item: TableItem, in tableView: UITableView) -> UITableViewCell {

        let cell = tableView.dequeueReusableCell(
            withIdentifier: TableItemCell.reuseIdentifier) as? TableItemCell ?? {
                let c = TableItemCell(coordinator: self)
                return c
            }()

        cell.item = item

        return cell
    }

    // MARK: - Swipes

    func swipyCell(_ cell: SwipyCell, didSwipeWithPercentage percentage: CGFloat, currentState state: SwipyCellState, triggerActivated activated: Bool) {

        if !activated || didRecognizeIngredientSwipe {
            return
        }
        didRecognizeIngredientSwipe = true

        guard let cell = cell as? TableItemCell else {
            return
        }
        guard case let .ingredient(g) = cell.item else {
            return
        }
        self.toggleInventory(g)
    }

    func swipyCellDidStartSwiping(_ cell: SwipyCell) {
        notificationFeedback.prepare()
    }

    func swipyCellDidFinishSwiping(_ cell: SwipyCell, atState state: SwipyCellState, triggerActivated activated: Bool) {
        didRecognizeIngredientSwipe = false
    }
}
