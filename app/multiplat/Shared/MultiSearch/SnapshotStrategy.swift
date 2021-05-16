import KitchenCommon
import UIKit

protocol SnapshotStrategy {

    typealias Snapshot = NSDiffableDataSourceSnapshot<TableSection, Ingredient>

    var navigationTitle: String { get }

    var sectionIndexTitles: [String]? { get }

    var sections: [TableSection] { get }

    func ingredients(forSection s: TableSection) -> [Ingredient]?

    func titleForHeader(inSection s: TableSection) -> String

    func update(selection: MatrixStore.Selection)
    
    func update(searchQuery: String)

    func onCompletion(snapshot: Snapshot, tableView: UITableView)

}

extension SnapshotStrategy {
    func snapshot() -> Snapshot {
        var snapshot = Snapshot()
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
