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

    @EnvironmentObject private var store: Store

    typealias UIViewControllerType = UIViewController

    private func makeNav() -> UINavigationController {
        UINavigationController(rootViewController: HomeViewController(store: store))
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

    // TODO extract/encapsulate alpha logic

    let alphas = "abcdefghijklmnopqrstuvwxyz"
    static let placeholder = "Veggies, Fruits, Spices, and More"
    let featureEnabledScopes = false
    var searchController: UISearchController!
    let store: Store!
    let ingredients: [String: [Ingredient]]

    private static func loadIngredientData(_ store: Store) -> [String: [Ingredient]] {
        Dictionary(grouping: store.ingredients) {
            $0.titleNormalized.first!.lowercased()
        }
        .mapValues { gs in
            gs.sorted { (a, b) in a.titleOriginal < b.titleOriginal }
        }
    }

    @ObservedObject var query = HomeSearchResultsView.Query()

    init(store: Store) {
        self.store = store
        self.ingredients = Self.loadIngredientData(store)
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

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

    fileprivate func alpha(forSection n: Int) -> String {
        let i = alphas.index(alphas.startIndex, offsetBy: n)
        return alphas[i].lowercased()
    }

    fileprivate func ingredients(forSection n: Int) -> [Ingredient]? {
        ingredients[alpha(forSection: n)]
    }

    fileprivate func ingredient(forIndexPath path: IndexPath) -> Ingredient? {
        return ingredients(forSection: path.section)?[path.row]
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
        // TODO "is for Awareness"
        return alpha(forSection: section).uppercased()
    }

    override func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }

    override func numberOfSections(in tableView: UITableView) -> Int {
        alphas.count
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        ingredients(forSection: section)?.count ?? 0
    }

    override func tableView(_ tableView: UITableView,
                            cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let c = UITableViewCell()
        guard let g = ingredients(forSection: indexPath.section)?[indexPath.row] else {
            c.textLabel?.text = "ERRRR!"
            return c
        }
        c.textLabel?.text = g.titleNormalized.uppercased()
        style(tableViewCell: c)
        return c
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        guard let g = ingredient(forIndexPath: indexPath) else {
            // TODO emit error
            return
        }
        let swiftUI = IngredientView(ingredient: g)
        let vc = UIHostingController(rootView: swiftUI)
        navigationController?.pushViewController(vc, animated: true)
    }

    override func sectionIndexTitles(for tableView: UITableView) -> [String]? {
        alphas.map { $0.uppercased() }
    }
}
