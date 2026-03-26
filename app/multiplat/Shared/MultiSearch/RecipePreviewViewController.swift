//
//  RecipePreviewViewController.swift
//  flavor
//

import UIKit
import KitchenCommon
import SwipyCell
import SnapKit

class RecipePreviewViewController: UIViewController {

    // MARK: - Properties

    private let recipe: Recipe
    private let store: Store
    private var selection: Set<GID>
    private let ingredients: [Ingredient]
    private let onViewFullRecipe: () -> Void
    private let onToggleSelection: (GID) -> Void

    private let selectionFeedback = UISelectionFeedbackGenerator()
    private let notificationFeedback = UINotificationFeedbackGenerator()
    private var didRecognizeIngredientSwipe = false

    private var dataSource: UITableViewDiffableDataSource<Section, GID>!

    private enum Section { case ingredients }

    // MARK: - UI

    private static let imageMaxSize: CGFloat = 144
    private static let imageMinSize: CGFloat = 72
    private static let shrinkScrollRange: CGFloat = 100

    private let headerView = UIView()
    private let imageView = UIImageView()
    private var imageSizeConstraint: Constraint?
    private let titleLabel = UILabel()
    private let subtitleLabel = UILabel()
    private let countLabel = UILabel()

    private let tableView: UITableView = {
        let v = UITableView(frame: .zero, style: .plain)
        v.allowsMultipleSelection = true
        return v
    }()

    private let footerView = UIView()
    private let ctaButton = UIButton(type: .system)
    private let disclaimerLabel = UILabel()

    // MARK: - Init

    init(recipe: Recipe,
         store: Store,
         selection: Set<GID>,
         onViewFullRecipe: @escaping () -> Void,
         onToggleSelection: @escaping (GID) -> Void) {

        self.recipe = recipe
        self.store = store
        self.selection = selection
        self.onViewFullRecipe = onViewFullRecipe
        self.onToggleSelection = onToggleSelection
        self.ingredients = RecipeIndex.ingredients(forRecipe: recipe.id)

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    // MARK: - Lifecycle

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground

        setupHeader()
        setupFooter()
        setupTable()
        applySnapshot()
        reconcileSelection()
        loadHeaderImage()

        selectionFeedback.prepare()
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        ChatContextStore.shared.activeContext = .recipe(recipe, ingredients: ingredients)
    }

    // MARK: - Header

    private func setupHeader() {
        headerView.backgroundColor = .systemBackground

        imageView.contentMode = .scaleAspectFill
        imageView.clipsToBounds = true
        imageView.layer.cornerRadius = 10
        imageView.image = UIImage(named: "RecipePlaceholder")
        imageView.backgroundColor = .systemGray5

        titleLabel.font = .systemFont(ofSize: 18, weight: .bold)
        titleLabel.numberOfLines = 2
        titleLabel.text = recipe.title

        subtitleLabel.font = .systemFont(ofSize: 13)
        subtitleLabel.textColor = .secondaryLabel
        subtitleLabel.text = "NYT Cooking"

        let n = ingredients.count
        countLabel.font = .systemFont(ofSize: 12)
        countLabel.textColor = .secondaryLabel
        countLabel.text = n == 1 ? "1 ingredient" : "\(n) ingredients"

        let textStack = UIStackView(arrangedSubviews: [titleLabel, subtitleLabel, countLabel])
        textStack.axis = .vertical
        textStack.spacing = 2

        let headerStack = UIStackView(arrangedSubviews: [imageView, textStack])
        headerStack.axis = .horizontal
        headerStack.spacing = 14
        headerStack.alignment = .center

        headerView.addSubview(headerStack)
        view.addSubview(headerView)

        imageView.snp.makeConstraints { make in
            imageSizeConstraint = make.width.height.equalTo(Self.imageMaxSize).constraint
        }

        headerStack.snp.makeConstraints { make in
            make.edges.equalToSuperview().inset(UIEdgeInsets(top: 16, left: 16, bottom: 12, right: 16))
        }

        headerView.snp.makeConstraints { make in
            make.top.leading.trailing.equalTo(view.safeAreaLayoutGuide)
        }
    }

    // MARK: - Footer

    private func setupFooter() {
        guard recipe.url != nil else {
            return
        }

        footerView.backgroundColor = .systemBackground

        var config = UIButton.Configuration.filled()
        config.title = "View Full Recipe on NYT Cooking"
        config.baseBackgroundColor = UIColor(red: 208/255, green: 58/255, blue: 38/255, alpha: 1)
        config.baseForegroundColor = .white
        config.background.cornerRadius = 12
        config.contentInsets = NSDirectionalEdgeInsets(top: 14, leading: 20, bottom: 14, trailing: 20)
        ctaButton.configuration = config
        ctaButton.addTarget(self, action: #selector(ctaTapped), for: .touchUpInside)

        disclaimerLabel.text = "Requires NYT Cooking account & subscription"
        disclaimerLabel.font = .preferredFont(forTextStyle: .caption1)
        disclaimerLabel.textColor = .secondaryLabel
        disclaimerLabel.textAlignment = .center

        let stack = UIStackView(arrangedSubviews: [ctaButton, disclaimerLabel])
        stack.axis = .vertical
        stack.spacing = 8

        footerView.addSubview(stack)
        view.addSubview(footerView)

        stack.snp.makeConstraints { make in
            make.edges.equalToSuperview().inset(UIEdgeInsets(top: 8, left: 16, bottom: 8, right: 16))
        }

        footerView.snp.makeConstraints { make in
            make.leading.trailing.bottom.equalTo(view.safeAreaLayoutGuide)
        }
    }

    // MARK: - Table

    private func setupTable() {
        tableView.register(RecipePreviewCell.self, forCellReuseIdentifier: RecipePreviewCell.reuseIdentifier)
        tableView.delegate = self

        view.addSubview(tableView)

        let hasFooter = recipe.url != nil

        tableView.snp.makeConstraints { make in
            make.top.equalTo(headerView.snp.bottom)
            make.leading.trailing.equalToSuperview()
            if hasFooter {
                make.bottom.equalTo(footerView.snp.top)
            } else {
                make.bottom.equalTo(view.safeAreaLayoutGuide)
            }
        }

        dataSource = UITableViewDiffableDataSource<Section, GID>(tableView: tableView) {
            [weak self] tableView, indexPath, gid in
            guard let self = self else { return nil }
            let cell = tableView.dequeueReusableCell(
                withIdentifier: RecipePreviewCell.reuseIdentifier,
                for: indexPath) as! RecipePreviewCell
            cell.ingredient = self.ingredients.first { $0.id == gid }
            cell.store = self.store
            cell.delegate = self
            return cell
        }
    }

    private func applySnapshot() {
        var snapshot = NSDiffableDataSourceSnapshot<Section, GID>()
        snapshot.appendSections([.ingredients])
        snapshot.appendItems(ingredients.map { $0.id })
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    private func reconcileSelection() {
        for indexPath in tableView.indexPathsForSelectedRows ?? [] {
            tableView.deselectRow(at: indexPath, animated: false)
        }
        for ingredient in ingredients {
            if selection.contains(ingredient.id) {
                if let indexPath = dataSource.indexPath(for: ingredient.id) {
                    tableView.selectRow(at: indexPath, animated: false, scrollPosition: .none)
                }
            }
        }
    }

    // MARK: - Image Loading

    private func loadHeaderImage() {
        guard let url = recipe.image else { return }
        if url.absoluteString.hasSuffix(".png?1") { return }

        let task = URLSession.shared.dataTask(with: url) { [weak self] data, _, _ in
            guard let data = data, let image = UIImage(data: data) else { return }
            DispatchQueue.main.async {
                self?.imageView.image = image
            }
        }
        task.resume()
    }

    // MARK: - Actions

    @objc private func ctaTapped() {
        let callback = onViewFullRecipe
        dismiss(animated: true) {
            callback()
        }
    }

    private func toggleSelection(_ gid: GID) {
        if selection.contains(gid) {
            selection.remove(gid)
        } else {
            selection.insert(gid)
        }
        selectionFeedback.selectionChanged()
        onToggleSelection(gid)
        reconcileSelection()
    }

    // MARK: - Inventory

    private func toggleInventory(_ g: Ingredient) {
        if store.inventory.contains(ingredient: g.id, state: .available) {
            _ = store.inventory.remove(ingredient: g.id, justOutOfStock: false)
        } else {
            _ = store.inventory.add(ingredient: g.id)
        }
        notificationFeedback.notificationOccurred(.success)
        reloadCell(for: g)
    }

    private func toggleGroceryList(_ g: Ingredient) {
        if store.inventory.contains(ingredient: g.id, state: .outOfStock) {
            _ = store.inventory.remove(ingredient: g.id, justOutOfStock: false)
        } else {
            _ = store.inventory.remove(ingredient: g.id, justOutOfStock: true)
        }
        notificationFeedback.notificationOccurred(.success)
        reloadCell(for: g)
    }

    private func reloadCell(for g: Ingredient) {
        guard let indexPath = dataSource.indexPath(for: g.id) else { return }
        if let cell = tableView.cellForRow(at: indexPath) {
            cell.setNeedsUpdateConfiguration()
        }
    }
}

// MARK: - SwipyCellDelegate

extension RecipePreviewViewController: SwipyCellDelegate {

    func swipyCell(_ cell: SwipyCell, didSwipeWithPercentage percentage: CGFloat,
                   currentState state: SwipyCellState, triggerActivated activated: Bool) {
        if !activated || didRecognizeIngredientSwipe {
            return
        }
        didRecognizeIngredientSwipe = true

        guard let cell = cell as? RecipePreviewCell,
              let g = cell.ingredient else {
            return
        }

        switch state {
        case .state(_, .left):
            toggleInventory(g)
        case .state(_, .right):
            toggleGroceryList(g)
        default:
            break
        }
    }

    func swipyCellDidStartSwiping(_ cell: SwipyCell) {
        notificationFeedback.prepare()
    }

    func swipyCellDidFinishSwiping(_ cell: SwipyCell, atState state: SwipyCellState,
                                    triggerActivated activated: Bool) {
        didRecognizeIngredientSwipe = false
    }
}

// MARK: - UITableViewDelegate

extension RecipePreviewViewController: UITableViewDelegate {

    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        let offset = max(0, scrollView.contentOffset.y)
        let progress = min(1, offset / Self.shrinkScrollRange)
        let size = Self.imageMaxSize - (Self.imageMaxSize - Self.imageMinSize) * progress
        imageSizeConstraint?.update(offset: size)
    }

    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        guard let gid = dataSource.itemIdentifier(for: indexPath) else { return }
        toggleSelection(gid)
    }

    func tableView(_ tableView: UITableView, didDeselectRowAt indexPath: IndexPath) {
        guard let gid = dataSource.itemIdentifier(for: indexPath) else { return }
        toggleSelection(gid)
    }

    func tableView(_ tableView: UITableView,
                   contextMenuConfigurationForRowAt indexPath: IndexPath,
                   point: CGPoint) -> UIContextMenuConfiguration? {

        guard let gid = dataSource.itemIdentifier(for: indexPath),
              let g = ingredients.first(where: { $0.id == gid }) else {
            return nil
        }

        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { [weak self] _ in
            guard let self = self else { return nil }

            let inInventory = self.store.inventory.contains(ingredient: g.id, state: .available)
            let inGroceryList = self.store.inventory.contains(ingredient: g.id, state: .outOfStock)
            let inSelection = self.selection.contains(g.id)

            return UIMenu(title: "", children: [
                UIAction(
                    title: NSLocalizedString(inInventory
                        ? "Remove from Inventory" : "Add to Inventory", comment: ""),
                    image: UIImage(systemName: inInventory
                        ? Config.inventorySymbolRemove : Config.inventorySymbolAdd)
                ) { _ in
                    self.toggleInventory(g)
                },
                UIAction(
                    title: NSLocalizedString(inGroceryList
                        ? "Remove from Grocery List" : "Add to Grocery List", comment: ""),
                    image: UIImage(systemName: inGroceryList
                        ? Config.grocerySymbol : Config.grocerySymbolAdd)
                ) { _ in
                    self.toggleGroceryList(g)
                },
                UIAction(
                    title: NSLocalizedString(inSelection
                        ? "Remove from Selection" : "Add to Selection", comment: ""),
                    image: UIImage(systemName: inSelection
                        ? "minus.circle.fill" : "plus.circle.fill")
                ) { _ in
                    self.toggleSelection(g.id)
                }
            ])
        }
    }
}
