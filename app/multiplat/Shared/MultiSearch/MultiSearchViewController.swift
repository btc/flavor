import UIKit
import KitchenCommon
import SwiftUI
import SafariServices

/*
 TODO

 pull to see additional info:
    self.tableView.tableHeaderView = header;
    self.tableView.contentOffset = CGPointMake(0, CGRectGetHeight(header.frame.height));

 for demos:
    https://github.com/KaneCheshire/ShowTime
 */

class MultiSearchViewController: UIViewController {
    
    @ObservedObject private var query = HomeSearchResultsView.Query()

    private var coordinator: Coordinator

    private var contentView: UITableView = {
        let v = UITableView(frame: .null, style: Config.Multi.tableStyle)
        return v
    }()

    private lazy var inventoryButton: UIButton = {
        let image = UIImage(systemName: Config.inventorySymbol)!
        let v = UIButton(primaryAction: UIAction(title: "", image: image) {
            [weak self] _ in
            self?.inventoryButtonTapped()
        })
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

    // MARK: - SUPER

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

        let resultsController = UIHostingController(rootView: swiftUI)
        let searchController = UISearchController(searchResultsController: resultsController)
        searchController.searchResultsUpdater = self
        searchController.searchBar.showsCancelButton = false
        searchController.searchBar.placeholder = "Veggies, Fruits, Spices, and More"
        searchController.obscuresBackgroundDuringPresentation = true
        searchController.definesPresentationContext = true // why?
        navigationItem.searchController = searchController
        navigationItem.hidesSearchBarWhenScrolling = false
        navigationItem.largeTitleDisplayMode = .always
        navigationItem.rightBarButtonItem = inventoryBarButtonItem()
        navigationController?.navigationBar.prefersLargeTitles = true

        coordinator.manage(view: contentView)
        coordinator.observer = self
    }
    
    override func viewDidLayoutSubviews() {
        contentView.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }

    // MARK: - GENERAL

    private func pushViewController(_ vc: UIViewController, withBackButtonTitle t: String? = nil) {
        navigationItem.backButtonTitle = t ?? "Search"
        navigationController?.pushViewController(vc, animated: true)
    }

    // MARK: - INVENTORY

    private func inventoryBarButtonItem() -> UIBarButtonItem {
        return UIBarButtonItem(customView: inventoryButton)
    }

    @objc private func inventoryButtonTapped() {
        pushViewController(makeInventoryVC())
    }
    
    private func makeInventoryVC() -> UIViewController {
        return InventoryViewController()
    }

    private func animateInventoryButton() {
        UIView.transition(with: inventoryButton, duration: 0.2, options: .transitionFlipFromLeft, animations: nil) { _ in
            UIView.transition(with: self.inventoryButton, duration: 0.1, options: .transitionFlipFromLeft, animations: nil) { _ in
                UIView.transition(with: self.inventoryButton, duration: 0.3, options: .transitionFlipFromLeft, animations: nil) { _ in
                }
            }
        }
    }
}

// MARK: - EXTENSIONS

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

    func itemAddedToInventory() {
        animateInventoryButton()
    }

    func showRecipes() {
        let swiftUI = RecipeList(ingredients: coordinator.selection.gids)
            .onRecipeSelected {
                let r = RecipeIndex.recipe($0)
                self.recipeSelected(r: r)
            }
        let vc = UIHostingController(rootView: swiftUI)
        pushViewController(vc, withBackButtonTitle: title)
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
