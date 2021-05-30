import KitchenCommon
import UIKit

protocol SnapshotStrategy {

    typealias Snapshot = NSDiffableDataSourceSnapshot<TableSection, TableItem>

    var navigationTitle: String { get }

    var sectionIndexTitles: [String]? { get }

    var sections: [TableSection] { get }

    func items(forSection s: TableSection) -> [TableItem]?

    func titleForHeader(inSection s: TableSection) -> String

    func update(selection: MatrixStore.Selection)
    
    func update(searchQuery: String)

    func onCompletion(snapshot: Snapshot, tableView: UITableView) // TODO: remove concrete TableView reference

}

extension SnapshotStrategy {
    func snapshot() -> Snapshot {
        var snapshot = Snapshot()
        snapshot.appendSections(sections)
        for section in sections {
            guard let gs = items(forSection: section) else {
                continue
            }
            snapshot.appendItems(gs, toSection: section)
        }
        return snapshot
    }
}
