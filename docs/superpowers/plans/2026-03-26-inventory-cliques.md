# Inventory Cliques Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** When a user taps "Cliques" in the Inventory view, show all maximal cliques within their inventory, ordered by size, with actions to search or save each clique.

**Architecture:** Add a `MatrixStore.findInventoryCliques(_:)` public API that extracts the inventory subgraph and runs Bron-Kerbosch. A new `CliquesViewController` (UITableViewController) displays results grouped by clique size. Navigation and save actions reuse existing `MultiSearchViewController.select(ingredients:)` and `CollectionsStore.savePairing(_:)`.

**Tech Stack:** Swift, UIKit, KitchenCommon (Graph, MatrixStore), Accelerate (existing)

---

### Task 1: Add `MatrixStore.findInventoryCliques` API

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift` (after line 64)
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift`

- [ ] **Step 1: Write failing test for inventory clique finding**

Add to `MatrixStoreTests.swift`:

```swift
func testFindInventoryCliques() throws {
    // Ingredients 0-10 are known to have pairings in the matrix.
    // Use a small inventory subset and verify we get cliques back.
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)

    // Should return non-empty cliques
    XCTAssertFalse(cliques.isEmpty)

    // Each clique should have at least 2 ingredients
    for clique in cliques {
        XCTAssertGreaterThanOrEqual(clique.count, 2)
    }

    // Each clique should be a valid clique: all pairs must exist in the matrix
    let count = Int(Protos.count)
    for clique in cliques {
        for i in 0..<clique.count {
            for j in (i+1)..<clique.count {
                let a = Int(clique[i])
                let b = Int(clique[j])
                XCTAssertEqual(Protos.matrix[a * count + b], 1.0,
                    "Ingredients \(a) and \(b) should be paired in clique \(clique)")
            }
        }
    }

    // Cliques should be sorted by size descending
    for i in 0..<(cliques.count - 1) {
        XCTAssertGreaterThanOrEqual(cliques[i].count, cliques[i+1].count)
    }

    // Within same size, should be sorted alphabetically by display string
    for i in 0..<(cliques.count - 1) {
        if cliques[i].count == cliques[i+1].count {
            let displayA = cliques[i].map { MatrixStore.normalizedTitle(of: $0) }.sorted().joined(separator: ", ")
            let displayB = cliques[i+1].map { MatrixStore.normalizedTitle(of: $0) }.sorted().joined(separator: ", ")
            XCTAssertLessThanOrEqual(displayA, displayB,
                "Cliques of same size should be alphabetically ordered: '\(displayA)' vs '\(displayB)'")
        }
    }
}

func testFindInventoryCliquesEmpty() throws {
    let cliques = MatrixStore.findInventoryCliques([])
    XCTAssertTrue(cliques.isEmpty)
}

func testFindInventoryCliquesSingleIngredient() throws {
    let cliques = MatrixStore.findInventoryCliques([0])
    XCTAssertTrue(cliques.isEmpty)
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `xcodebuild test -scheme flavordb -only-testing:FlavorTests/MatrixStoreTests/testFindInventoryCliques`
Expected: Compilation error — `findInventoryCliques` does not exist.

- [ ] **Step 3: Implement `findInventoryCliques`**

Add to `MatrixStore.swift` after the existing `pairings(_ gid:)` method (after line 64):

```swift
/// Given a list of inventory GIDs, find all maximal cliques within the
/// inventory-induced subgraph. Returns cliques sorted by size (largest
/// first), then alphabetically by display string within same size.
/// Each inner array contains the GIDs of one clique, with ingredients
/// sorted alphabetically by name.
static public func findInventoryCliques(_ inventoryGIDs: [GID]) -> [[GID]] {
    let inventorySet = Set(inventoryGIDs)
    guard inventorySet.count >= 2 else {
        return []
    }

    // Build subgraph from matrix
    let graph = Graph<GID>()
    let count = Int(Protos.count)
    let inventory = Array(inventorySet)
    for i in 0..<inventory.count {
        for j in (i+1)..<inventory.count {
            let a = inventory[i]
            let b = inventory[j]
            if Protos.matrix[Int(a) * count + Int(b)] == 1.0 {
                graph.addEdge(u: a, v: b)
            }
        }
    }

    // Find all maximal cliques
    let rawCliques = graph.findCliques()

    // Sort ingredients within each clique alphabetically by name
    let named: [([GID], String)] = rawCliques.map { clique in
        let sorted = clique.sorted { a, b in
            normalizedTitle(of: a) < normalizedTitle(of: b)
        }
        let display = sorted.map { normalizedTitle(of: $0) }.joined(separator: ", ")
        return (sorted, display)
    }

    // Sort cliques: by size descending, then alphabetically
    let sorted = named.sorted { a, b in
        if a.0.count != b.0.count {
            return a.0.count > b.0.count
        }
        return a.1 < b.1
    }

    return sorted.map { $0.0 }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `xcodebuild test -scheme flavordb -only-testing:FlavorTests/MatrixStoreTests/testFindInventoryCliques -only-testing:FlavorTests/MatrixStoreTests/testFindInventoryCliquesEmpty -only-testing:FlavorTests/MatrixStoreTests/testFindInventoryCliquesSingleIngredient`
Expected: All 3 tests PASS.

- [ ] **Step 5: Add performance test**

Add to `MatrixStoreTests.swift`:

```swift
func testFindInventoryCliquesBenchmark() throws {
    // Simulate ~100 ingredient inventory
    let inventoryGIDs: [GID] = Array(0...99)
    measure {
        let _ = MatrixStore.findInventoryCliques(inventoryGIDs)
    }
}
```

- [ ] **Step 6: Run benchmark**

Run: `xcodebuild test -scheme flavordb -only-testing:FlavorTests/MatrixStoreTests/testFindInventoryCliquesBenchmark`
Expected: PASS. Verify average time is well under 1ms in the output.

- [ ] **Step 7: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift
git commit -m "feat: add MatrixStore.findInventoryCliques using Bron-Kerbosch"
```

---

### Task 2: Create `CliquesViewController`

**Files:**
- Create: `app/multiplat/Shared/MultiSearch/CliquesViewController.swift`

**Dependencies:** Task 1

- [ ] **Step 1: Create `CliquesViewController.swift`**

Create `app/multiplat/Shared/MultiSearch/CliquesViewController.swift`:

```swift
//
//  CliquesViewController.swift
//  flavordb
//

import UIKit
import KitchenCommon

class CliquesViewController: UITableViewController {

    private let store: Store
    private let cliques: [[GID]]

    // Sections grouped by clique size: [(size, [clique])]
    private let sections: [(size: Int, cliques: [[GID]])]

    init(store: Store, inventoryGIDs: [GID]) {
        self.store = store
        self.cliques = MatrixStore.findInventoryCliques(inventoryGIDs)

        // Group cliques by size
        let grouped = Dictionary(grouping: self.cliques) { $0.count }
        self.sections = grouped
            .sorted { $0.key > $1.key }
            .map { (size: $0.key, cliques: $0.value) }

        super.init(style: .grouped)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Cliques"
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "CliqueCell")
    }

    // MARK: - Data Source

    override func numberOfSections(in tableView: UITableView) -> Int {
        sections.count
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections[section].cliques.count
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        let size = sections[section].size
        return size == 1 ? "1 Ingredient" : "\(size) Ingredients"
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "CliqueCell", for: indexPath)
        let clique = sections[indexPath.section].cliques[indexPath.row]
        let display = clique.map { MatrixStore.normalizedTitle(of: $0) }
            .map { Config.Multi.rowTextTransform($0) }
            .joined(separator: ", ")

        var config = cell.defaultContentConfiguration()
        config.text = display
        cell.contentConfiguration = config
        cell.accessoryType = .disclosureIndicator
        return cell
    }

    // MARK: - Selection

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let clique = sections[indexPath.section].cliques[indexPath.row]
        searchWith(clique)
        tableView.deselectRow(at: indexPath, animated: true)
    }

    // MARK: - Context Menu

    override func tableView(_ tableView: UITableView, contextMenuConfigurationForRowAt indexPath: IndexPath, point: CGPoint) -> UIContextMenuConfiguration? {
        let clique = sections[indexPath.section].cliques[indexPath.row]
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
            let searchAction = UIAction(
                title: "Search with These",
                image: UIImage(systemName: "magnifyingglass")
            ) { [weak self] _ in
                self?.searchWith(clique)
            }
            let saveAction = UIAction(
                title: "Save to My Pairings",
                image: UIImage(systemName: "heart")
            ) { [weak self] _ in
                self?.savePairing(clique)
            }
            return UIMenu(children: [searchAction, saveAction])
        }
    }

    // MARK: - Actions

    private func searchWith(_ clique: [GID]) {
        let vc = MultiSearchViewController(store: store)
        vc.select(ingredients: clique)
        pushViewController(vc, withBackButtonTitle: "Cliques")
    }

    private func savePairing(_ clique: [GID]) {
        store.collections.savePairing(clique) { [weak self] success in
            DispatchQueue.main.async {
                if success {
                    self?.toast("Saved Pairing")
                } else {
                    self?.toast("Pairing already saved")
                }
            }
        }
    }
}
```

- [ ] **Step 2: Verify it compiles**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16'`
Expected: Build succeeds. (Note: `pushViewController` and `toast` are defined as extensions on `UIViewController` in `FlavorApp.swift`.)

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/CliquesViewController.swift
git commit -m "feat: add CliquesViewController for displaying inventory cliques"
```

---

### Task 3: Wire up Inventory "Cliques" action

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/InventoryViewController.swift` (lines 90-103, 280-282)

**Dependencies:** Task 2

- [ ] **Step 1: Update `InventoryActionCell` to show cliques as implemented**

In `app/multiplat/Shared/MultiSearch/InventoryViewController.swift`, change the `isImplemented` property (line 280-282) from:

```swift
    var isImplemented: Bool {
        item == .recipes
    }
```

to:

```swift
    var isImplemented: Bool {
        item == .recipes || item == .cliques
    }
```

- [ ] **Step 2: Update `didSelect` to handle cliques**

In `InventoryViewController.swift`, replace the switch in the `didSelect` method (lines 91-103):

```swift
    fileprivate func didSelect(_ item: InventoryItem) {
        switch item {
        case let .action(action):
            switch action {
            case .recipes:
                hideAllAllToasts() // a convenience measure for better ux
                didSelectRecipes()
            default:
                toast("\(action.toastName) Coming Soon")
            }
        case .ingredient(_):
            toast("Haven't Decided What This Action Should Do. Ideas?")
        }
    }
```

with:

```swift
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
```

- [ ] **Step 3: Add `didSelectCliques` method**

Add after the `didSelectRecipes()` method (after line 121):

```swift
    private func didSelectCliques() {
        let inventoryGIDs = store.inventory.IdsOfAvailable()
        let vc = CliquesViewController(store: store, inventoryGIDs: inventoryGIDs)
        pushViewController(vc, withBackButtonTitle: "Inventory")
    }
```

- [ ] **Step 4: Verify it compiles and run the app**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16'`
Expected: Build succeeds.

- [ ] **Step 5: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/InventoryViewController.swift
git commit -m "feat: wire Inventory Cliques action to CliquesViewController"
```

---

### Task 4: Handle empty state

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/CliquesViewController.swift`

**Dependencies:** Task 2

- [ ] **Step 1: Add empty state handling**

In `CliquesViewController.swift`, add to the end of `viewDidLoad()`:

```swift
        if sections.isEmpty {
            let label = UILabel()
            label.text = "No cliques found in your inventory.\nAdd more ingredients to discover pairings."
            label.textAlignment = .center
            label.textColor = .secondaryLabel
            label.numberOfLines = 0
            label.font = .preferredFont(forTextStyle: .body)
            tableView.backgroundView = label
        }
```

- [ ] **Step 2: Verify it compiles**

Run: `xcodebuild build -scheme flavordb -destination 'platform=iOS Simulator,name=iPhone 16'`
Expected: Build succeeds.

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/CliquesViewController.swift
git commit -m "feat: add empty state for CliquesViewController"
```

---

### Task 5: Manual QA

**Dependencies:** Tasks 1-4

- [ ] **Step 1: Run full test suite**

Run: `xcodebuild test -scheme flavordb`
Expected: All tests pass, including the new `testFindInventoryCliques*` tests.

- [ ] **Step 2: Manual test in simulator**

1. Launch the app in the iOS Simulator
2. Navigate to Inventory tab
3. Ensure at least a few ingredients are in inventory
4. Tap "Cliques" — verify the list appears, grouped by size, largest first
5. Tap a clique — verify it opens MultiSearchViewController with those ingredients selected
6. Go back, long press a clique — verify context menu appears with "Search with These" and "Save to My Pairings"
7. Tap "Save to My Pairings" — verify toast appears
8. Navigate to My Stuff → My Pairings — verify the saved clique appears
9. Test with empty inventory — verify empty state message

- [ ] **Step 3: Final commit if any fixes needed**

```bash
git add -A
git commit -m "fix: address QA feedback for inventory cliques"
```
