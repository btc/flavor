//
//  InventoryViewController.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/4/21.
//

import UIKit
import SwiftUI
import KitchenCommon
import SafariServices
import Toast

struct InventoryView: View {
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
        UINavigationController(rootViewController: InventoryViewController(store: store))
    }

    func makeUIViewController(context: Context) ->  UIViewController {
        makeNav()
    }

    func updateUIViewController(_ uiViewController:  UIViewController, context: Context) {
        // TODO anything needed here?
    }
}

struct InventoryView_Previews: PreviewProvider {
    static var previews: some View {
        InventoryView()
            .environmentObject(try! Store())
    }
}

class InventoryViewController: UIViewController {

    private let store: Store

    private lazy var table: UITableView = {
        let v = InventoryTableView(store: store)
        v.inventoryDelegate = self
        return v
    }()

    init(store: Store) {
        self.store = store

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }
    
    // MARK: - super

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Inventory"

        view.addSubview(table)
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        ChatContextStore.shared.activeContext = .inventory(available: store.inventory.available())
    }

    override func viewDidLayoutSubviews() {
        table.snp.makeConstraints { (make) -> Void in
            make.edges.equalTo(view)
        }
    }
}

extension InventoryViewController: InventoryTableViewDelegate {
    fileprivate func didSelect(_ item: InventoryItem) {
        switch item {
        case let .action(action):
            switch action {
            case .recipes:
                hideAllAllToasts()
                didSelectRecipes()
            case .cliques:
                hideAllAllToasts()
                didSelectCliques()
            default:
                toast("\(action.toastName) Coming Soon")
            }
        case .ingredient(_):
            toast("Haven't Decided What This Action Should Do. Ideas?")
        }
    }

    private func didSelectCliques() {
        let inventoryGIDs = store.inventory.IdsOfAvailable()
        let vc = CliquesViewController(store: store, inventoryGIDs: inventoryGIDs)
        pushViewController(vc, withBackButtonTitle: "Inventory")
    }

    private func didSelectRecipes() {
        let inventoryGIDs: [GID] = store.inventory.IdsOfAvailable()
        let swiftUI = RecipeList(ingredients: inventoryGIDs)
            .onRecipeSelected { [weak self] rid in
                guard let self = self else { return }
                let r = RecipeIndex.recipe(rid)
                let previewVC = RecipePreviewViewController(
                    recipe: r,
                    store: self.store,
                    selection: Set(inventoryGIDs),
                    onViewFullRecipe: { [weak self] in
                        guard let url = r.url else { return }
                        let config = SFSafariViewController.Configuration()
                        config.barCollapsingEnabled = true
                        let safari = SFSafariViewController(url: url, configuration: config)
                        self?.navigationController?.topViewController?.present(safari, animated: true)
                    },
                    onToggleSelection: { _ in }
                )
                if let sheet = previewVC.sheetPresentationController {
                    let threeQuarter = UISheetPresentationController.Detent.custom { context in
                        context.maximumDetentValue * 0.75
                    }
                    sheet.detents = [threeQuarter, .large()]
                    sheet.prefersGrabberVisible = true
                    sheet.prefersScrollingExpandsWhenScrolledToEdge = true
                }
                self.navigationController?.topViewController?.present(previewVC, animated: true)
            }
        let vc = UIHostingController(rootView: swiftUI)
        pushViewController(vc, withBackButtonTitle: "Inventory")
    }
}

fileprivate class InventoryTableView: UITableView {

    // TODO add header view for "add more" button

    var inventoryDelegate: InventoryTableViewDelegate?

    private var diffableDataSource: InventoryDataSource!

    let actions: [InventoryItem] = InventoryAction.allCases
        .map { .action($0) }

    init(store: Store) {
        super.init(frame: .null, style: .grouped)

        register(InventoryIngredientCell.self, forCellReuseIdentifier: InventoryIngredientCell.reuseIdentifier)
        register(InventoryActionCell.self, forCellReuseIdentifier: InventoryActionCell.reuseIdentifier)

        sectionIndexMinimumDisplayRowCount = 40

        let dataSource = InventoryDataSource(tableView: self) {
            tableView, _, item in

            switch item {
            case .ingredient(_):
                guard let cell = tableView
                        .dequeueReusableCell(
                            withIdentifier: InventoryIngredientCell.reuseIdentifier) as? InventoryIngredientCell else {
                    fatalError()
                }
                cell.item = item
                return cell
            case let .action(action):
                guard let cell = tableView.dequeueReusableCell(
                        withIdentifier: InventoryActionCell.reuseIdentifier) as? InventoryActionCell else {
                    fatalError()
                }
                cell.item = action
                return cell

            }
        }

        self.delegate = self

        self.diffableDataSource = dataSource

        DispatchQueue.main.async {
            let gs = store.inventory.available()
            let items = gs.map { g in InventoryItem.ingredient(g) }
            var snapshot = InventorySnapshot()
            snapshot.appendSections([
                .actions,
                .ingredients
            ])
            snapshot.appendItems(self.actions, toSection: .actions)
            snapshot.appendItems(items, toSection: .ingredients)
            dataSource.apply(snapshot)
        }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }
}

fileprivate protocol InventoryTableViewDelegate {
    func didSelect(_ item: InventoryItem)
}

extension InventoryTableView: UITableViewDelegate {


    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let item = diffableDataSource.itemIdentifier(for: indexPath) else {
            return
        }
        inventoryDelegate?.didSelect(item)
        deselectRow(at: indexPath, animated: true)
    }

    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        guard let firstVisibleSection = indexPathsForVisibleRows?.first?.section,
              let ingredientSection = diffableDataSource.snapshot().indexOfSection(.ingredients) else {
            return
        }
        let prev = diffableDataSource.sectionIndexTitlesVisible
        let curr = ingredientSection <= firstVisibleSection
        diffableDataSource.sectionIndexTitlesVisible = curr
        if prev != curr {
            reloadSectionIndexTitles()
        }
    }
}

fileprivate class InventoryDataSource: UITableViewDiffableDataSource<InventorySection, InventoryItem> {

    var sectionIndexTitlesVisible: Bool = false

    var ingredientsHeaderText: String {
        let n = snapshot().numberOfItems(inSection: .ingredients)
        if n == 1 {
            return "1 Flavor"
        }
        return "\(n) Flavors"
    }

    var sectionIndexTitles: [String]? {
        let s = snapshot()
        guard s.sectionIdentifiers.contains(.ingredients) else {
            return nil
        }
        let items: [Ingredient] = s.itemIdentifiers(inSection: .ingredients)
            .compactMap { item in
                guard case let .ingredient(g) = item else {
                    return nil
                }
                return g
            }
        let groups = InitialModel.groupIngredients(items)
        let alphas = InitialModel.computeAlphas(groups)
        return alphas.map { $0.uppercased() }
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        switch snapshot().sectionIdentifiers[section] {
        case .actions:
            return "Explore"
        case .ingredients:
            return ingredientsHeaderText
        }
    }

    override func sectionIndexTitles(for tableView: UITableView) -> [String]? {
        if !sectionIndexTitlesVisible {
            return nil
        }
        return nil
        // TODO(btc): implement sections to enable this: return sectionIndexTitles
    }

    override func tableView(_ tableView: UITableView, sectionForSectionIndexTitle title: String, at index: Int) -> Int {
        // TODO
        0
    }
}

fileprivate class InventoryActionCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    var item: InventoryAction? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    var isImplemented: Bool {
        item == .recipes || item == .cliques
    }

    var secondaryText: String? {
        if isImplemented {
            return nil
        }
        return "Coming Soon"
    }

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func updateConfiguration(using state: UICellConfigurationState) {

        accessoryType = isImplemented ? .disclosureIndicator : .none

        var config = UIListContentConfiguration.valueCell().updated(for: state)

        guard let item = item else {
            return
        }

        config.text = item.text
        config.secondaryText = secondaryText
        config.image = UIImage(systemName: item.imageName)

        contentConfiguration = config
    }
}

fileprivate class InventoryIngredientCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    var item: InventoryItem? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    override func prepareForReuse() {
        super.prepareForReuse()
        item = nil
    }

    override func updateConfiguration(using state: UICellConfigurationState) {

        var config = defaultContentConfiguration().updated(for: state)

        guard case let .ingredient(g) = item else {
            return
        }
        update(configuration: &config, for: g)

        contentConfiguration = config
    }

    private func update(configuration config: inout UIListContentConfiguration, for g: Ingredient) {
        config.text = Config.Multi.rowTextTransform(g.titleNormalized)
    }
}

fileprivate typealias InventorySnapshot = NSDiffableDataSourceSnapshot<InventorySection, InventoryItem>

fileprivate enum InventorySection: Hashable {
    case actions
    case ingredients
}

fileprivate enum InventoryItem: Hashable {
    case action(InventoryAction)
    case ingredient(Ingredient)
}

fileprivate enum InventoryAction: Hashable, CaseIterable {
    case pairings
    case cliques
    case tips
    case recipes

    var text: String {
        switch self {
        case .pairings:
            return "Pairings"
        case .cliques:
            return "Cliques"
        case .recipes:
            return "Recipes"
        case .tips:
            return "Tips"
        }
    }

    var toastName: String {
        "Inventory \(text)"
    }

    var imageName: String {
        switch self {
        case .recipes:
            return ["flame"].randomElement()!
        case .pairings:
            return ["music.quarternote.3"].randomElement()!
        case .cliques:
            return ["music.note.list"].randomElement()!
        case .tips:
            return ["info.circle", "lightbulb"].randomElement()!
        }
    }
}

