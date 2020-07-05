
import UIKit
import KitchenCommon
import Combine
import os

class BrowseViewController: UIViewController, IngredientTableViewControllerDelegate {
    
    private var search: UISearchController?

    private let results = IngredientTableViewController()

    private let webview = IngredientDetailView()

    var publisher: AnyPublisher<[Ingredient], Never>? {
        didSet {
            sub = publisher?
                .assign(to: \.ingredients, on: results)
        }
    }

    var sub: AnyCancellable? // TODO handle unsubscription

    override func viewDidLoad() {
        super.viewDidLoad()

        wireUpSearchComponents()

        navigationItem.title = "Browse Ingredients"

        view.backgroundColor = .white

        view.addSubview(webview)
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()

        webview.frame = view.bounds
    }

    func wireUpSearchComponents() {

        // NB: TODO FIXME the search queueing is super strange

        search = UISearchController(searchResultsController: results)
        search?.searchBar.placeholder = "search by name, e.g. \"kale\""
        search?.searchBar.autocapitalizationType = .none
        search?.searchBar.autocorrectionType = .default
        search?.automaticallyShowsSearchResultsController = true
        navigationItem.searchController = search
        navigationItem.hidesSearchBarWhenScrolling = false

        // NB: if this ends up being unbearable, then replace with main
        let searchOnBackgroundQueue = true
        let searchQueue = searchOnBackgroundQueue ?
            DispatchQueue.global(qos: .userInteractive)
            : DispatchQueue.main

        publisher = NotificationCenter.default
            .publisher(
                for: UITextField.textDidChangeNotification,
                object: search?.searchBar.searchTextField)
            .map(\.object)
            .map { ($0 as! UISearchTextField) }
            .map { $0.text }
            .compactMap({ $0 })
            .receive(on: searchQueue)
            .map { Datastore.search($0) }
            .receive(on: DispatchQueue.main)
            .merge(with: Just(Store.protos.ingredients))
            .eraseToAnyPublisher()

        results.delegate = self
    }

    func didSelectIngredient(_ ingredient: Ingredient) {
        search?.dismiss(animated: true)
        search?.searchBar.searchTextField.text = ""
        webview.loadIngredientHtml(ingredient)
        Datastore.didSelect(ingredient: ingredient)
    }

    func loadIngredientHtml(_ ingredient: Ingredient) {
        // css will be injected to provide helpful formatting
        let cssFile = "<link rel=\"stylesheet\" type=\"text/css\" href=\"stylesheet.css\" />"
        let url = Bundle.main.resourceURL ?? nil // enables the webview to locate the cssFile
        let inlineCSS = "<style>body { font-size: 300%; }</style>"
        webview.loadHTMLString(
            "<html>\(cssFile)\(inlineCSS)\(ingredient.rawHtml)</html>",
            baseURL: url
        )
    }
}
