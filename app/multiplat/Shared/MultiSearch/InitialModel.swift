//
//  InitialIngredientViewModel.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import KitchenCommon
import UIKit

class InitialModel: SnapshotStrategy {

    private var alphas: String
    private let store: Store
    private var ingredients: [String: [Ingredient]]

    init(store: Store) {
        let gs = Self.groupIngredients(store.ingredients)
        self.alphas = Self.computeAlphas(gs)
        self.ingredients = gs
        self.store = store
    }

    // MARK: - STATIC

    private static func computeAlphas(_ gs: [String: [Ingredient]]) -> String {
        "abcdefghijklmnopqrstuvwxyz"
            .map { $0.lowercased() }
            .filter { gs[$0] != nil }
            .joined()
    }

    private static func groupIngredients(_ gs: [Ingredient]) -> [String: [Ingredient]] {
        Dictionary(grouping: gs) {
            $0.titleNormalized.first!.lowercased()
        }
        .mapValues { gs in
            gs.sorted { (a, b) in a.titleOriginal < b.titleOriginal }
        }
    }

    var navigationTitle: String { "Search" }

    var numberOfSections: Int {
        alphas.count
    }

    var sectionIndexTitles: [String]? {
        alphas.map { $0.uppercased() }
    }

    var sections: [TableSection] {
        (0..<numberOfSections).map {
            let s = alpha(forSection: $0)
            return .az(s)
        }
    }

    private func alpha(forSection n: Int) -> String {
        let i = alphas.index(alphas.startIndex, offsetBy: n)
        return alphas[i].lowercased()
    }

    private func ingredients(forSection n: Int) -> [Ingredient]? {
        ingredients[alpha(forSection: n)]
    }

    func ingredients(forSection s: String) -> [Ingredient]? {
        ingredients[s]
    }

    func items(forSection s: TableSection) -> [TableItem]? {
        switch s {
        case let .az(value):
            return ingredients(forSection: value)?.map { g in
                TableItem.ingredient(IngredientItem(g: g))
            }
        default:
            return nil
        }
    }

    func ingredient(forIndexPath path: IndexPath) -> Ingredient? {
        return ingredients(forSection: path.section)?[path.row]
    }

    func numberOfRows(inSection s: Int) -> Int {
        ingredients(forSection: s)?.count ?? 0
    }

    func titleForHeader(inSection s: TableSection) -> String {
        // TODO "is for Awareness"
        guard case let .az(value) = s else {
            return "BUG3"
        }
        return value.uppercased()
    }

    func titleForHeader(inSection i: Int) -> String {
        // TODO "is for Awareness"
        alpha(forSection: i).uppercased()
    }

    func update(searchQuery: String) {
        // TODO maybe better to deal with optional closer to the source, depending
        // on how other strategy intends to deal with it
        let gs = store.search(searchQuery)
        let grouped = Self.groupIngredients(gs)
        self.alphas = Self.computeAlphas(grouped)
        self.ingredients = grouped
    }

    func update(selection: MatrixStore.Selection) {} // noop

    func onCompletion(snapshot: Snapshot, tableView: UITableView) {} // noop
}
