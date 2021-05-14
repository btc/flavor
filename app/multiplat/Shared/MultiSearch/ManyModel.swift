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

    init(store: Store) {
        self.store = store
    }
}

extension ManyModel: SnapshotStrategy {
    func configure(_ nc: UINavigationController) {

        // TODO UIViewPropertyAnimator
        // TODO try removing some of these and see what happens

        nc.navigationItem.searchController?.definesPresentationContext = true
        nc.navigationItem.hidesSearchBarWhenScrolling = true
        nc.navigationItem.largeTitleDisplayMode = .never
        nc.navigationBar.prefersLargeTitles = false
    }

    func updateSearchResults(_ text: String) {} // noop


    func update(selection ingredients: Set<GID>) {
        results = store.matrix.pairings(Array(ingredients))
    }

    var navigationTitle: String {
        if let count = results.ranks.first?.queryCount {
            let noun = count > 1 ? "ingredients" : "ingredient"
            return "\(count) \(noun) selected"
        }
        return "Explore" // TODO log error
    }

    var sectionIndexTitles: [String]? {
        nil
    }

    var sections: [TableSection] {
        results.ranks.map {
            TableSection.pairings($0.id)
        }
    }

    func ingredients(forSection s: TableSection) -> [Ingredient]? {
        guard case let .pairings(rankID) = s else {
            return nil
        }
        guard let rank = rank(id: rankID) else {
            return nil
        }
        return store.matrix.ingredients(rank.ids)
    }

    func titleForHeader(inSection s: TableSection) -> String {
        switch s {
        case let .pairings(id):
            guard let rank = rank(id: id) else {
                return "BUG1"
            }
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
            h.textLabel?.text = titleForHeader(inSection: s)
            h.textLabel?.sizeToFit()
        }
    }

    private func rank(id: Int) -> MatrixStore.Result.Rank? {
        results.ranks.first { r in r.id == id }
    }

    private func dynamicHeaderText(for rank: MatrixStore.Result.Rank) -> String {
        if rank.isPerfect {
            let noun = rank.ids.count == 1 ? "pairing" : "pairings"
            return "\(rank.ids.count) perfect \(noun)"
        }
        return "pairs with \(rank.matched) of \(rank.queryCount)"
    }

    private func staticHeaderText(for rank: MatrixStore.Result.Rank) -> String {
        if rank.isPerfect {
            return "perfect"
        }
        return "pairs with all but \(rank.id)"
    }
}
