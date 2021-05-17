//
//  MultiSearchDiffableDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

class TableDataSource: UITableViewDiffableDataSource<TableSection, Ingredient>, UITableViewDelegate {

    private unowned var coordinator: Coordinator!
    private unowned var tableView: UITableView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(tableView: UITableView, coordinator: Coordinator) -> TableDataSource {
        let dataSource = TableDataSource(tableView: tableView) {
            tableView, _, ingredient in

            let ident = "UITableViewCell" // TODO: extract
            let cell = tableView
                .dequeueReusableCell(withIdentifier: ident) ?? {
                    let c = UITableViewCell()
                    c.selectedBackgroundView = {
                        let v = UIView()
                        v.backgroundColor = UIColor.systemGray6
                        return v
                    }()
                    return c
                }()

            cell.textLabel?.text = ingredient.titleNormalized.uppercased()

            return cell
        }
        TableHeaderView.registerForReuse(on: tableView)
        tableView.allowsMultipleSelection = true
        tableView.delegate = dataSource
        dataSource.tableView = tableView
        dataSource.coordinator = coordinator
        return dataSource
    }

    override func apply(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, Ingredient>,
                        animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {

        super.apply(snapshot, animatingDifferences: animatingDifferences) {
            self.onCompletion(snapshot)
            completion?()
        }
    }

    private func onCompletion(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, Ingredient>) {
        self.viewModel.onCompletion(snapshot: snapshot, tableView: self.tableView)
        reconcileRowSelection()
        tableView.reloadSectionIndexTitles()

        // TODO: this is a fix for the view appearing weird when scrolling to top
        if self.tableView.indexPathsForSelectedRows?.count ?? 0 == 1 {
            self.tableView.scrollToNearestSelectedRow(at: .top, animated: true)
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
                guard let indexPath = self.indexPath(for: g) else {
                    return
                }
                self.tableView.selectRow(at: indexPath, animated: false, scrollPosition: .none)
            }
    }

    // MARK: - DataSource

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        let s = snapshot().sectionIdentifiers[section]
        return viewModel.titleForHeader(inSection: s)
    }

    /*

     TODO add UIButtonTypeSystem to $selected ingredients header entitled "clear"

     func tableView(_ tableView: UITableView, viewForHeaderInSection section: Int) -> UIView? {

         let frame = tableView.frame
         let button = UIButton(frame: CGRect(x: 5, y: 10, width: 15, height: 15))
         button.tag = section
         button.setImage(UIImage(named: "remove_button"), for: UIControl.State.normal)
         button.addTarget(self,action:#selector(buttonClicked),for:.touchUpInside)

         let headerView = UIView(frame: CGRect(x: 0, y: 0, width: frame.size.width, height: frame.size.height))
         headerView.addSubview(button)

         return headerView
     }
     */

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

    func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let g = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didSelect(ingredient: g)
    }

    func tableView(_ tableView: UITableView, didDeselectRowAt indexPath: IndexPath) {
        guard let g = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didDeselect(ingredient: g)
    }

    func tableView(_ tableView: UITableView, viewForHeaderInSection section: Int) -> UIView? {
        let id = snapshot().sectionIdentifiers[section]
        let v = TableHeaderView.dequeue(from: tableView, forSection: id)
        v.textLabel?.text = viewModel.titleForHeader(inSection: id)
        v.coordinator = coordinator
        return v
    }
}
