import UIKit
import KitchenCommon
import SwiftUI
import SafariServices
import SwipyCell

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

    private lazy var shareButton: UIButton = {
        let image = UIImage(systemName: "square.and.arrow.up")
        let v = UIButton(primaryAction: UIAction(title: "", image: image) {
            [weak self] _ in
            self?.sharePairings()
        })
        return v
    }()

    private lazy var saveButton: UIButton = {
        let image = UIImage(systemName: Config.collectionsSymbol)
        let v = UIButton(primaryAction: UIAction(title: "", image: image) {
            [weak self] _ in
            self?.saveSelection()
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
        navigationItem.leftBarButtonItems = [
            UIBarButtonItem(customView: shareButton)
        ]
        navigationItem.rightBarButtonItems = [
            UIBarButtonItem(customView: saveButton)
        ]
        navigationController?.navigationBar.prefersLargeTitles = true

        coordinator.manage(view: contentView)
        coordinator.observer = self
    }
    
    override func viewDidLayoutSubviews() {
        contentView.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }

    // MARK: - INVENTORY

    private func inventoryButtonTapped() {
        pushViewController(makeInventoryVC())
    }
    
    private func makeInventoryVC() -> UIViewController {
        return InventoryViewController(store: coordinator.store)
    }
}

// MARK: - EXTENSIONS

extension MultiSearchViewController: UISearchResultsUpdating {
    func updateSearchResults(for searchController: UISearchController) {
        query.text = searchController.searchBar.text ?? ""
    }
}

extension MultiSearchViewController {

    func sharePairings() {

        var text = ""

        let gids = coordinator.selection.gids
        let selection = MatrixStore.ingredients(gids)
            .map { $0.titleNormalized }
            .joined(separator: "\n")

        if gids.count == 1 {
            text.append("1 FLAVOR\n")
        } else {
            text.append("\(gids.count) FLAVOR$\n")
        }
        text.append("\n")
        text.append(selection)
        text.append("\n")

        let pairingsResult = MatrixStore.pairings(coordinator.selection)

        if let pairings = pairingsResult.ranks.first {


            text.append("\n")

            if pairings.isPerfect {
                if pairings.ids.count == 1 {
                    text.append("1 PERFECT PAIRING\n")
                } else {
                    text.append("\(pairings.ids.count) PERFECT PAIRINGS\n")
                }
            } else {
                let k = pairings.matched
                let n = pairings.queryCount
                text.append("PAIRS WITH \(k) of \(n)\n")
            }

            text.append("\n")

            let pairingsText = MatrixStore.ingredients(pairings.ids)
                .map { $0.titleNormalized }
                .joined(separator: "\n")

            text.append(pairingsText)
        }

        let items = [text]
        let vc = UIActivityViewController(activityItems: items, applicationActivities: nil)
        present(vc, animated: true)
    }
}

extension MultiSearchViewController: CoordinatorObserver {
    func saveSelection() {
        let ids = coordinator.selection.gids
        coordinator.store.collections.savePairing(ids) { success in
            if success {
                self.toast("Saved Pairing")
            } else {
                self.toast("Error Saving the Pairing")
            }
        }
        // TODO animate
    }

    func changeTabBar(hidden: Bool) {
        changeTabBarAnish(hidden: hidden)
    }

    func shareRecipe(_ r: Recipe) {
        guard let url = r.url else {
            return
        }
        let items = [url]
        let vc = UIActivityViewController(activityItems: items, applicationActivities: nil)
        present(vc, animated: true)
    }

    func shareSelection() {
        let gids = coordinator.selection.gids
        let text = MatrixStore.ingredients(gids)
            .map { $0.titleNormalized }
            .joined(separator: "\n")
        let items = [text]
        let vc = UIActivityViewController(activityItems: items, applicationActivities: nil)
        present(vc, animated: true)
    }

    func coordinatorChanged() {
        // TODO use combine for this?
        title = coordinator.navigationTitle
        shareButton.isHidden = coordinator.selection.isEmpty
    }

    func inventoryChanged() {
        // TODO animate something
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

class Coordinator: SwipyCellDelegate {

    // MARK: - Types

    enum Mode {
        case initial
        case many
    }

    // MARK: - Props

    var navigationTitle: String { strategy.navigationTitle }

    var mode: Mode { selection.isEmpty ? .initial : .many }

    private(set) var images: [Recipe: UIImage] = [:] // TODO impl

    let store: Store

    private var initial: InitialModel

    private var many: ManyModel

    var dataSource: TableDataSource?

    weak var observer: CoordinatorObserver?

    private var animatingDifferences: Bool { mode == .many }

    private let selectionFeedback: UISelectionFeedbackGenerator = UISelectionFeedbackGenerator()

    private let notificationFeedback: UINotificationFeedbackGenerator = UINotificationFeedbackGenerator()

    private(set) var selection: MatrixStore.Selection { // TODO expose?
        didSet {
            selectionFeedback.selectionChanged()
            self.update() // TODO async?
        }
    }

    var strategy: SnapshotStrategy {
        if selection.isEmpty {
            return initial
        }
        return many
    }

    var selectedIngredients: [Ingredient] {
        selection.gids.map { gid in
            MatrixStore.ingredient(withGID: gid)
        }
    }

    private var didRecognizeIngredientSwipe = false

    // MARK: - Init

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel(store: store)
        self.selection = MatrixStore.Selection()
        selectionFeedback.prepare()
    }

    // MARK: - DataSource

    func changeTabBar(hidden: Bool) {
        observer?.changeTabBar(hidden: hidden)
    }

    func clearSelection() {
        selection.clear()
    }

    func shareSelection() {
        observer?.shareSelection()
    }

    func saveSelection() {
        observer?.saveSelection()
    }

    func shareRecipe(_ recipe: Recipe) {
        observer?.shareRecipe(recipe)
    }

    func didSelect(item: TableItem) {
        switch item {
        case let .ingredient(g):
            selection.insert(g.id)
        case let .recipe(r):
            observer?.recipeSelected(r: r)
        }
    }

    func didDeselect(item: TableItem) {
        switch item {
        case let .ingredient(g):
            selection.remove(g.id)
        case .recipe:
            print("shouldn't be able to deselect")
        }
    }

    // MARK: - Inventory

    func toggleInventory(_ g: Ingredient) {
        DispatchQueue.main.async {
            guard self.store.inventory.toggle(ingredient: g.id) else {
                self.notificationFeedback.notificationOccurred(.error)
                return
            }
            self.didUpdateInventory(ingredients: [g.id])
        }
    }

    func addSelectionToInventory() {
        DispatchQueue.main.async {
            for s in self.selection.gids {
                _ = self.store.inventory.add(ingredient: s)
            }
            self.didUpdateInventory(ingredients: self.selection.gids)
        }
    }

    private func didUpdateInventory(ingredients: [GID]) {
        let items: [TableItem] = MatrixStore.ingredients(ingredients)
            .map { .ingredient($0) }
        self.notificationFeedback.notificationOccurred(.success)
        self.dataSource?.setNeedsConfiguration(items: items)
        self.observer?.inventoryChanged()
    }

    // MARK: - manage

    func manage(view: UITableView) {
        dataSource = TableDataSource.manage(tableView: view, coordinator: self)
        update()
    }

    // MARK: - Snapshotting

    private func update() {
        DispatchQueue.main.async {
            self.strategy.update(selection: self.selection)
            let snapshot = self.strategy.snapshot()
            self.dataSource?.apply(snapshot,
                                   animatingDifferences: self.animatingDifferences) {
                if snapshot.sectionIdentifiers.contains(.recipes) {
                    let items = snapshot.itemIdentifiers(inSection: .recipes)
                    self.dataSource?.setNeedsConfiguration(items: items)
                }
            }
            self.observer?.coordinatorChanged()
        }
    }

    // MARK: - Fetch

    func prefetchItemsAt(indexPaths: [IndexPath]) {
        guard let dataSource = dataSource else { return }
        indexPaths
            .map(dataSource.itemIdentifier)
            .compactMap({$0})
            .forEach({
                guard case let .recipe(r) = $0 else {
                    return
                }
                fetch(recipe: r)
            })
    }

    func fetch(recipe r: Recipe, reload: Bool = false, completion: (() -> Void)? = nil) {
        guard let url = r.image else {
            return
        }
        if url.absoluteString.hasSuffix(".png?1") {
            return
        }
        let task = URLSession.shared.dataTask(with: url) { (data, _, _) in
            guard let data = data else {
                return
            }
            guard let image = UIImage(data: data) else {
                return
            }
            DispatchQueue.main.async {
                self.images[r] = image
                completion?()
            }
        }
        task.resume()
    }

    func showRecipes() {
        observer?.showRecipes()
    }

    // MARK: - Cells

    func cell(for item: TableItem, in tableView: UITableView) -> UITableViewCell {

        let cell = tableView.dequeueReusableCell(
            withIdentifier: TableItemCell.reuseIdentifier) as? TableItemCell ?? {
                let c = TableItemCell(coordinator: self)
                return c
            }()

        cell.item = item

        return cell
    }

    // MARK: - Swipes

    func swipyCell(_ cell: SwipyCell, didSwipeWithPercentage percentage: CGFloat, currentState state: SwipyCellState, triggerActivated activated: Bool) {

        if !activated || didRecognizeIngredientSwipe {
            return
        }
        didRecognizeIngredientSwipe = true

        guard let cell = cell as? TableItemCell else {
            return
        }
        guard case let .ingredient(g) = cell.item else {
            return
        }
        self.toggleInventory(g)
    }

    func swipyCellDidStartSwiping(_ cell: SwipyCell) {
        notificationFeedback.prepare()
    }

    func swipyCellDidFinishSwiping(_ cell: SwipyCell, atState state: SwipyCellState, triggerActivated activated: Bool) {
        didRecognizeIngredientSwipe = false
    }
}
