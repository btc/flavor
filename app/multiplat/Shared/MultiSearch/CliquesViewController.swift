//
//  CliquesViewController.swift
//  flavordb
//

import UIKit
import KitchenCommon

class CliquesViewController: UITableViewController {

    private let store: Store
    private let allCliques: [[GID]]

    private var currentMode: ViewMode = .flat {
        didSet {
            UserDefaults.standard.set(currentMode.rawValue, forKey: Config.Cliques.modeKey)
            reloadSections()
        }
    }
    private var recipeCount: Int = 1 {
        didSet {
            UserDefaults.standard.set(recipeCount, forKey: Config.Cliques.recipeCountKey)
            reloadSections()
        }
    }

    // MARK: - Section model

    private enum ViewMode: String, CaseIterable {
        case flat = "Flat"
        case grouped = "Grouped"
        case unique = "Unique"
        case diverse = "Diverse"
    }

    private struct Section {
        let title: String
        let rows: [Row]
    }

    private struct Row {
        let displayText: String
        let gids: [GID]
        let scorePill: (text: String, isHigh: Bool)?
        let recipes: [String]
    }

    private var sections: [Section] = []

    // MARK: - Init

    init(store: Store, inventoryGIDs: [GID]) {
        self.store = store
        self.allCliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        super.init(style: .grouped)

        if let saved = UserDefaults.standard.string(forKey: Config.Cliques.modeKey),
           let mode = ViewMode(rawValue: saved) {
            currentMode = mode
        }
        let savedCount = UserDefaults.standard.object(forKey: Config.Cliques.recipeCountKey)
        if let count = savedCount as? Int {
            recipeCount = count
        }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    // MARK: - Lifecycle

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Cliques"
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "CliqueCell")
        setupMenuButton()
        reloadSections()
    }

    // MARK: - Menu

    private func setupMenuButton() {
        navigationItem.rightBarButtonItem = UIBarButtonItem(
            image: UIImage(systemName: "line.3.horizontal.decrease.circle"),
            menu: buildMenu()
        )
    }

    private func buildMenu() -> UIMenu {
        let modeActions = ViewMode.allCases.map { mode in
            UIAction(
                title: mode.rawValue,
                state: mode == currentMode ? .on : .off
            ) { [weak self] _ in
                self?.currentMode = mode
                self?.setupMenuButton()
            }
        }
        let modeSection = UIMenu(title: "", options: .displayInline, children: modeActions)

        let recipeOptions: [(String, Int)] = [("No Recipes", 0), ("1 Recipe", 1), ("2 Recipes", 2)]
        let recipeActions = recipeOptions.map { (title, count) in
            UIAction(
                title: title,
                state: count == recipeCount ? .on : .off
            ) { [weak self] _ in
                self?.recipeCount = count
                self?.setupMenuButton()
            }
        }
        let recipeSection = UIMenu(title: "", options: .displayInline, children: recipeActions)

        return UIMenu(children: [modeSection, recipeSection])
    }

    // MARK: - Section building

    private func reloadSections() {
        switch currentMode {
        case .flat:
            sections = buildFlatSections()
        case .grouped:
            sections = buildGroupedSections()
        case .unique:
            sections = buildUniqueSections()
        case .diverse:
            sections = buildDiverseSections()
        }

        if isViewLoaded {
            tableView.backgroundView = sections.isEmpty ? makeEmptyLabel() : nil
            tableView.reloadData()
        }
    }

    private func buildFlatSections() -> [Section] {
        let bySize = Dictionary(grouping: allCliques) { $0.count }
        return bySize
            .sorted { $0.key > $1.key }
            .map { size, cliques in
                let title = size == 1 ? "1 Ingredient" : "\(size) Ingredients"
                let rows = cliques.map { clique in
                    Row(
                        displayText: displayString(for: clique),
                        gids: clique,
                        scorePill: nil,
                        recipes: recipeTitles(for: clique)
                    )
                }
                return Section(title: title, rows: rows)
            }
    }

    private func buildGroupedSections() -> [Section] {
        let groups = MatrixStore.groupInventoryCliques(allCliques)
        return groups.map { group in
            let isSingleton = group.variants.count == 1
            let title: String
            if isSingleton {
                title = displayString(for: group.core)
            } else {
                let coreDisplay = group.core.map { Config.Multi.rowTextTransform(MatrixStore.normalizedTitle(of: $0)) }
                    .joined(separator: ", ")
                title = "\(coreDisplay) + 1"
            }

            let rows: [Row]
            if isSingleton {
                rows = [Row(
                    displayText: displayString(for: group.core),
                    gids: group.core,
                    scorePill: nil,
                    recipes: recipeTitles(for: group.core)
                )]
            } else {
                let coreSet = Set(group.core)
                rows = group.variants.map { variant in
                    let diff = variant.filter { !coreSet.contains($0) }
                    let diffDisplay = diff.map { Config.Multi.rowTextTransform(MatrixStore.normalizedTitle(of: $0)) }
                        .joined(separator: ", ")
                    return Row(
                        displayText: "+ \(diffDisplay)",
                        gids: variant,
                        scorePill: nil,
                        recipes: recipeTitles(for: variant)
                    )
                }
            }

            return Section(title: title, rows: rows)
        }
    }

    private func buildUniqueSections() -> [Section] {
        let scored = MatrixStore.scoreCliquesByUniqueness(allCliques)
        let high = scored.filter { $0.score >= 0.5 }
        let low = scored.filter { $0.score < 0.5 }

        var result: [Section] = []

        if !high.isEmpty {
            let rows = high.map { item in
                Row(
                    displayText: displayString(for: item.clique),
                    gids: item.clique,
                    scorePill: (text: String(format: "%.2f", item.score), isHigh: true),
                    recipes: recipeTitles(for: item.clique)
                )
            }
            result.append(Section(title: "Most Unique", rows: rows))
        }

        if !low.isEmpty {
            let rows = low.map { item in
                Row(
                    displayText: displayString(for: item.clique),
                    gids: item.clique,
                    scorePill: (text: String(format: "%.2f", item.score), isHigh: false),
                    recipes: recipeTitles(for: item.clique)
                )
            }
            result.append(Section(title: "Common", rows: rows))
        }

        return result
    }

    private func buildDiverseSections() -> [Section] {
        let diverse = MatrixStore.diverseCliques(allCliques)
        guard !diverse.isEmpty else { return [] }
        let rows = diverse.map { clique in
            Row(
                displayText: displayString(for: clique),
                gids: clique,
                scorePill: nil,
                recipes: recipeTitles(for: clique)
            )
        }
        return [Section(title: "Tonight's Ideas", rows: rows)]
    }

    // MARK: - Helpers

    private func displayString(for clique: [GID]) -> String {
        clique.map { MatrixStore.normalizedTitle(of: $0) }
            .map { Config.Multi.rowTextTransform($0) }
            .joined(separator: ", ")
    }

    private func recipeTitles(for clique: [GID]) -> [String] {
        guard recipeCount > 0 else { return [] }
        return MatrixStore.topRecipes(for: clique, count: recipeCount)
    }

    private func makeEmptyLabel() -> UILabel {
        let label = UILabel()
        label.text = "No cliques found in your inventory.\nAdd more ingredients to discover pairings."
        label.textAlignment = .center
        label.textColor = .secondaryLabel
        label.numberOfLines = 0
        label.font = .preferredFont(forTextStyle: .body)
        return label
    }

    // MARK: - Data Source

    override func numberOfSections(in tableView: UITableView) -> Int {
        sections.count
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections[section].rows.count
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        sections[section].title
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "CliqueCell", for: indexPath)
        let row = sections[indexPath.section].rows[indexPath.row]

        var config = cell.defaultContentConfiguration()
        config.text = row.displayText

        if !row.recipes.isEmpty {
            config.secondaryText = row.recipes.joined(separator: "\n")
            config.secondaryTextProperties.color = .secondaryLabel
            config.secondaryTextProperties.font = .preferredFont(forTextStyle: .caption1)
            config.secondaryTextProperties.numberOfLines = 2
        } else {
            config.secondaryText = nil
        }

        cell.contentConfiguration = config
        cell.accessoryType = .disclosureIndicator

        if let pill = row.scorePill {
            let label = UILabel()
            label.text = pill.text
            label.font = .monospacedDigitSystemFont(ofSize: 11, weight: .medium)
            label.textColor = pill.isHigh
                ? UIColor(red: 0.204, green: 0.780, blue: 0.349, alpha: 1.0)
                : UIColor(red: 1.0, green: 0.624, blue: 0.039, alpha: 1.0)
            label.backgroundColor = pill.isHigh
                ? UIColor(red: 0.165, green: 0.290, blue: 0.165, alpha: 1.0)
                : UIColor(red: 0.290, green: 0.227, blue: 0.102, alpha: 1.0)
            label.textAlignment = .center
            label.layer.cornerRadius = 4
            label.clipsToBounds = true
            let size = label.sizeThatFits(CGSize(width: 100, height: 20))
            label.frame = CGRect(x: 0, y: 0, width: size.width + 14, height: size.height + 4)
            cell.accessoryView = label
        } else {
            cell.accessoryView = nil
        }

        return cell
    }

    // MARK: - Selection

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let row = sections[indexPath.section].rows[indexPath.row]
        searchWith(row.gids)
        tableView.deselectRow(at: indexPath, animated: true)
    }

    // MARK: - Context Menu

    override func tableView(_ tableView: UITableView, contextMenuConfigurationForRowAt indexPath: IndexPath, point: CGPoint) -> UIContextMenuConfiguration? {
        let row = sections[indexPath.section].rows[indexPath.row]
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
            let searchAction = UIAction(
                title: "Search with These",
                image: UIImage(systemName: "magnifyingglass")
            ) { [weak self] _ in
                self?.searchWith(row.gids)
            }
            let saveAction = UIAction(
                title: "Save to My Pairings",
                image: UIImage(systemName: "heart")
            ) { [weak self] _ in
                self?.savePairing(row.gids)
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
