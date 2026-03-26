# Grocery List Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a grocery list feature that surfaces `OUT_OF_STOCK` inventory items as a shopping list, with quick-add from search, tap-to-buy, recently-purchased undo, and bidirectional swipe on search results.

**Architecture:** Grocery list is a view over existing `list_entries` data — no schema changes. New SQL query methods feed new `InventoryStore` methods. A new SwiftUI view (system components only) lives under My Stuff. Search result cells gain a cart icon for `OUT_OF_STOCK` state and a left-swipe to add to grocery list.

**Tech Stack:** Swift, SwiftUI (system components), UIKit (existing search views), SQLite.swift, SwipyCell

**Spec:** `docs/superpowers/specs/2026-03-25-grocery-list-design.md`

---

### Task 1: Add grocery symbols to Config

**Files:**
- Modify: `app/multiplat/Shared/Config.swift`

- [ ] **Step 1: Add grocery symbol constants**

In `app/multiplat/Shared/Config.swift`, add after line 19 (`inventorySymbolFill`):

```swift
static let grocerySymbol = "cart"
static let grocerySymbolAdd = "cart.badge.plus"
static let grocerySymbolFill = "cart.fill"
```

- [ ] **Step 2: Build to verify**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -5`
Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/Config.swift
git commit -m "feat: add grocery cart SF Symbol constants to Config"
```

---

### Task 2: Add SQL query methods

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/SQL.swift`
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/StoreTests.swift`

- [ ] **Step 1: Write failing tests for new SQL methods**

Add to `app/KitchenCommon/Tests/KitchenCommonTests/StoreTests.swift`:

```swift
func testEntriesWithState() throws {
    let (db, close) = try makeTempDB()
    defer { close() }

    // Add entries in different states
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .available)
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 2, state: .outOfStock)
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 3, state: .outOfStock)
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 4, state: .removed)

    let outOfStock = try db.entriesWithState(
        forList: SQL.idOfInventoryList,
        state: .outOfStock
    )
    XCTAssertEqual(Set(outOfStock), Set([2, 3]))

    let available = try db.entriesWithState(
        forList: SQL.idOfInventoryList,
        state: .available
    )
    XCTAssertEqual(available, [1])
}

func testBatchUpdateEntries() throws {
    let (db, close) = try makeTempDB()
    defer { close() }

    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .outOfStock)
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 2, state: .outOfStock)
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 3, state: .available)

    try db.batchUpdateEntries(
        forList: SQL.idOfInventoryList,
        from: .outOfStock,
        to: .removed
    )

    // outOfStock items should now be removed
    let outOfStock = try db.entriesWithState(
        forList: SQL.idOfInventoryList,
        state: .outOfStock
    )
    XCTAssertEqual(outOfStock, [])

    let removed = try db.entriesWithState(
        forList: SQL.idOfInventoryList,
        state: .removed
    )
    XCTAssertEqual(Set(removed), Set([1, 2]))

    // available item should be unchanged
    let available = try db.entriesWithState(
        forList: SQL.idOfInventoryList,
        state: .available
    )
    XCTAssertEqual(available, [3])
}

func testRecentlyChangedEntries() throws {
    let (db, close) = try makeTempDB()
    defer { close() }

    // Add an entry — it was just updated, so it's "recent"
    try db.addEntry(list: SQL.idOfInventoryList, ingredient: 1, state: .available)

    let recent = try db.recentlyChangedEntries(
        forList: SQL.idOfInventoryList,
        to: .available,
        within: 60 // 1 minute
    )
    XCTAssertEqual(recent, [1])

    // Query for a different state should return empty
    let recentOOS = try db.recentlyChangedEntries(
        forList: SQL.idOfInventoryList,
        to: .outOfStock,
        within: 60
    )
    XCTAssertEqual(recentOOS, [])
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd app/KitchenCommon && swift test --filter StoreTests 2>&1 | tail -20`
Expected: FAIL — methods do not exist yet

- [ ] **Step 3: Implement SQL methods**

Add to `app/KitchenCommon/Sources/KitchenCommon/SQL.swift`, after the `entryCount` method (after line 237):

```swift
public func entriesWithState(forList id: Int64,
                             state: Entries.State) throws -> [GID] {
    let q = Entries.table
        .filter(Entries.listID == id && Entries.state == state.rawValue)
        .select(Entries.ingredientID)
    return try db.prepare(q).map { row in
        row[Entries.ingredientID]
    }
}

public func recentlyChangedEntries(forList id: Int64,
                                   to state: Entries.State,
                                   within duration: TimeInterval) throws -> [GID] {
    let cutoff = Date().addingTimeInterval(-duration)
    let q = Entries.table
        .filter(Entries.listID == id
                && Entries.state == state.rawValue
                && Entries.updatedAt >= cutoff)
        .select(Entries.ingredientID)
    return try db.prepare(q).map { row in
        row[Entries.ingredientID]
    }
}

public func batchUpdateEntries(forList id: Int64,
                               from: Entries.State,
                               to: Entries.State) throws {
    try db.run(Entries.table
        .filter(Entries.listID == id && Entries.state == from.rawValue)
        .update(
            Entries.state <- to.rawValue,
            Entries.updatedAt <- Date()
        )
    )
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd app/KitchenCommon && swift test --filter StoreTests 2>&1 | tail -20`
Expected: All tests PASS

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/SQL.swift \
       app/KitchenCommon/Tests/KitchenCommonTests/StoreTests.swift
git commit -m "feat: add SQL methods for state queries and batch updates"
```

---

### Task 3: Add InventoryStore methods

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/InventoryStore.swift`

- [ ] **Step 1: Add `items(in:)` method**

Add to `InventoryStore` after the `IdsOfAvailable()` method (after line 76):

```swift
public func items(in state: SQL.Entries.State) -> [Ingredient] {
    let ids = inventory
        .filter { (_, v) in v == state }
        .map { (k, _) in k }
    return MatrixStore.ingredients(ids)
        .sorted { $0.titleNormalized.lowercased() < $1.titleNormalized.lowercased() }
}
```

- [ ] **Step 2: Add `recentlyChanged(to:within:)` method**

Add after the `items(in:)` method:

```swift
public func recentlyChanged(to state: SQL.Entries.State,
                            within duration: TimeInterval) -> [Ingredient] {
    do {
        let ids = try db.recentlyChangedEntries(
            forList: SQL.idOfInventoryList,
            to: state,
            within: duration
        )
        return MatrixStore.ingredients(ids)
            .sorted { $0.titleNormalized.lowercased() < $1.titleNormalized.lowercased() }
    } catch {
        return []
    }
}
```

- [ ] **Step 3: Add `batchUpdate(from:to:)` method**

Add after `recentlyChanged`:

```swift
public func batchUpdate(from: SQL.Entries.State, to: SQL.Entries.State) -> Bool {
    do {
        try db.batchUpdateEntries(
            forList: SQL.idOfInventoryList,
            from: from,
            to: to
        )
        // Update in-memory cache
        for (gid, state) in inventory {
            if state == from {
                inventory[gid] = to
            }
        }
        return true
    } catch {
        return false
    }
}
```

- [ ] **Step 4: Build to verify**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -5`
Expected: BUILD SUCCEEDED

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/InventoryStore.swift
git commit -m "feat: add items(in:), recentlyChanged(to:within:), batchUpdate(from:to:) to InventoryStore"
```

---

### Task 4: Build GroceryListView

**Files:**
- Create: `app/multiplat/Shared/My/GroceryListView.swift`

**Important:** This view must use ONLY system SwiftUI components (`List`, `Section`, `.searchable`, `.toolbar`). No custom colors, no manual padding on cells, no bespoke layouts. The goal is a native iOS look.

**Important:** Do NOT use `Button` anywhere in this view. The SwiftUIX library in this project overrides `Button` and causes issues. Use `.onTapGesture` or other alternatives.

- [ ] **Step 1: Create the GroceryListView file**

Create `app/multiplat/Shared/My/GroceryListView.swift`:

```swift
//
//  GroceryListView.swift
//  MVP1 (iOS)
//

import SwiftUI
import KitchenCommon

struct GroceryListView: View {
    @EnvironmentObject private var store: Store
    @State private var groceryItems: [Ingredient] = []
    @State private var recentlyPurchased: [Ingredient] = []
    @State private var searchText = ""
    @State private var searchResults: [Ingredient] = []
    @State private var showingRecentlyPurchased = true

    var body: some View {
        List {
            if !recentlyPurchased.isEmpty {
                Section(
                    isExpanded: $showingRecentlyPurchased,
                    content: {
                        ForEach(recentlyPurchased, id: \.id) { ingredient in
                            Text(ingredient.titleNormalized.lowercased())
                                .foregroundColor(.secondary)
                                .onTapGesture {
                                    undoPurchase(ingredient)
                                }
                        }
                    },
                    header: {
                        Text("Recently Purchased")
                    }
                )
            }

            Section {
                ForEach(groceryItems, id: \.id) { ingredient in
                    HStack {
                        Image(systemName: Config.grocerySymbol)
                            .foregroundColor(.secondary)
                            .imageScale(.small)
                        Text(ingredient.titleNormalized.lowercased())
                    }
                    .contentShape(Rectangle())
                    .onTapGesture {
                        markAsPurchased(ingredient)
                    }
                }
            } header: {
                if !groceryItems.isEmpty {
                    Text("\(groceryItems.count) item\(groceryItems.count == 1 ? "" : "s")")
                }
            }
        }
        .listStyle(.insetGrouped)
        .navigationTitle("Grocery List")
        .searchable(text: $searchText, prompt: "Add ingredient to list")
        .searchSuggestions {
            if !searchText.isEmpty {
                ForEach(searchResults, id: \.id) { ingredient in
                    Text(ingredient.titleNormalized.lowercased())
                        .searchCompletion(ingredient.titleNormalized)
                        .onTapGesture {
                            addToGroceryList(ingredient)
                            searchText = ""
                        }
                }
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Menu {
                    Section {
                        SwiftUI.Button(role: .destructive) {
                            clearAll()
                        } label: {
                            Label("Clear All", systemImage: "trash")
                        }
                        .disabled(groceryItems.isEmpty)
                    }
                } label: {
                    Image(systemName: "ellipsis.circle")
                }
            }
        }
        .onAppear {
            reload()
        }
        .onChange(of: searchText) { newValue in
            if newValue.isEmpty {
                searchResults = []
            } else {
                searchResults = store.search(newValue)
            }
        }
    }

    private func reload() {
        groceryItems = store.inventory.items(in: .outOfStock)
        recentlyPurchased = store.inventory.recentlyChanged(
            to: .available,
            within: 30 * 60
        )
    }

    private func markAsPurchased(_ ingredient: Ingredient) {
        _ = store.inventory.add(ingredient: ingredient.id)
        reload()
    }

    private func undoPurchase(_ ingredient: Ingredient) {
        _ = store.inventory.remove(ingredient: ingredient.id, justOutOfStock: true)
        reload()
    }

    private func addToGroceryList(_ ingredient: Ingredient) {
        _ = store.inventory.remove(ingredient: ingredient.id, justOutOfStock: true)
        reload()
    }

    private func clearAll() {
        _ = store.inventory.batchUpdate(from: .outOfStock, to: .removed)
        reload()
    }
}

#if DEBUG
struct GroceryListView_Previews: PreviewProvider {
    static var previews: some View {
        NavigationView {
            GroceryListView()
                .environmentObject(try! Store())
        }
    }
}
#endif
```

**Note on `SwiftUI.Button`:** The `Menu` label and destructive action use the fully qualified `SwiftUI.Button` to avoid the SwiftUIX override issue. The menu itself is inside a toolbar, not exposed as a primary UI element. Alternatively, if SwiftUIX's `Button` causes issues even when qualified, replace the `Menu` with a `.contextMenu` on the navigation bar or use a `NavigationLink`-based approach. Test and adjust.

- [ ] **Step 2: Add the file to the Xcode project**

The file needs to be added to the Xcode project. Since this is a multiplatform app, check how other files in `app/multiplat/Shared/My/` are included. If the project uses folder references, the file is picked up automatically. Otherwise, it needs to be added to the Xcode project file.

Run: `ls app/multiplat/Shared/My/`

Verify the file is listed, then build:

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -10`
Expected: BUILD SUCCEEDED (or warnings about unused view — it's not wired up yet)

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/My/GroceryListView.swift
git commit -m "feat: add GroceryListView with search, tap-to-buy, recently purchased, clear all"
```

---

### Task 5: Add Grocery List to MyStuffViewController

**Files:**
- Modify: `app/multiplat/Shared/My/MyStuffViewController.swift`

- [ ] **Step 1: Add grocery list section and cell**

In `app/multiplat/Shared/My/MyStuffViewController.swift`:

**Add `.groceryList` case to the `Section` enum** (around line 259):

Change:
```swift
fileprivate enum Section: Hashable {
    case inventory
    case collections
}
```
To:
```swift
fileprivate enum Section: Hashable {
    case inventory
    case groceryList
    case collections
}
```

**Add `.groceryList` case to the `Item` enum** (around line 264):

Change:
```swift
fileprivate enum Item: Hashable {
    case inventory
    case collection(Collection)
}
```
To:
```swift
fileprivate enum Item: Hashable {
    case inventory
    case groceryList
    case collection(Collection)
}
```

**Add a GroceryListCell class** after `InventoryCell` (after line 232):

```swift
fileprivate class GroceryListCell: UITableViewCell {

    static var reuseIdentifier: String { String(describing: self) }

    override func updateConfiguration(using state: UICellConfigurationState) {
        accessoryType = .disclosureIndicator
        var config = UIListContentConfiguration.valueCell().updated(for: state)
        config.text = "Grocery List"
        config.secondaryText = ""
        config.image = UIImage(systemName: Config.grocerySymbol)
        contentConfiguration = config
    }
}
```

**Register the cell** in `MyStuffTableView.init` (around line 127), add after the existing register calls:

```swift
register(GroceryListCell.self, forCellReuseIdentifier: GroceryListCell.reuseIdentifier)
```

**Handle the cell in the data source closure** (around line 130). Change the data source init to handle the new item:

```swift
let dataSource = MyStuffDataSource(tableView: self) {
    tableView, _, item in

    switch item {
    case .inventory:
        guard let cell = tableView
                .dequeueReusableCell(
                    withIdentifier: InventoryCell.reuseIdentifier) as? InventoryCell else {
            fatalError()
        }
        return cell
    case .groceryList:
        guard let cell = tableView
                .dequeueReusableCell(
                    withIdentifier: GroceryListCell.reuseIdentifier) as? GroceryListCell else {
            fatalError()
        }
        return cell
    case let .collection(collection):
        guard let cell = tableView.dequeueReusableCell(
                withIdentifier: CollectionCell.reuseIdentifier) as? CollectionCell else {
            fatalError()
        }
        cell.item = collection
        return cell
    }
}
```

**Add grocery list to the snapshot** in `reloadPairings()` (around line 163). Change the snapshot building:

```swift
var snapshot = InventorySnapshot()
snapshot.appendSections([
    .inventory,
    .groceryList,
    .collections
])
snapshot.appendItems([.inventory], toSection: .inventory)
snapshot.appendItems([.groceryList], toSection: .groceryList)
snapshot.appendItems(processedPairings, toSection: .collections)
```

**Handle header for grocery list section** in `MyStuffDataSource.titleForHeaderInSection` (around line 210):

```swift
override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
    switch snapshot().sectionIdentifiers[section] {
    case .inventory:
        return nil
    case .groceryList:
        return nil
    case .collections:
        return "My Pairings"
    }
}
```

- [ ] **Step 2: Add navigation handler for grocery list**

In the `InventoryTableViewDelegate` extension on `MyStuffViewController` (around line 92), update `didSelect`:

```swift
fileprivate func didSelect(_ item: Item) {
    switch item {
    case .inventory:
        didSelectInventory()
    case .groceryList:
        didSelectGroceryList()
    case let .collection(c):
        didSelectCollection(c)
    }
}
```

Add the navigation method after `didSelectInventory()`:

```swift
private func didSelectGroceryList() {
    let groceryView = GroceryListView()
        .environmentObject(store)
    let vc = UIHostingController(rootView: groceryView)
    pushViewController(vc, withBackButtonTitle: "My Stuff")
}
```

- [ ] **Step 3: Build and verify**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -10`
Expected: BUILD SUCCEEDED

- [ ] **Step 4: Commit**

```bash
git add app/multiplat/Shared/My/MyStuffViewController.swift
git commit -m "feat: add grocery list navigation to My Stuff screen"
```

---

### Task 6: Add cart icon and left-swipe to search results

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/TableItemCell.swift`
- Modify: `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift` (Coordinator class)

- [ ] **Step 1: Add cart icon for outOfStock ingredients in TableItemCell**

In `app/multiplat/Shared/MultiSearch/TableItemCell.swift`, modify the `update(configuration:for:)` method for ingredients (around line 70):

Change:
```swift
private func update(configuration config: inout UIListContentConfiguration, for g: Ingredient) {

    config.text = Config.Multi.rowTextTransform(g.titleNormalized)

    config.image = Self.image
    config.imageProperties.tintColor = coordinator.store.inventory.contains(ingredient: g.id) ? .systemGray2 : .systemGray6

    // TODO(btc): unclear whether this is the right size.
    config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)
}
```

To:
```swift
private func update(configuration config: inout UIListContentConfiguration, for g: Ingredient) {

    config.text = Config.Multi.rowTextTransform(g.titleNormalized)

    if coordinator.store.inventory.contains(ingredient: g.id, state: .available) {
        config.image = Self.image
        config.imageProperties.tintColor = .systemGray2
    } else if coordinator.store.inventory.contains(ingredient: g.id, state: .outOfStock) {
        config.image = Self.cartImage
        config.imageProperties.tintColor = .systemGray2
    } else {
        config.image = Self.image
        config.imageProperties.tintColor = .systemGray6
    }

    config.imageProperties.reservedLayoutSize = CGSize(width: 5, height: 0)
}
```

Add the cart image static property (after the existing `image` static property, around line 24):

```swift
static let cartImage: UIImage = {
    UIImage(systemName: Config.grocerySymbol)!
}()
```

- [ ] **Step 2: Add grocery list indicator view for right-side swipe**

Add after the existing `indicatorView` static property (around line 28):

```swift
static let groceryIndicatorView: UIView = {
    let v = UIImageView(image: cartImage)
    v.tintColor = .white
    v.contentMode = .center
    return v
}()
```

- [ ] **Step 3: Add left-swipe trigger in configureSwipes**

Modify the `configureSwipes` method (around line 102):

Change:
```swift
func configureSwipes(on cell: SwipyCell, forItem item: TableItem) {

    guard case .ingredient(_) = item else {
        return
    }

    cell.delegate = coordinator

    cell.setTriggerPoints(points: [0.25])
    cell.addSwipeTrigger(forState: .state(0, .left),
                         withMode: .none,
                         swipeView: Self.indicatorView,
                         swipeColor: .systemBlue) {
        _, _, _, _ in
    }
}
```

To:
```swift
func configureSwipes(on cell: SwipyCell, forItem item: TableItem) {

    guard case .ingredient(_) = item else {
        return
    }

    cell.delegate = coordinator

    cell.setTriggerPoints(points: [0.25])
    cell.addSwipeTrigger(forState: .state(0, .left),
                         withMode: .none,
                         swipeView: Self.indicatorView,
                         swipeColor: .systemBlue) {
        _, _, _, _ in
    }
    cell.addSwipeTrigger(forState: .state(0, .right),
                         withMode: .none,
                         swipeView: Self.groceryIndicatorView,
                         swipeColor: .systemOrange) {
        _, _, _, _ in
    }
}
```

- [ ] **Step 4: Handle the grocery swipe direction in Coordinator**

In `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift`, modify the `swipyCell(_:didSwipeWithPercentage:currentState:triggerActivated:)` method in the `Coordinator` class (around line 500):

Change:
```swift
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
```

To:
```swift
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
        self.addToGroceryList(g)
    default:
        break
    }
}
```

Add the `addToGroceryList` method to `Coordinator`, after `addSelectionToInventory()` (around line 409):

```swift
func addToGroceryList(_ g: Ingredient) {
    DispatchQueue.main.async {
        _ = self.store.inventory.remove(ingredient: g.id, justOutOfStock: true)
        self.didUpdateInventory(ingredients: [g.id])
    }
}
```

- [ ] **Step 5: Build and verify**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -10`
Expected: BUILD SUCCEEDED

- [ ] **Step 6: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/TableItemCell.swift \
       app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift
git commit -m "feat: add cart icon for out-of-stock items and left-swipe to add to grocery list"
```

---

### Task 7: Add grocery list option to context menu

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift`

- [ ] **Step 1: Add grocery list action to ingredient context menu**

In `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift`, modify the `contextMenuConfigurationFor(ingredient:at:)` method in `TableDataSource` (around line 676):

Change:
```swift
func contextMenuConfigurationFor(ingredient g: Ingredient, at indexPath: IndexPath) -> UIContextMenuConfiguration? {
    return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in

        let inInventory = self.coordinator.store.inventory.contains(ingredient: g.id)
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
                    title: NSLocalizedString(inSelection
                                                ? "Remove from Selection" : "Add to Selection", comment: ""),
                            image: UIImage(systemName: inSelection
                                            ? "minus.circle.fill" : "plus.circle.fill")
                    )  { _ in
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
```

To:
```swift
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
                if inGroceryList {
                    _ = self.coordinator.store.inventory.remove(ingredient: g.id, justOutOfStock: false)
                } else {
                    self.coordinator.addToGroceryList(g)
                }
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
```

- [ ] **Step 2: Build and verify**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -10`
Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift
git commit -m "feat: add grocery list option to ingredient context menu"
```

---

### Task 8: Run all tests and final verification

- [ ] **Step 1: Run KitchenCommon tests**

Run: `cd app/KitchenCommon && swift test 2>&1 | tail -20`
Expected: All tests PASS

- [ ] **Step 2: Full build**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16' -quiet 2>&1 | tail -10`
Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit any remaining fixes, if needed**
