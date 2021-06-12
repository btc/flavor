//
//  MultiSearchDiffableDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.

import UIKit
import KitchenCommon

class TableDataSource: UITableViewDiffableDataSource<TableSection, TableItem>, UITableViewDelegate {

    private unowned var coordinator: Coordinator!
    private unowned var tableView: UITableView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(tableView: UITableView, coordinator: Coordinator) -> TableDataSource {
        let dataSource = TableDataSource(tableView: tableView) {
            tableView, _, item in
            return coordinator.cell(for: item, in: tableView)
        }

        TableHeaderView.registerForReuse(on: tableView)
        tableView.prefetchDataSource = dataSource
        tableView.allowsMultipleSelection = true
        tableView.delegate = dataSource
        dataSource.tableView = tableView
        dataSource.coordinator = coordinator
        return dataSource
    }

    override func apply(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, TableItem>,
                        animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {

        super.apply(snapshot, animatingDifferences: animatingDifferences) {
            self.onCompletion(snapshot)
            completion?()
        }
    }

    private func onCompletion(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, TableItem>) {

        self.viewModel.onCompletion(snapshot: snapshot, tableView: tableView)

        reconcileRowSelection()

        tableView.reloadSectionIndexTitles()

        // TODO: this is a fix for the view appearing weird when scrolling to top
        // FIXME: this is weird when recipes present

        if snapshot.sectionIdentifiers.contains(.pairingsSelection)
            && snapshot.numberOfItems(inSection: .pairingsSelection) == 1 {
            let indexPath = IndexPath(row: NSNotFound, section: 0)
            tableView.scrollToRow(at: indexPath, at: .top, animated: true)
        }
    }

    // this method ameliorates issues with selections being inconsistent after `apply`
    private func reconcileRowSelection() {
        self.tableView.indexPathsForSelectedRows?
            .forEach { indexPath in
                self.tableView.deselectRow(at: indexPath, animated: false)
            }
        self.coordinator.selectedIngredients
            .forEach { g in
                guard let indexPath = self.indexPath(for: .ingredient(g)) else {
                    return
                }
                self.tableView.selectRow(at: indexPath, animated: false, scrollPosition: .none)
            }
    }

    // MARK: - DataSource

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        // TODO: set title in the TableHeaderView?
        let s = snapshot().sectionIdentifiers[section]
        return viewModel.titleForHeader(inSection: s)
    }

    func tableView(_ tableView: UITableView, heightForHeaderInSection section: Int) -> CGFloat {
        if coordinator.selection.isEmpty {
            return UITableView.automaticDimension
        }
        let s = snapshot().sectionIdentifiers[section]
        switch s {
        case .recipes, .pairingsSelection:
            return Config.Multi.actionHeaderHeight
        default:
            return Config.Multi.standardHeaderHeight
        }
    }
    // MARK: - DataSource Index Titles

    override func sectionIndexTitles(for tableView: UITableView) -> [String]? {
        viewModel.sectionIndexTitles
    }

    // NB(btc): when using diffable datasource, this method seems to be required
    // in order for the index swipe gesture to be recognized
    override func tableView(_ tableView: UITableView,
                            sectionForSectionIndexTitle title: String,
                            at index: Int) -> Int {
        return index
    }

    // TODO(btc): want the header to refresh but want the section to be the same
    // what is manual way to accomplish? 
    // MARK: - Delegate
//
//    func scrollViewDidEndDragging(_ scrollView: UIScrollView, willDecelerate decelerate: Bool) {
//        coordinator.changeTabBar(hidden: scrollView.shouldHideTabBar())
//    }

    func scrollViewDidEndDragging(_ scrollView: UIScrollView, willDecelerate decelerate: Bool) {
        coordinator.changeTabBar(hidden: scrollView.shouldHideTabBar())
    }

    func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didSelect(item: item)
    }

    func tableView(_ tableView: UITableView, didDeselectRowAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didDeselect(item: item)
    }

    func tableView(_ tableView: UITableView, viewForHeaderInSection section: Int) -> UIView? {
        let id = snapshot().sectionIdentifiers[section]
        let v = TableHeaderView.dequeue(from: tableView, forSection: id)
        var config = v.defaultContentConfiguration()
        config.text = viewModel.titleForHeader(inSection: id)
        v.contentConfiguration = config
        v.coordinator = coordinator
        return v
    }

    func tableView(_ tableView: UITableView,
                   contextMenuConfigurationForRowAt indexPath: IndexPath,
                   point: CGPoint) -> UIContextMenuConfiguration? {

        // TODO: do something else for recipes

        guard let item = self.itemIdentifier(for: indexPath) else {
            return nil
        }

        switch item {
        case let .ingredient(g):
            return contextMenuConfigurationFor(ingredient: g, at: indexPath)
        case let .recipe(r):
            return contextMenuConfigurationFor(recipe: r)
        }
    }

    func contextMenuConfigurationFor(ingredient g: Ingredient, at indexPath: IndexPath) -> UIContextMenuConfiguration? {
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in

            let inInventory = self.coordinator.store.collections.inventory(contains: g.id)

            return UIMenu(title: "", children: [
                UIAction(
                    title: NSLocalizedString(inInventory
                                                ? "Remove from Inventory" : "Add to Inventory", comment: ""),
                    image: UIImage(systemName: inInventory
                                    ? Config.inventorySymbolRemove : Config.inventorySymbolAdd)
                ) { _ in
                    self.coordinator.toggleInventory(g)
                },
                UIAction(
                    title: NSLocalizedString("Add to Selection", comment: ""),
                    image: UIImage(systemName: "plus")
                ) { _ in
                    guard let item = self.itemIdentifier(for: indexPath) else {
                        return
                    }
                    self.coordinator.didSelect(item: item)
                }
            ])
        }
    }

    func contextMenuConfigurationFor(recipe: Recipe) -> UIContextMenuConfiguration? {
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in

            return UIMenu(title: "", children: [
                UIAction(
                    title: NSLocalizedString("Share Recipe", comment: ""),
                    image: UIImage(systemName: "square.and.arrow.up")
                ) { _ in
                    self.coordinator.shareRecipe(recipe)
                }
            ])
        }
    }

    // MARK: - Coordinator

    func setNeedsConfiguration(items: [TableItem]) {
        items
            .compactMap {
                indexPath(for: $0)
            }
            .compactMap { indexPath in
                tableView.cellForRow(at: indexPath)
            }
            .forEach { (cell: UITableViewCell) in
                cell.setNeedsUpdateConfiguration()
            }
    }
}

extension TableDataSource: UITableViewDataSourcePrefetching {
    func tableView(_ tableView: UITableView, prefetchRowsAt indexPaths: [IndexPath]) {
        coordinator.prefetchItemsAt(indexPaths: indexPaths)
    }
}
