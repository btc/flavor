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

    var images: [TableItem: UIImage] = [:] // TODO impl

    private let store: Store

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

    // MARK: - Cells

    func cell(for item: TableItem, in tableView: UITableView) -> UITableViewCell {

        let ident = "UITableViewCell" // TODO: extract
        let cell = tableView
            .dequeueReusableCell(withIdentifier: ident) as? SwipyCell ?? {
                let c = SwipyCell()
                c.selectedBackgroundView = {
                    let v = UIView()
                    v.backgroundColor = Config.Multi.selectionRowColor
                    return v
                }()

                return c
            }()

        cell.contentConfiguration = update(
            contentConfiguration: cell.defaultContentConfiguration(),
            forItem: item)

        configureSwipes(on: cell, forItem: item)

        return cell
    }

    private func update(contentConfiguration config: UIListContentConfiguration, forItem item: TableItem) -> UIListContentConfiguration {

        var config = config

        switch item {
        case let .ingredient(g):
            config.text = Config.Multi.rowTextTransform(g.titleNormalized)

            config.image = UIImage(systemName: Config.inventorySymbol)
            config.imageProperties.tintColor = .systemGray6
            config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)

        case let .recipe(r):

            config.text = r.title
            config.secondaryText = r.intersectionStatement(forSelection: selection.gidset)

            config.secondaryTextProperties.color = Config.secondaryTextUIColor

            config.imageProperties.maximumSize = Config.recipeImageMaxSize
            config.imageProperties.reservedLayoutSize = CGSize(width: Config.recipeImageMaxWidth, height: 0)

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

    func swipyCell(_ cell: SwipyCell, didSwipeWithPercentage percentage: CGFloat, currentState state: SwipyCellState, triggerActivated activated: Bool) {
        if !activated || didRecognizeIngredientSwipe {
            return
        }
        didRecognizeIngredientSwipe = true
        notificationFeedback.notificationOccurred(.success)
        observer?.itemAddedToInventory()
    }

    func swipyCellDidStartSwiping(_ cell: SwipyCell) {
        notificationFeedback.prepare()
    }

    func swipyCellDidFinishSwiping(_ cell: SwipyCell, atState state: SwipyCellState, triggerActivated activated: Bool) {
        didRecognizeIngredientSwipe = false
    }

    func configureSwipes(on cell: SwipyCell, forItem item: TableItem) {

        guard case .ingredient(_) = item else {
            return
        }

        cell.delegate = self

        let imageView: UIView = {
            let image = UIImage(systemName: Config.inventorySymbol)
            let v = UIImageView(image: image)
            v.tintColor = .white
            v.contentMode = .center
            return v
        }()
        cell.setTriggerPoints(points: [0.25])
        cell.addSwipeTrigger(forState: .state(0, .left),
                             withMode: .none,
                             swipeView: imageView,
                             swipeColor: .systemBlue) {
            _, _, _, _ in
        }
    }
}
