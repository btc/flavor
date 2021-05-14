//
//  MultiSearchDiffableDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

protocol Parent {
    func didSelect(ingredient g: Ingredient)
}

class TableDataSource: UITableViewDiffableDataSource<String, Ingredient>, UITableViewDelegate {

    unowned var coordinator: Coordinator!

    var viewModel: InitialModel!

    /*
     TODO(btc): this is perhaps only appropriate in the initial state. when
     transitioning to the "many" state, it may become necessary to construct
     snapshots in response to user activity. when a user selects an ingredient,
     the selection state will change. in response, the view model used will change.\
     when the view model changes, the rules used to decide how everything works will
     also change. not just the table appearance, but also the search bar and navigation
     bar. perhaps all of these behaviors belong in a strategy.

     perhaps there is a coordinator which owns the data source. the coordinator is
     responsible for selecting the appropriate strategy for the search state. each
     strategy implements functionality for configuring the search, navigation, etc.
     each strategy is responsible for registering behaviors that pertain to its functionality?

     perhaps the initial strategy is what owns the initial view model.

     should the strategy be the delegate? can the delegate be swapped out on the fly?
    */
    func applyInitialSnapshot() {
        apply(initialSnapshot(), animatingDifferences: true)
    }

    private func initialSnapshot() -> NSDiffableDataSourceSnapshot<String, Ingredient> {
        var snapshot = NSDiffableDataSourceSnapshot<String, Ingredient>()
        snapshot.appendSections(viewModel.sections)
        for section in viewModel.sections {
            guard let gs = viewModel.ingredients(forSection: section) else {
                continue
            }
            snapshot.appendItems(gs, toSection: section)
        }
        return snapshot
    }

    // MARK: - DataSource

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        viewModel.titleForHeader(inSection: section)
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

    // MARK: - Delegate

    func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let g = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didSelect(ingredient: g)
    }
}
