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

    var sectionIndexTitles: [String]? {
        if aSingleIngredientIsSelected {
            return nil
        }
        return ["$", "R"] // for selected and recipes
            + results.ranks.map { r in
                r.isPerfect ? "P" : String(r.matched)
            }
            + ["E"] // is for End
    }

    var sections: [TableSection] {
        var ret = [TableSection.pairingsSelection, TableSection.recipes]
            + results.ranks.map { TableSection.pairings($0.id) }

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
        case let .pairings(rankID):
            guard let rank = rank(id: rankID) else {
                return nil
            }
            return store.matrix.ingredients(rank.ids)
                .map { g in
                    IngredientItem(g: g)
                }
                .map {
                .ingredient($0)
            }
        case .pairingsSelection:
            return store.matrix.ingredients(results.selection)
                .map { g in 
                    IngredientItem(g: g)
                }
                .map  {
                .ingredient($0)
            }
        case .recipes:
            return store.recipes.search(ingredients: Array(results.selection.gids), limit: 5)
                .map { id in
                    let r = store.recipes.recipe(id)
                    let (intersection, ingredients) = selectionIntersection(withRecipe: r.id)
                    let desc = intersection.map {
                        $0.titleNormalized
                    }.joined(separator: ", ")
                    var item = RecipeItem(r)
                    item.secondaryText = "\(intersection.count) of \(ingredients.count) (\(desc))"
                    return item
                }
                .map {
                    .recipe($0)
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


    // MARK: - MISC

    private func selectionIntersection(withRecipe r: RID) -> ([Ingredient], [GID]) {
        let gs = store.recipes.ingredients(inRecipe: r)
        let isect = results.selection.gids.intersection(gs)
        let igs = store.matrix.ingredients(Array(isect))
        return (igs, gs)
    }
}
