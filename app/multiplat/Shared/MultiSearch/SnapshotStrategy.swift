import KitchenCommon
import UIKit

protocol SnapshotStrategy {
    var sectionIndexTitles: [String]? { get }
    var sections: [TableSection] { get }
    func ingredients(forSection s: TableSection) -> [Ingredient]?
    func titleForHeader(inSection s: TableSection) -> String
    func update(selection: Set<GID>)
}

extension SnapshotStrategy {
    func snapshot() -> NSDiffableDataSourceSnapshot<TableSection, Ingredient> {
        var snapshot = NSDiffableDataSourceSnapshot<TableSection, Ingredient>()
        snapshot.appendSections(sections)
        for section in sections {
            guard let gs = ingredients(forSection: section) else {
                continue
            }
            snapshot.appendItems(gs, toSection: section)
        }
        return snapshot
    }
}
