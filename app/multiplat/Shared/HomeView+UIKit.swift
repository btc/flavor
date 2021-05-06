//
//  HomeView+UIKit.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/6/21.
//

import SwiftUI
import KitchenCommon

// TODO use UIHostingController for HomeSearchResultsView
// TODO navigationController?.pushViewController(vc, animated: true)
// TODO context for datasources etc
// TODO environment for SwiftUI for color scheme etc
// TODO transaction for animation in SwiftUI

struct HomeView_UIKit: View {

    // the main data store
    @EnvironmentObject var store: Store

    var body: some View {
        Container()
            .edgesIgnoringSafeArea(.all)
    }

    struct Container: UIViewControllerRepresentable {

        typealias UIViewControllerType = UIViewController

        func makeUIViewController(context: Context) ->  UIViewController {
            let nc = UINavigationController(rootViewController: HomeViewController())

            // prefersLargeTitles enables the big title text above search bar
            nc.navigationBar.prefersLargeTitles = true

            return nc
        }

        func updateUIViewController(_ uiViewController:  UIViewController, context: Context) {
            // TODO anything needed here?
        }
    }
}

struct HomeView_UIKit_Previews: PreviewProvider {
    static var previews: some View {
        HomeView_UIKit()
            .environmentObject(try! Store())
    }
}


class HomeViewController: UITableViewController {

    static let placeholder = "Veggies, Fruits, Spices, and More"
    let featureEnabledScopes = false
    var searchController: UISearchController!

    @ObservedObject var query = HomeSearchResultsView.Query()

    override func viewDidLoad() {
        super.viewDidLoad()

        // TODO what's the effect of pres ctx?
        // NB: value is changed to true by UINavController. when?
        definesPresentationContext = true

        title = "Search"

        setupTableView()
        setupSearchController()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
    }

    private func setupTableView() {

        // removes empty row separators
        // see: https://www.hackingwithswift.com/example-code/uikit/how-to-stop-empty-row-separators-appearing-in-uitableview
        tableView.tableFooterView = UIView()

        // TODO show "My" section
        // TODO My Pantry
        // TODO My Collections
        // TODO show categories label header "Featured"
        // TODO show categories section of table view

        // TODO show ingredients label header "All Ingredients"
        // TODO show ingredients listing section of table view
    }

    private func setupSearchController() {

        let swiftUI = HomeSearchResultsView(query: query)
        let resultsController = UIHostingController(rootView: swiftUI)

        searchController = UISearchController(
            searchResultsController: resultsController)
        searchController.searchResultsUpdater = self
        searchController.obscuresBackgroundDuringPresentation = true
        searchController.searchBar.placeholder = Self.placeholder

        navigationItem.searchController = searchController
        searchController.searchBar.delegate = self

        if featureEnabledScopes {
            setupScopes()
        }
    }

    private func setupScopes() {
        searchController.searchBar
            .scopeButtonTitles = ["Ingredients", "Recipes"]
    }
}

extension HomeViewController: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        // TODO handle changes to results by reading from text
        // and updating the results
        query.text = searchController.searchBar.text ?? ""
    }
}

extension HomeViewController: UISearchBarDelegate {
    func searchBar(_ searchBar: UISearchBar, selectedScopeButtonIndexDidChange selectedScope: Int) {
        guard featureEnabledScopes else {
            return
        }
        _ = searchBar.scopeButtonTitles![selectedScope]
    }
}
