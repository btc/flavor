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

    private lazy var shareBarItem: UIBarButtonItem = {
        UIBarButtonItem(image: UIImage(systemName: "square.and.arrow.up"), primaryAction: UIAction { [weak self] _ in
            self?.sharePairings()
        })
    }()

    private lazy var saveBarItem: UIBarButtonItem = {
        UIBarButtonItem(image: UIImage(systemName: Config.collectionsSymbol), primaryAction: UIAction { [weak self] _ in
            self?.saveSelection()
        })
    }()

    init(store: Store) {
        self.coordinator = Coordinator(store: store)

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    func select(ingredients gids: [GID]) {
        for gid in gids {
            coordinator.toggleSelection(gid)
        }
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
        contentView.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }

        setupNavigation()

        coordinator.manage(view: contentView)
        coordinator.observer = self
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        let ingredients = coordinator.selectedIngredients
        ChatContextStore.shared.activeContext = .search(selected: ingredients)
    }

    private func setupNavigation() {
        let swiftUI = HomeSearchResultsView(query: query)
            .onIngredientSelected { [weak self] g in
                guard let this = self else {
                    fatalError("y u no self!")
                }
                this.coordinator.didSelect(item: .ingredient(g))
                guard let searchController = this.navigationItem.searchController else {
                    fatalError("y u no search controller!")
                }
                searchController.dismiss(animated: true)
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
        let hasSelection = !coordinator.selection.isEmpty
        shareBarItem.isEnabled = hasSelection
        saveBarItem.isEnabled = hasSelection
        navigationItem.rightBarButtonItems = [
            saveBarItem,
            shareBarItem
        ]
        navigationController?.navigationBar.prefersLargeTitles = true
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
            text.append("\(gids.count) FLAVORS\n")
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
                self.toast("Pairing already saved")
            }
        }
        // TODO animate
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
        let hasSelection = !coordinator.selection.isEmpty
        shareBarItem.isEnabled = hasSelection
        saveBarItem.isEnabled = hasSelection
    }

    func inventoryChanged() {
        // TODO animate something
    }

    func showRecipes() {
        let swiftUI = RecipeList(ingredients: coordinator.selection.gids, store: coordinator.store)
            .onRecipeSelected {
                let r = RecipeIndex.recipe($0)
                self.recipeSelected(r: r)
            }
            .onSelectionToggled { gid in
                self.coordinator.toggleSelection(gid)
            }
        let vc = UIHostingController(rootView: swiftUI)
        pushViewController(vc, withBackButtonTitle: title)
    }

    func recipeSelected(r: Recipe) {
        let sheet = RecipePreviewSheet(
            recipe: r,
            store: coordinator.store,
            selection: Set(coordinator.selection.gids),
            onViewFullRecipe: { [weak self] in
                self?.dismiss(animated: true) {
                    guard let self = self, let url = r.url else { return }
                    let config = SFSafariViewController.Configuration()
                    config.barCollapsingEnabled = true
                    let vc = SFSafariViewController(url: url, configuration: config)
                    self.present(vc, animated: true)
                }
            },
            onToggleSelection: { [weak self] gid in
                self?.coordinator.toggleSelection(gid)
            }
        )
        let hostingVC = UIHostingController(rootView: sheet)
        if let sheetController = hostingVC.sheetPresentationController {
            let threeQuarter = UISheetPresentationController.Detent.custom { context in
                context.maximumDetentValue * 0.75
            }
            sheetController.detents = [threeQuarter, .large()]
            sheetController.prefersGrabberVisible = true
            sheetController.prefersScrollingExpandsWhenScrolledToEdge = true
        }
        present(hostingVC, animated: true) {
            if let indexPath = self.coordinator.dataSource?.indexPath(for: .recipe(r)) {
                self.contentView.deselectRow(at: indexPath, animated: true)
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

    func toggleSelection(_ gid: GID) {
        if selection.contains(gid) {
            selection.remove(gid)
        } else {
            selection.insert(gid)
        }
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
            if self.store.inventory.contains(ingredient: g.id, state: .available) {
                _ = self.store.inventory.remove(ingredient: g.id, justOutOfStock: false)
            } else {
                _ = self.store.inventory.add(ingredient: g.id)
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

    func toggleGroceryList(_ g: Ingredient) {
        DispatchQueue.main.async {
            if self.store.inventory.contains(ingredient: g.id, state: .outOfStock) {
                _ = self.store.inventory.remove(ingredient: g.id, justOutOfStock: false)
            } else {
                _ = self.store.inventory.remove(ingredient: g.id, justOutOfStock: true)
            }
            self.didUpdateInventory(ingredients: [g.id])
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

        switch state {
        case .state(_, .left):
            self.toggleInventory(g)
        case .state(_, .right):
            self.toggleGroceryList(g)
        default:
            break
        }
    }

    func swipyCellDidStartSwiping(_ cell: SwipyCell) {
        notificationFeedback.prepare()
    }

    func swipyCellDidFinishSwiping(_ cell: SwipyCell, atState state: SwipyCellState, triggerActivated activated: Bool) {
        didRecognizeIngredientSwipe = false
    }
}

class TableDataSource: UITableViewDiffableDataSource<TableSection, TableItem>, UITableViewDelegate {

    private unowned var coordinator: Coordinator!
    private unowned var tableView: UITableView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(tableView: UITableView, coordinator: Coordinator) -> TableDataSource {
        let dataSource = TableDataSource(tableView: tableView) {
            tableView, _, item in
            return coordinator.cell(for: item, in: tableView)
        }

        TableHeaderView.registerForReuse(on: tableView)
        tableView.prefetchDataSource = dataSource
        tableView.allowsMultipleSelection = true
        tableView.delegate = dataSource
        dataSource.tableView = tableView
        dataSource.coordinator = coordinator
        return dataSource
    }

    override func apply(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, TableItem>,
                        animatingDifferences: Bool = true, completion: (() -> Void)? = nil) {

        super.apply(snapshot, animatingDifferences: animatingDifferences) {
            self.onCompletion(snapshot)
            completion?()
        }
    }

    private func onCompletion(_ snapshot: NSDiffableDataSourceSnapshot<TableSection, TableItem>) {

        self.viewModel.onCompletion(snapshot: snapshot, tableView: tableView)

        reconcileRowSelection()

        tableView.reloadSectionIndexTitles()

        for (sectionIndex, sectionId) in snapshot.sectionIdentifiers.enumerated() {
            if let header = tableView.headerView(forSection: sectionIndex) as? TableHeaderView {
                var newConfig = header.defaultContentConfiguration()
                newConfig.text = viewModel.titleForHeader(inSection: sectionId)
                header.contentConfiguration = newConfig
            }
        }

        // TODO: this is a fix for the view appearing weird when scrolling to top
        // FIXME: this is weird when recipes present

        if snapshot.sectionIdentifiers.contains(.pairingsSelection)
            && snapshot.numberOfItems(inSection: .pairingsSelection) == 1 {
            let indexPath = IndexPath(row: NSNotFound, section: 0)
            tableView.scrollToRow(at: indexPath, at: .top, animated: true)
        }
    }

    // this method ameliorates issues with selections being inconsistent after `apply`
    private func reconcileRowSelection() {
        self.tableView.indexPathsForSelectedRows?
            .forEach { indexPath in
                self.tableView.deselectRow(at: indexPath, animated: false)
            }
        self.coordinator.selectedIngredients
            .forEach { g in
                guard let indexPath = self.indexPath(for: .ingredient(g)) else {
                    return
                }
                self.tableView.selectRow(at: indexPath, animated: false, scrollPosition: .none)
            }
    }

    // MARK: - DataSource

    func tableView(_ tableView: UITableView, heightForHeaderInSection section: Int) -> CGFloat {
        if coordinator.selection.isEmpty {
            return UITableView.automaticDimension
        }
        let s = snapshot().sectionIdentifiers[section]
        switch s {
        case .recipes, .pairingsSelection:
            return Config.Multi.actionHeaderHeight
        default:
            return Config.Multi.standardHeaderHeight
        }
    }
    // MARK: - DataSource Index Titles

    override func sectionIndexTitles(for tableView: UITableView) -> [String]? {
        viewModel.sectionIndexTitles
    }

    // NB(btc): when using diffable datasource, this method seems to be required
    // in order for the index swipe gesture to be recognized
    override func tableView(_ tableView: UITableView,
                            sectionForSectionIndexTitle title: String,
                            at index: Int) -> Int {
        return index
    }

    // TODO(btc): want the header to refresh but want the section to be the same
    // what is manual way to accomplish?
    // MARK: - Delegate
    func tableView(_ tableView: UITableView, willDisplayHeaderView view: UIView, forSection section: Int) {
        style(tableViewHeader: view)
    }


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didSelect(item: item)
    }

    func tableView(_ tableView: UITableView, didDeselectRowAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else {
            return
        }
        coordinator.didDeselect(item: item)
    }

    func tableView(_ tableView: UITableView, viewForHeaderInSection section: Int) -> UIView? {
        let id = snapshot().sectionIdentifiers[section]
        let v = TableHeaderView.dequeue(from: tableView, forSection: id)
        var config = v.defaultContentConfiguration()
        config.text = viewModel.titleForHeader(inSection: id)
        v.contentConfiguration = config
        v.coordinator = coordinator
        return v
    }

    func tableView(_ tableView: UITableView,
                   contextMenuConfigurationForRowAt indexPath: IndexPath,
                   point: CGPoint) -> UIContextMenuConfiguration? {

        // TODO: do something else for recipes

        guard let item = self.itemIdentifier(for: indexPath) else {
            return nil
        }
        switch item {
        case let .ingredient(g):
            return contextMenuConfigurationFor(ingredient: g, at: indexPath)
        case let .recipe(r):
            return contextMenuConfigurationFor(recipe: r)
        }
    }

    func contextMenuConfigurationFor(ingredient g: Ingredient, at indexPath: IndexPath) -> UIContextMenuConfiguration? {
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in

            let inInventory = self.coordinator.store.inventory.contains(ingredient: g.id, state: .available)
            let inGroceryList = self.coordinator.store.inventory.contains(ingredient: g.id, state: .outOfStock)
            let inSelection = self.coordinator.selection.contains(g.id)

            return UIMenu(title: "", children: [
                UIAction(
                    title: NSLocalizedString(inInventory
                                                ? "Remove from Inventory" : "Add to Inventory", comment: ""),
                    image: UIImage(systemName: inInventory
                                    ? Config.inventorySymbolRemove : Config.inventorySymbolAdd)
                ) { _ in
                    self.coordinator.toggleInventory(g)
                },
                UIAction(
                    title: NSLocalizedString(inGroceryList
                                                ? "Remove from Grocery List" : "Add to Grocery List", comment: ""),
                    image: UIImage(systemName: inGroceryList
                                    ? Config.grocerySymbol : Config.grocerySymbolAdd)
                ) { _ in
                    self.coordinator.toggleGroceryList(g)
                },
                UIAction(
                    title: NSLocalizedString(inSelection
                                                ? "Remove from Selection" : "Add to Selection", comment: ""),
                    image: UIImage(systemName: inSelection
                                    ? "minus.circle.fill" : "plus.circle.fill")
                ) { _ in
                    guard let item = self.itemIdentifier(for: indexPath) else {
                        return
                    }
                    if inSelection {
                        self.coordinator.didDeselect(item: item)
                    } else {
                        self.coordinator.didSelect(item: item)
                    }
                }
            ])
        }
    }

    func contextMenuConfigurationFor(recipe: Recipe) -> UIContextMenuConfiguration? {
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in

            return UIMenu(title: "", children: [
                UIAction(
                    title: NSLocalizedString("Share Recipe", comment: ""),
                    image: UIImage(systemName: "square.and.arrow.up")
                ) { _ in
                    self.coordinator.shareRecipe(recipe)
                }
            ])
        }
    }

    // MARK: - Coordinator

    func setNeedsConfiguration(items: [TableItem]) {
        items
            .compactMap {
                indexPath(for: $0)
            }
            .compactMap { indexPath in
                tableView.cellForRow(at: indexPath)
            }
            .forEach { (cell: UITableViewCell) in
                cell.setNeedsUpdateConfiguration()
            }
    }
}

extension TableDataSource: UITableViewDataSourcePrefetching {
    func tableView(_ tableView: UITableView, prefetchRowsAt indexPaths: [IndexPath]) {
        coordinator.prefetchItemsAt(indexPaths: indexPaths)
    }
}
