//
//  RecipePreviewCell.swift
//  flavor
//

import UIKit
import SwipyCell
import KitchenCommon

class RecipePreviewCell: SwipyCell {

    static let reuseIdentifier = "RecipePreviewCell"

    var ingredient: Ingredient? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    var store: Store?

    // MARK: - Images

    static let bagImage: UIImage = {
        UIImage(systemName: Config.inventorySymbol)!
    }()

    static let cartImage: UIImage = {
        UIImage(systemName: Config.grocerySymbol)!
    }()

    static let indicatorView: UIView = {
        let v = UIImageView(image: bagImage)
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

    // MARK: - Init

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)

        selectedBackgroundView = {
            let v = UIView()
            v.backgroundColor = Config.Multi.selectionRowColor
            return v
        }()

        shouldAnimateSwipeViews = true
        setTriggerPoints(points: [0.25])
        addSwipeTrigger(forState: .state(0, .left),
                        withMode: .none,
                        swipeView: Self.indicatorView,
                        swipeColor: .systemBlue) { _, _, _, _ in }
        addSwipeTrigger(forState: .state(0, .right),
                        withMode: .none,
                        swipeView: Self.groceryIndicatorView,
                        swipeColor: .systemOrange) { _, _, _, _ in }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func prepareForReuse() {
        super.prepareForReuse()
        ingredient = nil
    }

    // MARK: - Configuration

    override func updateConfiguration(using state: UICellConfigurationState) {
        var config = defaultContentConfiguration().updated(for: state)

        guard let g = ingredient, let store = store else {
            return
        }

        config.text = Config.Multi.rowTextTransform(g.titleNormalized)

        if store.inventory.contains(ingredient: g.id, state: .available) {
            config.image = Self.bagImage
            config.imageProperties.tintColor = .systemGray2
        } else if store.inventory.contains(ingredient: g.id, state: .outOfStock) {
            config.image = Self.cartImage
            config.imageProperties.tintColor = .systemGray2
        } else {
            config.image = Self.bagImage
            config.imageProperties.tintColor = .systemGray6
        }

        config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)

        contentConfiguration = config
    }
}
