import UIKit
import KitchenCommon
import SwiftUI
import SafariServices

struct Config {
    static let secondaryTextColor: Color = .secondaryLabel
    static let secondaryTextUIColor: UIColor = .secondaryLabel
    struct Multi {
        static let selectionRowColor: UIColor = .systemGray6
        static let tableStyle: UITableView.Style = .plain
        static let actionHeaderHeight: CGFloat = 40
        static let standardHeaderHeight: CGFloat = 40
        static let numRecipesOnHome = 2
    }
    static let numRecipesInRecipeList = 100
    static let recipeImageMaxWidth: CGFloat = 80
    static let recipeImageMaxHeight: CGFloat = 50
    static var recipeImageMaxSize: CGSize {
        CGSize(width: recipeImageMaxWidth, height: recipeImageMaxHeight)
    }
}

class MultiSearchViewController: UIViewController {
    
    @ObservedObject private var query = HomeSearchResultsView.Query()

    private var coordinator: Coordinator

    private var contentView: UITableView = {
        let v = UITableView(frame: .null, style: Config.Multi.tableStyle)
        return v
    }()
    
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

        
        view.addSubview(contentView)
        
        let swiftUI = HomeSearchResultsView(query: query)
            .onIngredientSelected { [weak self] g in
                guard let this = self else {
                    fatalError("y u no self!")
                }
                this.coordinator.didSelect(item: .ingredient(g))
                guard let searchController = this.navigationItem.searchController else {
                    fatalError("y u no search controller!")
                }
                searchController.searchBar.text = nil
            }

        // TODO show scopes in many mode

        let resultsController = UIHostingController(rootView: swiftUI)
        let searchController = UISearchController(searchResultsController: resultsController)
        searchController.searchResultsUpdater = self
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        searchController.obscuresBackgroundDuringPresentation = true
        searchController.definesPresentationContext = true // why?
        navigationItem.searchController = searchController
        navigationItem.hidesSearchBarWhenScrolling = false
        navigationItem.largeTitleDisplayMode = .always
        navigationController?.navigationBar.prefersLargeTitles = true

        coordinator.manage(view: contentView)
        coordinator.observer = self
    }
    
    override func viewDidLayoutSubviews() {
        contentView.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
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

    func showRecipes() {
        let swiftUI = RecipeList(ingredients: coordinator.selection.gids)
            .onRecipeSelected {
                let r = RecipeIndex.recipe($0)
                self.recipeSelected(r: r)
            }
        let vc = UIHostingController(rootView: swiftUI)
        navigationController?.pushViewController(vc, animated: true)
    }

    func recipeSelected(r: Recipe) {
        if let url = r.url {
            let config = SFSafariViewController.Configuration()
            config.barCollapsingEnabled = true
            let vc = SFSafariViewController(url: url, configuration: config)
            present(vc, animated: true) {
                if let indexPath = self.coordinator.dataSource?.indexPath(for: .recipe(r)) {
                    self.contentView.deselectRow(at: indexPath, animated: true)
                }
            }
        }
    }
}
