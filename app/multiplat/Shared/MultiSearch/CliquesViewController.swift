//
//  CliquesViewController.swift
//  flavordb
//

import UIKit
import KitchenCommon

class CliquesViewController: UITableViewController {

    private let store: Store
    private let cliques: [[GID]]

    // Sections grouped by clique size: [(size, [clique])]
    private let sections: [(size: Int, cliques: [[GID]])]

    init(store: Store, inventoryGIDs: [GID]) {
        self.store = store
        self.cliques = MatrixStore.findInventoryCliques(inventoryGIDs)

        // Group cliques by size
        let grouped = Dictionary(grouping: self.cliques) { $0.count }
        self.sections = grouped
            .sorted { $0.key > $1.key }
            .map { (size: $0.key, cliques: $0.value) }

        super.init(style: .grouped)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Cliques"
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "CliqueCell")

        if sections.isEmpty {
            let label = UILabel()
            label.text = "No cliques found in your inventory.\nAdd more ingredients to discover pairings."
            label.textAlignment = .center
            label.textColor = .secondaryLabel
            label.numberOfLines = 0
            label.font = .preferredFont(forTextStyle: .body)
            tableView.backgroundView = label
        }
    }

    // MARK: - Data Source

    override func numberOfSections(in tableView: UITableView) -> Int {
        sections.count
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections[section].cliques.count
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        let size = sections[section].size
        return size == 1 ? "1 Ingredient" : "\(size) Ingredients"
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "CliqueCell", for: indexPath)
        let clique = sections[indexPath.section].cliques[indexPath.row]
        let display = clique.map { MatrixStore.normalizedTitle(of: $0) }
            .map { Config.Multi.rowTextTransform($0) }
            .joined(separator: ", ")

        var config = cell.defaultContentConfiguration()
        config.text = display
        cell.contentConfiguration = config
        cell.accessoryType = .disclosureIndicator
        return cell
    }

    // MARK: - Selection

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let clique = sections[indexPath.section].cliques[indexPath.row]
        searchWith(clique)
        tableView.deselectRow(at: indexPath, animated: true)
    }

    // MARK: - Context Menu

    override func tableView(_ tableView: UITableView, contextMenuConfigurationForRowAt indexPath: IndexPath, point: CGPoint) -> UIContextMenuConfiguration? {
        let clique = sections[indexPath.section].cliques[indexPath.row]
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
            let searchAction = UIAction(
                title: "Search with These",
                image: UIImage(systemName: "magnifyingglass")
            ) { [weak self] _ in
                self?.searchWith(clique)
            }
            let saveAction = UIAction(
                title: "Save to My Pairings",
                image: UIImage(systemName: "heart")
            ) { [weak self] _ in
                self?.savePairing(clique)
            }
            return UIMenu(children: [searchAction, saveAction])
        }
    }

    // MARK: - Actions

    private func searchWith(_ clique: [GID]) {
        let vc = MultiSearchViewController(store: store)
        vc.select(ingredients: clique)
        pushViewController(vc, withBackButtonTitle: "Cliques")
    }

    private func savePairing(_ clique: [GID]) {
        store.collections.savePairing(clique) { [weak self] success in
            DispatchQueue.main.async {
                if success {
                    self?.toast("Saved Pairing")
                } else {
                    self?.toast("Pairing already saved")
                }
            }
        }
    }
}
