import UIKit
import KitchenCommon
import SwiftUI

class MultiSearchViewController: UITableViewController {

    let store: Store!
    private var coordinator: Coordinator!

    lazy var selectionView: UIView = {
        let v = UIView()
        v.backgroundColor = .systemPurple
        return v
    }()

    init(store: Store) {
        self.store = store
        self.coordinator = Coordinator(store: store)

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        coordinator.manage(tableView: tableView)
        coordinator.parent = self

        let searchController = UISearchController()
        searchController.searchResultsUpdater = coordinator
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        searchController.obscuresBackgroundDuringPresentation = false
        navigationItem.searchController = searchController

        navigationItem.titleView = selectionView
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        selectionView.frame = CGRect(origin: .zero, size: .greatestFiniteSize)
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)

        // sizeToFit fixed the desire to have large title appear immediately
        // https://stackoverflow.com/a/59318201
        navigationController?.navigationBar.sizeToFit()
    }
}
