//
//  TableItemCell.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/5/21.
//

import UIKit
import SwipyCell
import KitchenCommon

class TableItemCell: SwipyCell {

    static let reuseIdentifier = "TableItemCell"

    unowned var coordinator: Coordinator

    var item: TableItem? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    static let image: UIImage = {
        UIImage(systemName: Config.inventorySymbol)!
    }()

    static let cartImage: UIImage = {
        UIImage(systemName: Config.grocerySymbol)!
    }()

    static let indicatorView: UIView = {
        let v = UIImageView(image: image)
        v.tintColor = .white
        v.contentMode = .center
        return v
    }()

    static let groceryIndicatorView: UIView = {
        let v = UIImageView(image: cartImage)
        v.tintColor = .white
        v.contentMode = .center
        return v
    }()

    init(coordinator: Coordinator) {
        self.coordinator = coordinator
        
        super.init(style: .default, reuseIdentifier: Self.reuseIdentifier)
        selectedBackgroundView = {
            let v = UIView()
            v.backgroundColor = Config.Multi.selectionRowColor
            return v
        }()

        self.shouldAnimateSwipeViews = true // TODO tweak
    }

    required init?(coder aDecoder: NSCoder) {
        fatalError()
    }

    override func updateConfiguration(using state: UICellConfigurationState) {
        var config = defaultContentConfiguration().updated(for: state)

        guard let item = item else {
            return
        }
        switch item {
        case let .recipe(r):
            update(configuration: &config, for: r)
        case let .ingredient(g):
            update(configuration: &config, for: g)
        }

        configureSwipes(on: self, forItem: item)

        contentConfiguration = config
    }

    private func update(configuration config: inout UIListContentConfiguration, for g: Ingredient) {

        config.text = Config.Multi.rowTextTransform(g.titleNormalized)

        if coordinator.store.inventory.contains(ingredient: g.id, state: .available) {
            config.image = Self.image
            config.imageProperties.tintColor = .systemGray2
        } else if coordinator.store.inventory.contains(ingredient: g.id, state: .outOfStock) {
            config.image = Self.cartImage
            config.imageProperties.tintColor = .systemGray2
        } else {
            config.image = Self.image
            config.imageProperties.tintColor = .systemGray6
        }

        config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)
    }

    private func update(configuration config: inout UIListContentConfiguration, for r: Recipe) {
        config.text = r.title
        config.secondaryText = r.intersectionStatement(forSelection: coordinator.selection.gidset)

        config.secondaryTextProperties.color = Config.secondaryTextUIColor

        config.imageProperties.maximumSize = Config.recipeImageMaxSize
        config.imageProperties.reservedLayoutSize = CGSize(width: Config.recipeImageMaxWidth, height: 0)

        if let image = coordinator.images[r] {
            config.image = image
        } else {
            config.image = #imageLiteral(resourceName: "RecipePlaceholder")
            coordinator.fetch(recipe: r) { [weak self] in
                self?.setNeedsUpdateConfiguration()
            }
        }
    }

    // MARK: - Swipes

    func configureSwipes(on cell: SwipyCell, forItem item: TableItem) {

        guard case .ingredient(_) = item else {
            return
        }

        cell.delegate = coordinator

        cell.setTriggerPoints(points: [0.25])
        cell.addSwipeTrigger(forState: .state(0, .left),
                             withMode: .none,
                             swipeView: Self.indicatorView,
                             swipeColor: .systemBlue) {
            _, _, _, _ in
        }
        cell.addSwipeTrigger(forState: .state(0, .right),
                             withMode: .none,
                             swipeView: Self.groceryIndicatorView,
                             swipeColor: .systemOrange) {
            _, _, _, _ in
        }
    }
}
