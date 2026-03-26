# Recipe Preview UIKit Rewrite — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the SwiftUI `RecipePreviewSheet` with a UIKit `RecipePreviewViewController` that has swipe-to-inventory and swipe-to-grocery gestures matching the search page.

**Architecture:** New `RecipePreviewViewController` with compact header, `UITableView` of `RecipePreviewCell` (SwipyCell subclass), and pinned CTA footer. Presented via `UISheetPresentationController`. Swipe + context menu behavior duplicated from `TableItemCell` / `Coordinator`.

**Tech Stack:** UIKit, SwipyCell, SnapKit, KitchenCommon (protobuf models), URLSession (image loading)

**Spec:** `docs/superpowers/specs/2026-03-26-recipe-preview-uikit-design.md`

**Testing note:** This project has no UI test infrastructure. Verification is build + manual smoke test. Each task ends with a build check.

---

## File Structure

| File | Action | Responsibility |
|------|--------|----------------|
| `app/multiplat/Shared/MultiSearch/RecipePreviewCell.swift` | Create | SwipyCell subclass — swipe triggers, UIListContentConfiguration for ingredient display |
| `app/multiplat/Shared/MultiSearch/RecipePreviewViewController.swift` | Create | UIViewController — compact header, ingredient table, pinned CTA footer, swipe/context menu delegate, inventory/grocery/selection toggling |
| `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift` | Modify | Update `recipeSelected(r:)` (line 250) to present new VC instead of UIHostingController |
| `app/multiplat/Shared/MultiSearch/RecipeList.swift` | Modify | Remove sheet state, `store` property, `selectionToggled`, `.sheet(item:)` modifier |
| `app/multiplat/Shared/MultiSearch/InventoryViewController.swift` | Modify | Update `didSelectRecipes()` (line 115) to present preview VC instead of opening Safari directly |
| `app/multiplat/Shared/MultiSearch/RecipePreviewSheet.swift` | Delete | Fully replaced by RecipePreviewViewController |

---

### Task 1: Create RecipePreviewCell

**Files:**
- Create: `app/multiplat/Shared/MultiSearch/RecipePreviewCell.swift`

- [ ] **Step 1: Create RecipePreviewCell.swift**

This is a SwipyCell subclass that duplicates the swipe configuration from `TableItemCell` (lines 46-71 of TableItemCell.swift). It only handles ingredients — no `.recipe` case. The `store` property is set by the VC when configuring cells.

```swift
//
//  RecipePreviewCell.swift
//  flavor
//

import UIKit
import SwipyCell
import KitchenCommon

class RecipePreviewCell: SwipyCell {

    static let reuseIdentifier = "RecipePreviewCell"

    var ingredient: Ingredient? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    var store: Store?

    // MARK: - Images

    static let bagImage: UIImage = {
        UIImage(systemName: Config.inventorySymbol)!
    }()

    static let cartImage: UIImage = {
        UIImage(systemName: Config.grocerySymbol)!
    }()

    static let indicatorView: UIView = {
        let v = UIImageView(image: bagImage)
        v.tintColor = .white
        v.contentMode = .center
        return v
    }()

    static let groceryIndicatorView: UIView = {
        let v = UIImageView(image: cartImage)
        v.tintColor = .white
        v.contentMode = .center
        return v
    }()

    // MARK: - Init

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)

        selectedBackgroundView = {
            let v = UIView()
            v.backgroundColor = Config.Multi.selectionRowColor
            return v
        }()

        shouldAnimateSwipeViews = true
        setTriggerPoints(points: [0.25])
        addSwipeTrigger(forState: .state(0, .left),
                        withMode: .none,
                        swipeView: Self.indicatorView,
                        swipeColor: .systemBlue) { _, _, _, _ in }
        addSwipeTrigger(forState: .state(0, .right),
                        withMode: .none,
                        swipeView: Self.groceryIndicatorView,
                        swipeColor: .systemOrange) { _, _, _, _ in }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    // MARK: - Configuration

    override func updateConfiguration(using state: UICellConfigurationState) {
        var config = defaultContentConfiguration().updated(for: state)

        guard let g = ingredient, let store = store else {
            return
        }

        config.text = Config.Multi.rowTextTransform(g.titleNormalized)

        if store.inventory.contains(ingredient: g.id, state: .available) {
            config.image = Self.bagImage
            config.imageProperties.tintColor = .systemGray2
        } else if store.inventory.contains(ingredient: g.id, state: .outOfStock) {
            config.image = Self.cartImage
            config.imageProperties.tintColor = .systemGray2
        } else {
            config.image = Self.bagImage
            config.imageProperties.tintColor = .systemGray6
        }

        config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)

        contentConfiguration = config
    }
}
```

- [ ] **Step 2: Add file to Xcode project**

Open `app/multiplat/MVP1.xcodeproj/project.pbxproj` and add `RecipePreviewCell.swift` to the same group/target as `TableItemCell.swift`. Alternatively, add it via Xcode.

- [ ] **Step 3: Build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 4: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/RecipePreviewCell.swift app/multiplat/MVP1.xcodeproj/project.pbxproj
git commit -m "feat: add RecipePreviewCell with swipe-to-inventory and swipe-to-grocery"
```

---

### Task 2: Create RecipePreviewViewController

**Files:**
- Create: `app/multiplat/Shared/MultiSearch/RecipePreviewViewController.swift`

- [ ] **Step 1: Create RecipePreviewViewController.swift**

This is the main file. It has three layout zones: compact header (fixed top), ingredient table (scrollable middle), and CTA footer (pinned bottom). It implements `SwipyCellDelegate` for swipe handling and `UITableViewDelegate` for tap selection and context menus.

```swift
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

    private let headerView = UIView()
    private let imageView = UIImageView()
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
            make.width.height.equalTo(72)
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
        config.cornerStyle = .medium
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
```

- [ ] **Step 2: Add file to Xcode project**

Add `RecipePreviewViewController.swift` to the same group/target as `RecipePreviewCell.swift` in `project.pbxproj`.

- [ ] **Step 3: Build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 4: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/RecipePreviewViewController.swift app/multiplat/MVP1.xcodeproj/project.pbxproj
git commit -m "feat: add RecipePreviewViewController with swipe, context menu, and pinned CTA"
```

---

### Task 3: Wire Up MultiSearchViewController

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift:250-282`

- [ ] **Step 1: Replace `recipeSelected(r:)` method**

Replace the existing method (lines 250-282) that creates a `RecipePreviewSheet` wrapped in a `UIHostingController` with one that creates and presents `RecipePreviewViewController` directly.

Old code to replace:
```swift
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
```

New code:
```swift
    func recipeSelected(r: Recipe) {
        let vc = RecipePreviewViewController(
            recipe: r,
            store: coordinator.store,
            selection: Set(coordinator.selection.gids),
            onViewFullRecipe: { [weak self] in
                guard let self = self, let url = r.url else { return }
                let config = SFSafariViewController.Configuration()
                config.barCollapsingEnabled = true
                let vc = SFSafariViewController(url: url, configuration: config)
                self.present(vc, animated: true)
            },
            onToggleSelection: { [weak self] gid in
                self?.coordinator.toggleSelection(gid)
            }
        )
        if let sheet = vc.sheetPresentationController {
            let threeQuarter = UISheetPresentationController.Detent.custom { context in
                context.maximumDetentValue * 0.75
            }
            sheet.detents = [threeQuarter, .large()]
            sheet.prefersGrabberVisible = true
            sheet.prefersScrollingExpandsWhenScrolledToEdge = true
        }
        present(vc, animated: true) {
            if let indexPath = self.coordinator.dataSource?.indexPath(for: .recipe(r)) {
                self.contentView.deselectRow(at: indexPath, animated: true)
            }
        }
    }
```

- [ ] **Step 2: Build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift
git commit -m "feat: present RecipePreviewViewController instead of SwiftUI sheet"
```

---

### Task 4: Simplify RecipeList

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/RecipeList.swift`

- [ ] **Step 1: Remove sheet state and store property**

Remove these lines:

1. `@State private var selectedRecipe: Recipe?` (line 25)
2. `@State private var pendingRecipeToOpen: RID?` (line 26)
3. `var store: Store?` (line 19)
4. `var selectionToggled: ((GID) -> Void)?` (line 29)

- [ ] **Step 2: Update recipe tap to call callback directly**

Replace the tap gesture on `RecipeView` (lines 57-60):

Old:
```swift
RecipeView(id: recipeID, ingredients: Set(ingredients))
    .onTapGesture {
        selectedRecipe = RecipeIndex.recipe(recipeID)
    }
```

New:
```swift
RecipeView(id: recipeID, ingredients: Set(ingredients))
    .onTapGesture {
        recipeSelected?(recipeID)
    }
```

- [ ] **Step 3: Remove the `.sheet(item: $selectedRecipe, ...)` block**

Delete the entire sheet modifier block (lines 80-102):

```swift
        .sheet(item: $selectedRecipe, onDismiss: {
            if let rid = pendingRecipeToOpen {
                pendingRecipeToOpen = nil
                recipeSelected?(rid)
            }
        }) { recipe in
            if let store = store {
                RecipePreviewSheet(
                    recipe: recipe,
                    store: store,
                    selection: Set(ingredients),
                    onViewFullRecipe: {
                        pendingRecipeToOpen = recipe.id
                        selectedRecipe = nil
                    },
                    onToggleSelection: { gid in
                        selectionToggled?(gid)
                    }
                )
                .presentationDetents([.fraction(0.75), .large])
                .presentationDragIndicator(.visible)
            }
        }
```

The `Group { ... }` wrapper (line 46) still contains the `List` and filter `.sheet` — that stays.

- [ ] **Step 4: Remove `onSelectionToggled` method**

Delete the method (lines 118-122):

```swift
    func onSelectionToggled(perform action: @escaping (GID) -> Void) -> Self {
        var copy = self
        copy.selectionToggled = action
        return copy
    }
```

- [ ] **Step 5: Remove unused imports**

Remove `import URLImageStore` (line 12) if it was only used by RecipePreviewSheet. Keep `import URLImage` — it's still used by `RecipeView`.

- [ ] **Step 6: Update MultiSearchViewController.showRecipes()**

In `MultiSearchViewController.swift`, update `showRecipes()` (line 237-248) to remove `store` parameter and `.onSelectionToggled`:

Old:
```swift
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
```

New:
```swift
    func showRecipes() {
        let swiftUI = RecipeList(ingredients: coordinator.selection.gids)
            .onRecipeSelected {
                let r = RecipeIndex.recipe($0)
                self.recipeSelected(r: r)
            }
        let vc = UIHostingController(rootView: swiftUI)
        pushViewController(vc, withBackButtonTitle: title)
    }
```

- [ ] **Step 7: Build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 8: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/RecipeList.swift app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift
git commit -m "refactor: simplify RecipeList by removing sheet presentation logic"
```

---

### Task 5: Update InventoryViewController

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/InventoryViewController.swift:115-130`

- [ ] **Step 1: Replace `didSelectRecipes()` method**

The current method (lines 115-130) opens Safari directly from the RecipeList callback. Replace it to present `RecipePreviewViewController`.

Old:
```swift
    private func didSelectRecipes() {
        let ingredients: [GID] = store.inventory.IdsOfAvailable()
        let swiftUI = RecipeList(ingredients: ingredients, store: store)
            .onRecipeSelected {
                let r = RecipeIndex.recipe($0)
                if let url = r.url {
                    let config = SFSafariViewController.Configuration()
                    config.barCollapsingEnabled = true
                    let vc = SFSafariViewController(url: url, configuration: config)
                    self.nearestViewController?
                        .present(vc, animated: true)
                }
            }
        let vc = UIHostingController(rootView: swiftUI)
        pushViewController(vc, withBackButtonTitle: "Inventory")
    }
```

New:
```swift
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
```

- [ ] **Step 2: Build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/InventoryViewController.swift
git commit -m "feat: present recipe preview from inventory instead of opening Safari directly"
```

---

### Task 6: Delete RecipePreviewSheet and Final Verification

**Files:**
- Delete: `app/multiplat/Shared/MultiSearch/RecipePreviewSheet.swift`

- [ ] **Step 1: Delete RecipePreviewSheet.swift**

```bash
rm app/multiplat/Shared/MultiSearch/RecipePreviewSheet.swift
```

Remove the file reference from `project.pbxproj` as well (via Xcode or manual edit).

- [ ] **Step 2: Verify no remaining references**

```bash
grep -r "RecipePreviewSheet" app/multiplat/ --include="*.swift"
```

Expected: No matches. If any remain, remove the import/reference.

- [ ] **Step 3: Full build**

Run: `xcodebuild build -scheme "MVP1 (iOS)" -destination "generic/platform=iOS" -quiet 2>&1 | tail -5`

Expected: BUILD SUCCEEDED

- [ ] **Step 4: Commit**

```bash
git add -A app/multiplat/Shared/MultiSearch/RecipePreviewSheet.swift app/multiplat/MVP1.xcodeproj/project.pbxproj
git commit -m "chore: delete RecipePreviewSheet.swift, replaced by RecipePreviewViewController"
```

- [ ] **Step 5: Smoke test checklist**

Build and run on simulator. Verify:
1. From search: select 2+ ingredients → tap Recipes → tap a recipe → preview sheet appears with compact header, swipeable ingredient rows, pinned CTA
2. Swipe left on an ingredient → inventory toggles (blue flash, haptic, icon updates)
3. Swipe right on an ingredient → grocery list toggles (orange flash, haptic, icon updates)
4. Long-press an ingredient → context menu with 3 actions (inventory, grocery, selection)
5. Tap an ingredient row → selection toggles (gray highlight appears/disappears)
6. Selection changes on preview are reflected back in the search table after dismissing
7. Tap CTA → sheet dismisses → Safari opens
8. Swipe-down dismissal works (no Safari opens)
9. From inventory: tap Recipes → tap a recipe → same preview behavior
10. Recipe with no image → placeholder shown
11. Recipe with no URL → CTA footer is hidden
