import UIKit
import KitchenCommon
import SwiftUI

class MultiSearchViewController: UITableViewController {

    static let placeholder = "Veggies, Fruits, Spices, and More"
    let featureEnabledScopes = false
    let featureEnabledHeader = false
    var searchController: UISearchController!
    let store: Store!
    var dataSource: TableDataSource!
    let coordinator: Coordinator!

    @ObservedObject var query = HomeSearchResultsView.Query()

    init(store: Store) {
        self.store = store
        self.coordinator = Coordinator(store: store)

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

        dataSource = TableDataSource(tableView: tableView) {
            tableView, _, ingredient in

            let ident = "UITableViewCell" // TODO: extract
            let cell = tableView.dequeueReusableCell(
                    withIdentifier: ident) ?? UITableViewCell()

            cell.textLabel?.text = ingredient.titleNormalized
            return cell
        }
        dataSource.viewModel = InitialModel(store: store)

        // NB(btc): async because of warning in logs when performed synchronously in this location:
        // "UITableView was told to layout its visible cells and other contents without being in the view hierarchy"
        DispatchQueue.main.async { [weak self] in
            self?.dataSource.applyInitialSnapshot()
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

// TODO: configure search without overlay for initial view
extension MultiSearchViewController: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        // TODO handle changes to results by reading from text
        // and updating the results
        query.text = searchController.searchBar.text ?? ""
    }
}

extension MultiSearchViewController: UISearchBarDelegate {
    func searchBar(_ searchBar: UISearchBar, selectedScopeButtonIndexDidChange selectedScope: Int) {
        guard featureEnabledScopes else {
            return
        }
        _ = searchBar.scopeButtonTitles![selectedScope]
    }
}

extension MultiSearchViewController { // actions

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
