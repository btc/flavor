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
// TODO composing views https://www.hackingwithswift.com/articles/89/how-to-move-view-code-out-of-your-view-controllers
// see search scope scroll tweaking: https://github.com/powerje/SearchController
// TODO user can swipe right toggle in inventory

struct HomeView: View {
    var body: some View {
        Container()
            .edgesIgnoringSafeArea(.all)
            .background(.white)

    }
}

fileprivate struct Container: UIViewControllerRepresentable {

    typealias UIViewControllerType = UIViewController

    private func makeNav() -> UINavigationController {
        UINavigationController(rootViewController: HomeViewController())
    }

    func makeUIViewController(context: Context) ->  UIViewController {
        makeNav()
    }

    func updateUIViewController(_ uiViewController:  UIViewController, context: Context) {
        // TODO anything needed here?
    }
}


struct HomeView_UIKit_Previews: PreviewProvider {
    static var previews: some View {
        HomeView()
            .environmentObject(try! Store())
    }
}


class HomeViewController: UITableViewController {

    static let placeholder = "Veggies, Fruits, Spices, and More"
    let featureEnabledScopes = false
    var searchController: UISearchController!

    @ObservedObject var query = HomeSearchResultsView.Query()

    // TODO should I use loadView to load a scroll view? but then can I nest a
    //
    override func viewDidLoad() {
        super.viewDidLoad()

        // TODO what's the effect of pres ctx?
        // NB: value is changed to true by UINavController. when?
        definesPresentationContext = true

        title = "Search"

        setupTableView()
        setupSearchController()
        style(tableViewController: self)
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)

        // sizeToFit fixed the desire to have large title appear immediately
        // https://stackoverflow.com/a/59318201
        navigationController?.navigationBar.sizeToFit()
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

        // TODO how to ...
        // UIHostingController Binding


        // TODO connect the search query
        let swiftUI = HomeSearchResultsView(query: query)
        let resultsController = UIHostingController(rootView: swiftUI)

        searchController = UISearchController(
            searchResultsController: resultsController)
        searchController.searchResultsUpdater = self

        // TODO change to true for our use case.
        searchController.obscuresBackgroundDuringPresentation = true

        searchController.searchBar.placeholder = Self.placeholder


        // TODO handle delegate methods
        searchController.searchBar.delegate = self

        setupNavigationFor(searchController: searchController)

        if featureEnabledScopes {
            setupScopesFor(searchController: searchController)
        }

        style(searchController: searchController)
    }

    private func setupNavigationFor(searchController c: UISearchController) {
        navigationItem.searchController = c
        navigationItem.hidesSearchBarWhenScrolling = false
        navigationItem.largeTitleDisplayMode = .always

        // prefersLargeTitles enables the big title text above search bar
        navigationController?.navigationBar.prefersLargeTitles = true

        if let nc = navigationController {
            style(navigationController: nc)
        }
    }

    private func setupScopesFor(searchController c: UISearchController) {
        c.searchBar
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

extension HomeViewController {
    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        let alphas = "abcdefghijklmnopqrstuvwxyz"
        let i = alphas.index(alphas.startIndex, offsetBy: section)
        let ch = alphas[i]
        return ch.uppercased() // TODO "is for Awareness"
    }

    override func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }

    override func numberOfSections(in tableView: UITableView) -> Int {
        26
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        10
    }

    override func tableView(_ tableView: UITableView,
                            cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let c = UITableViewCell()
        c.textLabel?.text = "lorem ipsum"
        style(tableViewCell: c)
        return c
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        let vc = UIHostingController(rootView: IngredientView())
        navigationController?.pushViewController(vc, animated: true)
    }
}
