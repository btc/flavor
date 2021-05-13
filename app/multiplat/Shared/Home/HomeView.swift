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


fileprivate class HomeViewController: UITableViewController {

    fileprivate let viewModel: ViewModel
    static let placeholder = "Veggies, Fruits, Spices, and More"
    let featureEnabledScopes = false
    let featureEnabledHeader = false
    var searchController: UISearchController!
    let store: Store!

    @ObservedObject var query = HomeSearchResultsView.Query()

    init(store: Store) {
        self.store = store
        self.viewModel = ViewModel(store: store)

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

        if featureEnabledHeader {
            // https://www.reddit.com/r/iOSProgramming/comments/ddzzpz/pin_one_section_header_only_to_top_uitableview/
            let swiftHeader = HomeTableHeaderView()
            let header = UIHostingController(rootView: swiftHeader)
            header.view.frame = .init(x: 0, y: 0, width: 0, height: 400)
            addChild(header)
            tableView.tableHeaderView = header.view
        }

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

    // TODO is [weak self] correct?
    
    func actionAddToPantry(_ indexPath: IndexPath) -> UIContextualAction {
        let a = UIContextualAction(style: .normal, title: "Add To Pantry") { [weak self] (_, _, h) in
            let alert = UIAlertController(title: "Hmm...", message: "Is it obvious this action adds the ingredient to the pantry?", preferredStyle: .alert)
            let alertAction = UIAlertAction(title: "Yes", style: .default) { _ in
                // TODO
            }
            alert.addAction(alertAction)
            self?.present(alert, animated: true)
            h(true)
        }
        a.image = UIImage(systemName: "pin.fill", compatibleWith: .current)
        a.backgroundColor = .systemYellow
        return a
    }

    func actionExploreCombinations(_ indexPath: IndexPath) -> UIContextualAction {
        let a = UIContextualAction(style: .normal, title: "Explore Combinations") { [weak self] (_, _, h) in
            let alert = UIAlertController(title: "Hmm...", message: "Is it obvious this leads to combination search?", preferredStyle: .alert)
            let alertAction = UIAlertAction(title: "Yes", style: .default) { _ in
                // TODO
            }
            alert.addAction(alertAction)
            self?.present(alert, animated: true)
            h(true)
        }
        a.image = UIImage(systemName: "map", compatibleWith: .current)
        a.backgroundColor = .systemPurple
        return a
    }
}

extension HomeViewController {
    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        viewModel.titleForHeader(inSection: section)
    }

    override func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }

    override func numberOfSections(in tableView: UITableView) -> Int {
        viewModel.numberOfSections
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        viewModel.numberOfRows(inSection: section)
    }

    override func tableView(_ tableView: UITableView,
                            cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let c = UITableViewCell()
        guard let g = viewModel.ingredient(forIndexPath: indexPath) else {
            c.textLabel?.text = "ERRRR!"
            return c
        }
        c.textLabel?.text = g.titleNormalized.uppercased()
        style(tableViewCell: c)
        return c
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        guard let g = viewModel.ingredient(forIndexPath: indexPath) else {
            // TODO emit error
            return
        }
        let swiftUI = IngredientView(ingredient: g)
        let vc = UIHostingController(rootView: swiftUI)
        navigationController?.pushViewController(vc, animated: true)
    }

    override func sectionIndexTitles(for tableView: UITableView) -> [String]? {
        viewModel.sectionIndexTitles
    }

    // UISwipeActionsConfiguration
    // https://developer.apple.com/documentation/uikit/uiswipeactionsconfiguration

    override func tableView(_ tableView: UITableView, leadingSwipeActionsConfigurationForRowAt indexPath: IndexPath) -> UISwipeActionsConfiguration? {
        let config = UISwipeActionsConfiguration(actions: [actionAddToPantry(indexPath)])
        config.performsFirstActionWithFullSwipe = true
        return config
    }

    override func tableView(_ tableView: UITableView, trailingSwipeActionsConfigurationForRowAt indexPath: IndexPath) -> UISwipeActionsConfiguration? {
        let config = UISwipeActionsConfiguration(actions: [actionExploreCombinations(indexPath)])
        config.performsFirstActionWithFullSwipe = true
        return config
    }
}

fileprivate struct ViewModel {
    let alphas: String
    let ingredients: [String: [Ingredient]]

    init(store: Store) {

        let gs = Self.loadIngredientData(store)

        self.alphas = "abcdefghijklmnopqrstuvwxyz"
            .map { $0.lowercased() }
            .filter { gs[$0] != nil }
            .joined()

        self.ingredients = gs
    }

    private static func loadIngredientData(_ store: Store) -> [String: [Ingredient]] {
        Dictionary(grouping: store.ingredients) {
            $0.titleNormalized.first!.lowercased()
        }
        .mapValues { gs in
            gs.sorted { (a, b) in a.titleOriginal < b.titleOriginal }
        }
    }

    var numberOfSections: Int {
        alphas.count
    }

    var sectionIndexTitles: [String] {
        alphas.map { $0.uppercased() }
    }

    func alpha(forSection n: Int) -> String {
        let i = alphas.index(alphas.startIndex, offsetBy: n)
        return alphas[i].lowercased()
    }

    func ingredients(forSection n: Int) -> [Ingredient]? {
        ingredients[alpha(forSection: n)]
    }

    func ingredient(forIndexPath path: IndexPath) -> Ingredient? {
        return ingredients(forSection: path.section)?[path.row]
    }

    func numberOfRows(inSection s: Int) -> Int {
        ingredients(forSection: s)?.count ?? 0
    }

    func titleForHeader(inSection s: Int) -> String {
        // TODO "is for Awareness"
        alpha(forSection: s).uppercased()
    }
}
