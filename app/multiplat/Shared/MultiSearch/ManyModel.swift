//
//  SearchStrategyMany.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/12/21.
//

import UIKit
import KitchenCommon

class ManyModel {
    let store: Store
    var results: MatrixStore.Result = MatrixStore.Result()

    var count: Int {
        results.selection.count
    }

    var aSingleIngredientIsSelected: Bool {
        count == 1
    }

    init(store: Store) {
        self.store = store
    }
}

extension ManyModel: SnapshotStrategy {

    var navigationTitle: String {
        if aSingleIngredientIsSelected, let gid = results.selection.gids.first {
            return store.matrix.normalizedTitle(of: gid).uppercased()
        }
        let noun = count > 1 ? "flavors" : "flavor"
        return "\(count) \(noun)".uppercased()
    }

    var sections: [TableSection] {
        var ret = [TableSection.pairingsSelection, TableSection.recipes]
            + results.ranks.map { TableSection.pairings($0) }

        if !aSingleIngredientIsSelected {
            ret.append(.footer)
        }
        return ret
    }

    func update(selection s: MatrixStore.Selection) {
        results = store.matrix.pairings(s)
    }

    func update(searchQuery: String) {} // noop

    func items(forSection s: TableSection) -> [TableItem]? {

        switch s {
        case let .pairings(rank):
            return store.matrix.ingredients(rank.ids).map {
                .ingredient($0)
            }
        case .pairingsSelection:
            return store.matrix.ingredients(results.selection).map  {
                .ingredient($0)
            }
        case .recipes:
            return store.recipes.search(ingredients: Array(results.selection.gids), limit: 5)
                .map {
                    .recipe(store.recipes.recipe($0))
                }
        default:
            return nil
        }
    }

    func titleForHeader(inSection s: TableSection) -> String {
        switch s {
        case .recipes:
            return "RECIPE IDEAS"
        case .footer:
            return "END"
        case .pairingsSelection:
            return "SELECTED FLAVOR$"
        case let .pairings(rank):
            return dynamicHeaderText(for: rank)
        default:
            return "BUG"
        }
    }

    func onCompletion(snapshot: Snapshot, tableView: UITableView) {
        for s in snapshot.sectionIdentifiers {
            guard let idx = snapshot.indexOfSection(s) else {
                return
            }
            guard let h = tableView.headerView(forSection: idx) else {
                return
            }

            var config = h.defaultContentConfiguration()
            config.text = titleForHeader(inSection: s)
            h.contentConfiguration = config
        }
    }

    private func rank(id: Int) -> MatrixStore.Result.Rank? {
        results.ranks.first { r in r.id == id }
    }

    private func dynamicHeaderText(for rank: MatrixStore.Result.Rank) -> String {
        if rank.isPerfect {
            let noun = rank.ids.count == 1 ? "PAIRING" : "PAIRINGS"
            return "\(rank.ids.count) PERFECT \(noun)"
        } else {
            return "PAIRS WITH \(rank.matched) OF \(rank.queryCount)"
        }

    }

    private func staticHeaderText(for rank: MatrixStore.Result.Rank) -> String {
        if rank.isPerfect {
            return "perfect"
        }
        return "pairs with all but \(rank.id)"
    }
}
