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
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        table.commitPendingDeletion()
        table.reloadPairings()
    }

    override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        table.commitPendingDeletion()
    }

    override func viewDidLayoutSubviews() {
        table.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }
}

extension MyStuffViewController: InventoryTableViewDelegate {
    fileprivate func didSelect(_ item: Item) {
        switch item {
        case .inventory:
            didSelectInventory()
        case .groceryList:
            didSelectGroceryList()
        case let .collection(c):
            didSelectCollection(c)
        }
    }

    private func didSelectCollection(_ c: Collection) {
        let vc = MultiSearchViewController(store: store)
        vc.select(ingredients: c.ingredientIDs)
        pushViewController(vc, withBackButtonTitle: "My Stuff")
    }

    private func didSelectInventory() {
        let vc = InventoryViewController(store: store)
        pushViewController(vc)
    }

    private func didSelectGroceryList() {
        let groceryView = GroceryListView()
            .environmentObject(store)
        let vc = UIHostingController(rootView: groceryView)
        pushViewController(vc, withBackButtonTitle: "My Stuff")
    }
}

fileprivate class MyStuffTableView: UITableView {

    // TODO add header view for "add more" button

    var inventoryDelegate: InventoryTableViewDelegate?

    private var diffableDataSource: MyStuffDataSource!
    private let store: Store

    // Undo state
    private var pendingDeletion: (item: Item, collection: Collection)?
    private var undoTimer: Timer?
    private var undoBar: UIView?

    init(store: Store) {
        self.store = store
        super.init(frame: .null, style: .grouped)

        register(CollectionCell.self, forCellReuseIdentifier: CollectionCell.reuseIdentifier)
        register(InventoryCell.self, forCellReuseIdentifier: InventoryCell.reuseIdentifier)
        register(GroceryListCell.self, forCellReuseIdentifier: GroceryListCell.reuseIdentifier)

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
            case .groceryList:
                guard let cell = tableView
                        .dequeueReusableCell(
                            withIdentifier: GroceryListCell.reuseIdentifier) as? GroceryListCell else {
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

        reloadPairings()
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    func reloadPairings() {
        store.collections.retrievePairings { [weak self] pairings in
            guard let self = self else { return }
            let processedPairings = self.processPairings(pairings)

            var snapshot = InventorySnapshot()
            snapshot.appendSections([
                .inventory,
                .groceryList,
                .collections
            ])
            snapshot.appendItems([.inventory], toSection: .inventory)
            snapshot.appendItems([.groceryList], toSection: .groceryList)
            snapshot.appendItems(processedPairings, toSection: .collections)
            DispatchQueue.main.async {
                self.diffableDataSource.apply(snapshot)
            }
        }
    }

    func processPairings(_ pairings: [SQL.PairingData]) -> [Item] {
        return pairings.map { pairingData in
            let ingredientNames = pairingData.ingredientIDs.compactMap { id in
                MatrixStore.ingredient(withGID: id).titleNormalized
            }.sorted().joined(separator: ", ")

            return Item.collection(Collection(title: ingredientNames, id: Int(pairingData.id), ingredientIDs: pairingData.ingredientIDs))
        }
    }

    // MARK: - Delete with Undo

    func deletePairing(_ collection: Collection, item: Item) {
        // Commit any previous pending deletion first
        commitPendingDeletion()

        pendingDeletion = (item: item, collection: collection)

        // Remove from snapshot
        var snapshot = diffableDataSource.snapshot()
        snapshot.deleteItems([item])
        diffableDataSource.apply(snapshot, animatingDifferences: true)

        showUndoBar()

        undoTimer = Timer.scheduledTimer(withTimeInterval: 3.0, repeats: false) { [weak self] _ in
            self?.commitPendingDeletion()
        }
    }

    func commitPendingDeletion() {
        guard let pending = pendingDeletion else { return }
        undoTimer?.invalidate()
        undoTimer = nil
        pendingDeletion = nil
        hideUndoBar()

        let pid = PID(pending.collection.id)
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            do {
                try self?.store.removePairing(id: pid)
            } catch {
                print("Failed to delete pairing \(pid):", error)
            }
        }
    }

    private func undoDelete() {
        undoTimer?.invalidate()
        undoTimer = nil
        guard let pending = pendingDeletion else { return }
        pendingDeletion = nil
        hideUndoBar()

        // Re-insert into snapshot
        var snapshot = diffableDataSource.snapshot()
        snapshot.appendItems([pending.item], toSection: .collections)
        diffableDataSource.apply(snapshot, animatingDifferences: true)
    }

    // MARK: - Undo Bar

    private func showUndoBar() {
        hideUndoBar()

        let bar = UIView()
        bar.backgroundColor = UIColor.black.withAlphaComponent(0.85)
        bar.layer.cornerRadius = 12
        bar.translatesAutoresizingMaskIntoConstraints = false

        let label = UILabel()
        label.text = "Pairing deleted"
        label.textColor = .white
        label.font = .systemFont(ofSize: 15)
        label.translatesAutoresizingMaskIntoConstraints = false

        let undoLabel = UILabel()
        undoLabel.text = "Undo"
        undoLabel.textColor = .systemBlue
        undoLabel.font = .systemFont(ofSize: 15, weight: .semibold)
        undoLabel.isUserInteractionEnabled = true
        undoLabel.translatesAutoresizingMaskIntoConstraints = false
        let tap = UITapGestureRecognizer(target: self, action: #selector(undoTapped))
        undoLabel.addGestureRecognizer(tap)

        bar.addSubview(label)
        bar.addSubview(undoLabel)
        addSubview(bar)

        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: bar.leadingAnchor, constant: 16),
            label.centerYAnchor.constraint(equalTo: bar.centerYAnchor),

            undoLabel.trailingAnchor.constraint(equalTo: bar.trailingAnchor, constant: -16),
            undoLabel.centerYAnchor.constraint(equalTo: bar.centerYAnchor),

            bar.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 16),
            bar.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -16),
            bar.bottomAnchor.constraint(equalTo: safeAreaLayoutGuide.bottomAnchor, constant: -16),
            bar.heightAnchor.constraint(equalToConstant: 48),
        ])

        bar.alpha = 0
        bar.transform = CGAffineTransform(translationX: 0, y: 20)
        UIView.animate(withDuration: 0.25) {
            bar.alpha = 1
            bar.transform = .identity
        }

        self.undoBar = bar
    }

    private func hideUndoBar() {
        guard let bar = undoBar else { return }
        UIView.animate(withDuration: 0.2, animations: {
            bar.alpha = 0
            bar.transform = CGAffineTransform(translationX: 0, y: 20)
        }) { _ in
            bar.removeFromSuperview()
        }
        undoBar = nil
    }

    @objc private func undoTapped() {
        undoDelete()
    }
}

fileprivate protocol InventoryTableViewDelegate {
    func didSelect(_ item: Item)
}

extension MyStuffTableView: UITableViewDelegate {


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let item = diffableDataSource.itemIdentifier(for: indexPath) else {
            return
        }
        inventoryDelegate?.didSelect(item)
        deselectRow(at: indexPath, animated: true)
    }

    func tableView(_ tableView: UITableView, trailingSwipeActionsConfigurationForRowAt indexPath: IndexPath) -> UISwipeActionsConfiguration? {
        guard let item = diffableDataSource.itemIdentifier(for: indexPath),
              case let .collection(collection) = item else {
            return nil
        }

        let deleteAction = UIContextualAction(style: .destructive, title: "Delete") { [weak self] _, _, completionHandler in
            self?.deletePairing(collection, item: item)
            completionHandler(true)
        }

        let config = UISwipeActionsConfiguration(actions: [deleteAction])
        config.performsFirstActionWithFullSwipe = true
        return config
    }
}

fileprivate class MyStuffDataSource: UITableViewDiffableDataSource<Section, Item> {
    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        switch snapshot().sectionIdentifiers[section] {
        case .inventory:
            return nil
        case .groceryList:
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

fileprivate class GroceryListCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    override func updateConfiguration(using state: UICellConfigurationState) {
        accessoryType = .disclosureIndicator
        var config = UIListContentConfiguration.valueCell().updated(for: state)
        config.text = "Grocery List"
        config.secondaryText = ""
        config.image = UIImage(systemName: Config.grocerySymbol)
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
        accessoryType = .none
        var config = defaultContentConfiguration().updated(for: state)
        config.text = item?.title
        contentConfiguration = config
    }
}

fileprivate typealias InventorySnapshot = NSDiffableDataSourceSnapshot<Section, Item>

fileprivate enum Section: Hashable {
    case inventory
    case groceryList
    case collections
}

fileprivate enum Item: Hashable {
    case inventory
    case groceryList
    case collection(Collection)
}

struct Collection: Hashable {
    let title: String
    let id: Int
    let ingredientIDs: [GID]

    func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
}
