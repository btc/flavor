
import UIKit
import KitchenCommon
import WebKit
import Combine
import os

class BrowseViewController: UIViewController, AutocompleteDelegate {
    
    private var search: UISearchController?

    private let results = AutocompleteViewController(style: .plain)

    private let webview = WKWebView(frame: .zero, configuration: WKWebViewConfiguration())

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
        loadIngredientHtml(ingredient)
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

fileprivate protocol AutocompleteDelegate {
    func didSelectIngredient(_ ingredient: Ingredient)
}

fileprivate class AutocompleteViewController: UITableViewController {

    let cellIdentifier = "cell"

    var ingredients = [Ingredient]() {
        didSet {
            tableView.reloadData()
        }
    }

    var delegate: AutocompleteDelegate?

    override init(style: UITableView.Style) {
        super.init(style: style)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .gray
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        return ingredients.count
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        var cell = tableView.dequeueReusableCell(withIdentifier: cellIdentifier)
        if cell == nil {
            cell = UITableViewCell(style: .default, reuseIdentifier: cellIdentifier)
        }
        cell?.textLabel?.text = ingredients[indexPath.row].titleOriginal
        return cell!
    }

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let g = ingredients[indexPath.row]
        delegate?.didSelectIngredient(g)
    }
}
