//
//  MyStuffViewController.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/11/21.
//

import UIKit
import SwiftUI
import KitchenCommon
import SafariServices
import Toast

struct MyStuffView: View {
    var body: some View {
        Container()
            .edgesIgnoringSafeArea(.all)
            .background(.white)

    }
}

fileprivate struct Container: UIViewControllerRepresentable {

    @EnvironmentObject private var store: Store

    typealias UIViewControllerType = UIViewController

    private func makeNav() -> UINavigationController {
        UINavigationController(rootViewController: MyStuffViewController(store: store))
    }

    func makeUIViewController(context: Context) ->  UIViewController {
        makeNav()
    }

    func updateUIViewController(_ uiViewController:  UIViewController, context: Context) {
        // TODO anything needed here?
    }
}

struct MyStuffView_Previews: PreviewProvider {
    static var previews: some View {
        InventoryView()
            .environmentObject(try! Store())
    }
}

class MyStuffViewController: UIViewController {

    private let store: Store
    private var pairings: [SQL.PairingData] = []

    private lazy var table: MyStuffTableView = {
        let v = MyStuffTableView(store: store)
        v.inventoryDelegate = self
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
        navigationItem.title = "My Stuff"
        navigationItem.largeTitleDisplayMode = .always
        navigationController?.navigationBar.prefersLargeTitles = true

        view.addSubview(table)
        store.collections.retrievePairings { [weak self] pairings in
                guard let self = self else { return }
                self.table.updateWithPairings(pairings)
            }
    }

    override func viewDidLayoutSubviews() {
        table.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }
}

extension MyStuffViewController: InventoryTableViewDelegate {
    func changeTabBar(hidden: Bool) {
        changeTabBarAriel(hidden: hidden)
    }

    fileprivate func didSelect(_ item: Item) {
        switch item {
        case .inventory:
            didSelectInventory()
        case let .collection(c):
            didSelectCollection(c)
        }
    }

    private func didSelectCollection(_ c: Collection) {
    }

    private func didSelectInventory() {
        let vc = InventoryViewController(store: store)
        pushViewController(vc)
    }
}

fileprivate class MyStuffTableView: UITableView {

    // TODO add header view for "add more" button

    var inventoryDelegate: InventoryTableViewDelegate?

    private var diffableDataSource: MyStuffDataSource!

    init(store: Store) {
        super.init(frame: .null, style: .grouped)

        register(CollectionCell.self, forCellReuseIdentifier: CollectionCell.reuseIdentifier)
        register(InventoryCell.self, forCellReuseIdentifier: InventoryCell.reuseIdentifier)

        let dataSource = MyStuffDataSource(tableView: self) {
            tableView, _, item in

            switch item {
            case .inventory:
                guard let cell = tableView
                        .dequeueReusableCell(
                            withIdentifier: InventoryCell.reuseIdentifier) as? InventoryCell else {
                    fatalError()
                }
                return cell
            case let .collection(collection):
                guard let cell = tableView.dequeueReusableCell(
                        withIdentifier: CollectionCell.reuseIdentifier) as? CollectionCell else {
                    fatalError()
                }
                cell.item = collection
                return cell

            }
        }

        self.delegate = self

        self.diffableDataSource = dataSource

        DispatchQueue.main.async {

            // TODO load inventory from DB
            // TODO load collections overview from DB

            var snapshot = InventorySnapshot()
            snapshot.appendSections([
                .inventory,
                .collections
            ])
            let collections: [Item] = []
            snapshot.appendItems([.inventory], toSection: .inventory)
            snapshot.appendItems(collections, toSection: .collections)
            dataSource.apply(snapshot)
        }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }
    
    func updateWithPairings(_ pairings: [SQL.PairingData]) {
        var snapshot = self.diffableDataSource.snapshot()

        let pairingItems = pairings.map { pairingData in
            let ingredientNames = pairingData.ingredientIDs.compactMap { id in
                       MatrixStore.ingredient(withGID: id).titleNormalized
                   }.joined(separator: ", ")

                   return Item.collection(Collection(title: ingredientNames, id: Int(pairingData.id)))
            }

        snapshot.appendItems(pairingItems, toSection: .collections)

        DispatchQueue.main.async {
            self.diffableDataSource.apply(snapshot, animatingDifferences: true)
        }
    }
}

fileprivate protocol InventoryTableViewDelegate {
    func didSelect(_ item: Item)
    func changeTabBar(hidden: Bool)
}

extension MyStuffTableView: UITableViewDelegate {


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let item = diffableDataSource.itemIdentifier(for: indexPath) else {
            return
        }
        inventoryDelegate?.didSelect(item)
        deselectRow(at: indexPath, animated: true)
    }

    func scrollViewDidEndDragging(_ scrollView: UIScrollView, willDecelerate decelerate: Bool) {
        inventoryDelegate?.changeTabBar(hidden: scrollView.shouldHideTabBar())
    }
}

fileprivate class MyStuffDataSource: UITableViewDiffableDataSource<Section, Item> {
    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        switch snapshot().sectionIdentifiers[section] {
        case .inventory:
            return nil
        case .collections:
            return "My Pairings"
        }
    }
}

fileprivate class InventoryCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    override func updateConfiguration(using state: UICellConfigurationState) {
        accessoryType = .disclosureIndicator
        var config = UIListContentConfiguration.valueCell().updated(for: state)
        config.text = "Inventory"
        config.secondaryText = "" // TODO item count?
        config.image = UIImage(systemName: Config.inventorySymbol)
        contentConfiguration = config
    }
}

fileprivate class CollectionCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    var item: Collection? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    override func prepareForReuse() {
        super.prepareForReuse()
        item = nil
    }

    override func updateConfiguration(using state: UICellConfigurationState) {
        accessoryType = .disclosureIndicator
        var config = defaultContentConfiguration().updated(for: state)
        config.text = item?.title
        contentConfiguration = config
    }
}

fileprivate typealias InventorySnapshot = NSDiffableDataSourceSnapshot<Section, Item>

fileprivate enum Section: Hashable {
    case inventory
    case collections
}

fileprivate enum Item: Hashable {
    case inventory
    case collection(Collection)
}

struct Collection: Hashable {
    let title: String
    let id: Int

    func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
}
