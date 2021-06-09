//
//  InventoryViewController.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/4/21.
//

import UIKit
import KitchenCommon

class InventoryViewController: UIViewController {

    private let store: Store

    private lazy var table: UITableView = {
        let v = InventoryTableView(store: store)
        return v
    }()

    init(store: Store) {
        self.store = store

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }
    
    // MARK: - super

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Inventory"

        view.addSubview(table)
    }

    override func viewDidLayoutSubviews() {
        table.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }
}

fileprivate class InventoryTableView: UITableView {

    // TODO add header view for "add more" button

    private var diffableDataSource: InventoryDataSource!

    init(store: Store) {
        super.init(frame: .null, style: .grouped)

        let dataSource = InventoryDataSource(tableView: self) {
            tableView, _, item in

            switch item {
            case .ingredient(_):
                let cell = tableView.dequeueReusableCell(
                    withIdentifier: InventoryIngredientCell.reuseIdentifier) as? InventoryIngredientCell ?? {
                        let c = InventoryIngredientCell()
                        return c
                    }()
                cell.item = item
                return cell
            case .cliques, .pairings, .recipes:
                let cell = tableView.dequeueReusableCell(
                    withIdentifier: InventoryActionCell.reuseIdentifier) as? InventoryActionCell ?? {
                        let c = InventoryActionCell()
                        return c
                    }()
                cell.item = item
                return cell
            }
        }

        self.delegate = self

        self.diffableDataSource = dataSource

        DispatchQueue.main.async {
            let gs = store.collections.availableInventory()
            let items = gs.map { g in InventoryItem.ingredient(g) }
            var snapshot = InventorySnapshot()
            snapshot.appendSections([
                .actions,
                .ingredients
            ])
            snapshot.appendItems([.recipes, .pairings, .cliques], toSection: .actions)
            snapshot.appendItems(items, toSection: .ingredients)
            dataSource.apply(snapshot)
        }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }
}

extension InventoryTableView: UITableViewDelegate {
}

fileprivate class InventoryDataSource: UITableViewDiffableDataSource<InventorySection, InventoryItem> {

    var ingredientsHeaderText: String {
        let n = snapshot().numberOfItems(inSection: .ingredients)
        if n == 1 {
            return "1 Flavor"
        }
        return "\(n) Flavors"
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        switch snapshot().sectionIdentifiers[section] {
        case .actions:
            return "Explore"
        case .ingredients:
            return ingredientsHeaderText
        }
    }
}

fileprivate class InventoryActionCell: UITableViewCell {
    static let reuseIdentifier = String(describing: InventoryIngredientCell.self)

    var item: InventoryItem? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    var text: String? {
        switch item {
        case .pairings:
            return "Pairings"
        case .cliques:
            return "Cliques"
        case .recipes:
            return "Recipes"
        default:
            return nil
        }
    }

    var imageName: String {
        switch item {
        case .recipes:
            return ["flame"].randomElement()!
        case .pairings:
            return ["music.quarternote.3"].randomElement()!
        case .cliques:
            return ["music.note.list"].randomElement()!
        default:
            return ""
        }
    }

    init() {
        super.init(style: .default, reuseIdentifier: Self.reuseIdentifier)
        self.accessoryType = .disclosureIndicator
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func updateConfiguration(using state: UICellConfigurationState) {
        var config = defaultContentConfiguration().updated(for: state)
        config.text = text
        config.image = UIImage(systemName: imageName)
        contentConfiguration = config
    }
}

fileprivate class InventoryIngredientCell: UITableViewCell {

    static let reuseIdentifier = String(describing: InventoryIngredientCell.self)

    var item: InventoryItem? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    init() {
        super.init(style: .default, reuseIdentifier: Self.reuseIdentifier)
    }

    required init?(coder aDecoder: NSCoder) {
        fatalError()
    }

    override func prepareForReuse() {
        super.prepareForReuse()
        item = nil
    }

    override func updateConfiguration(using state: UICellConfigurationState) {

        var config = defaultContentConfiguration().updated(for: state)

        guard case let .ingredient(g) = item else {
            return
        }
        update(configuration: &config, for: g)

        contentConfiguration = config
    }

    private func update(configuration config: inout UIListContentConfiguration, for g: Ingredient) {
        config.text = Config.Multi.rowTextTransform(g.titleNormalized)
    }
}

fileprivate typealias InventorySnapshot = NSDiffableDataSourceSnapshot<InventorySection, InventoryItem>

fileprivate enum InventorySection: Hashable {
    case actions
    case ingredients
}

fileprivate enum InventoryItem: Hashable {
    case recipes
    case pairings
    case cliques
    case ingredient(Ingredient)
}
