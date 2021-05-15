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

        coordinator.manage(tableView: tableView)
        coordinator.parent = self

        // TODO show scopes in many mode

        let searchController = UISearchController()
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        searchController.obscuresBackgroundDuringPresentation = false
        navigationItem.searchController = searchController

    }

    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)

        // sizeToFit fixed the desire to have large title appear immediately
        // https://stackoverflow.com/a/59318201
        navigationController?.navigationBar.sizeToFit()
    }
}
