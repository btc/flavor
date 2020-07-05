
import UIKit
import os

class SearchViewController: UIViewController {
    let search: UISearchController = {
        let x = UISearchController(searchResultsController: nil)
        x.searchBar.placeholder = "Search Ingredients"
        x.searchBar.autocapitalizationType = .none
        x.searchBar.autocorrectionType = .no
        return x
    }()

    override func viewDidLoad() {
        super.viewDidLoad()
        search.searchResultsUpdater = self
        navigationItem.title = "Search"
        navigationItem.searchController = search
        view.backgroundColor = .white
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
    }
}

extension SearchViewController: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        os_log("updateSearchResults")
    }
}
