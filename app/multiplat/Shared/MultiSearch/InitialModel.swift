//
//  InitialIngredientViewModel.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import KitchenCommon
import UIKit

class InitialModel: SnapshotStrategy {

    private let alphas: String
    private let ingredients: [String: [Ingredient]]

    init(store: Store) {

        let gs = Self.loadIngredientData(store)

        self.alphas = "abcdefghijklmnopqrstuvwxyz"
            .map { $0.lowercased() }
            .filter { gs[$0] != nil }
            .joined()

        self.ingredients = gs
    }

    private static func loadIngredientData(_ store: Store) -> [String: [Ingredient]] {
        Dictionary(grouping: store.ingredients) {
            $0.titleNormalized.first!.lowercased()
        }
        .mapValues { gs in
            gs.sorted { (a, b) in a.titleOriginal < b.titleOriginal }
        }
    }

    func configure(_ nc: UINavigationController) {
        nc.navigationItem.searchController?.definesPresentationContext = false
        nc.navigationItem.searchController?.obscuresBackgroundDuringPresentation = false
        nc.navigationItem.hidesSearchBarWhenScrolling = false
        nc.navigationItem.largeTitleDisplayMode = .always
        // prefersLargeTitles enables the big title text above search bar
        nc.navigationBar.prefersLargeTitles = true
    }

    func updateSearchResults(_ text: String) {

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

    func ingredients(forSection s: TableSection) -> [Ingredient]? {
        switch s {
        case let .az(value):
            return ingredients(forSection: value)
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

    func update(selection: Set<GID>) {} // noop

    func onCompletion(snapshot: Snapshot, tableView: UITableView) {} // noop
}
