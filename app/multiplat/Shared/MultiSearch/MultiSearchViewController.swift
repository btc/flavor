import UIKit
import KitchenCommon
import SwiftUI

class MultiSearchViewController: UITableViewController {

    @ObservedObject private var query = HomeSearchResultsView.Query()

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

        let swiftUI = HomeSearchResultsView(query: query)
            .onIngredientSelected { [weak self] g in
                guard let this = self else {
                    fatalError("y u no self!")
                }
                this.coordinator.didSelect(item: .ingredient(g))
                guard let searchController = this.navigationItem.searchController else {
                    fatalError("y u no search controller!")
                }
                searchController.dismiss(animated: true)
                searchController.searchBar.text = nil
            }

        let resultsController = UIHostingController(rootView: swiftUI)
        // TODO show scopes in many mode


        let searchController = UISearchController(searchResultsController: resultsController)
        searchController.searchResultsUpdater = self
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        navigationItem.searchController = searchController
        searchController.obscuresBackgroundDuringPresentation = true
        searchController.definesPresentationContext = true // why?

        navigationItem.hidesSearchBarWhenScrolling = false
        navigationItem.largeTitleDisplayMode = .always
        navigationController?.navigationBar.prefersLargeTitles = true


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
        query.text = searchController.searchBar.text ?? ""
    }
}


extension MultiSearchViewController: CoordinatorObserver {
    func coordinatorChanged() {
        // TODO use combine for this?
        title = coordinator.navigationTitle
    }
}
