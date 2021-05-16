import UIKit
import KitchenCommon
import SwiftUI

class MultiSearchViewController: UITableViewController {

    // TODO subscribe and unsub from coordinator like Flux pattern from Allegro
    private var coordinator: Coordinator!

    init(store: Store) {
        self.coordinator = Coordinator(store: store)

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    // TODO subscribe to state changes
    @inline(__always)
    var mode: Coordinator.Mode {
        coordinator.mode
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        // TODO show scopes in many mode

        let searchController = UISearchController()
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        navigationItem.searchController = searchController
        searchController.obscuresBackgroundDuringPresentation = mode == .many
        searchController.searchResultsUpdater = self

        guard let nc = navigationController else {
            fatalError()
        }
        nc.navigationItem.searchController?.definesPresentationContext
            = mode == .many
        nc.navigationItem.searchController?.obscuresBackgroundDuringPresentation
            = mode == .many
        nc.navigationItem.hidesSearchBarWhenScrolling
            = false // mode == .many // TODO
        nc.navigationItem.largeTitleDisplayMode
            = mode == .initial ? .always : .always // TODO maybe revert
        // prefersLargeTitles enables the big title text above search bar
        nc.navigationBar.prefersLargeTitles
            = mode == .initial ? true : true

        coordinator.manage(tableView: tableView)
        coordinator.subscribe(self)
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)

        // sizeToFit fixed the desire to have large title appear immediately
        // https://stackoverflow.com/a/59318201
        navigationController?.navigationBar.sizeToFit()
    }
}


extension MultiSearchViewController: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        coordinator.updateSearchResults(with: searchController.searchBar.text)
    }
}


extension MultiSearchViewController: CoordinatorObserver {
    func coordinatorChanged() {
        title = coordinator.navigationTitle
    }
}
