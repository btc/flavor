# Clique View Modes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add four switchable view modes (Flat, Grouped, Unique, Diverse) to the Cliques screen, with optional recipe subtitles per clique row, toggled via a nav bar menu button.

**Architecture:** New static methods on `MatrixStore` handle grouping, uniqueness scoring, and diversity selection — all pure functions taking `[[GID]]` and returning transformed data. `RecipeIndex.search` is wrapped for clique-level recipe lookup. `CliquesViewController` is refactored from a single-mode table into a multi-mode table with a `UIMenu` toggle. Each mode produces its own section/row model from the same underlying clique data.

**Tech Stack:** Swift, UIKit, KitchenCommon (MatrixStore, RecipeIndex, Graph), Accelerate (existing)

---

## File Structure

| File | Responsibility |
|------|---------------|
| `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift` | Add `groupInventoryCliques`, `scoreCliquesByUniqueness`, `diverseCliques`, `topRecipes` |
| `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift` | Tests for all new methods |
| `app/multiplat/Shared/MultiSearch/CliquesViewController.swift` | Refactor to multi-mode with menu toggle and recipe subtitles |

---

### Task 1: Add `groupInventoryCliques` to MatrixStore

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift` (after line 112)
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift`

- [ ] **Step 1: Write failing tests**

Add to `MatrixStoreTests.swift`:

```swift
func testGroupInventoryCliques() throws {
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    let groups = MatrixStore.groupInventoryCliques(cliques)

    // Each group should have a non-empty core
    for group in groups {
        XCTAssertFalse(group.core.isEmpty)
    }

    // Groups with multiple variants: core + each variant diff = original clique size
    for group in groups where group.variants.count > 1 {
        let coreSize = group.core.count
        for variant in group.variants {
            // Each variant is a full clique, so its count should be coreSize + number of diff ingredients
            XCTAssertGreaterThan(variant.count, coreSize,
                "Variant \(variant) should be larger than core \(group.core)")
        }
    }

    // All original cliques must appear exactly once across all groups
    let allVariants = groups.flatMap { $0.variants }
    let allVariantSets = allVariants.map { Set($0) }
    let originalSets = cliques.map { Set($0) }
    for original in originalSets {
        let count = allVariantSets.filter { $0 == original }.count
        XCTAssertEqual(1, count, "Clique \(original) should appear exactly once in groups")
    }
    XCTAssertEqual(cliques.count, allVariants.count)

    // Core should be the intersection of all variants in the group
    for group in groups where group.variants.count > 1 {
        let coreSet = Set(group.core)
        let intersection = group.variants.map { Set($0) }.reduce(Set(group.variants[0])) { $0.intersection($1) }
        XCTAssertEqual(coreSet, intersection,
            "Core should be intersection of all variants")
    }
}

func testGroupInventoryCliquesNoFamilies() throws {
    // Create cliques that are all fully distinct (no shared cores)
    let distinct: [[GID]] = [[0, 1], [2, 3], [4, 5]]
    let groups = MatrixStore.groupInventoryCliques(distinct)

    // Each group should have exactly 1 variant (no families formed)
    for group in groups {
        XCTAssertEqual(1, group.variants.count)
    }
    XCTAssertEqual(3, groups.count)
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testGroupInventoryCliques 2>&1 | tail -5`
Expected: Compilation error — `groupInventoryCliques` does not exist.

- [ ] **Step 3: Implement `groupInventoryCliques`**

Add to `MatrixStore.swift` after the `findInventoryCliques` method (after line 112):

```swift
public struct CliqueGroup {
    public let core: [GID]
    public let variants: [[GID]]
}

/// Groups cliques that share a common core (differ by exactly one ingredient).
/// Returns groups sorted by clique size descending, then core display string alphabetically.
/// Within each group, variants are sorted alphabetically by the diff ingredient name.
/// Cliques that don't belong to any family become singleton groups.
static public func groupInventoryCliques(_ cliques: [[GID]]) -> [CliqueGroup] {
    // Group cliques by size first — only same-size cliques can be in a family
    let bySize = Dictionary(grouping: cliques) { $0.count }
    var allGroups: [CliqueGroup] = []

    for (_, sameSizeCliques) in bySize {
        var assigned = Set<Int>() // indices of cliques already in a family
        var families: [Set<GID>: [[GID]]] = [:] // core -> variants

        // For each pair of same-size cliques, check if they differ by exactly 1
        for i in 0..<sameSizeCliques.count {
            for j in (i+1)..<sameSizeCliques.count {
                let setI = Set(sameSizeCliques[i])
                let setJ = Set(sameSizeCliques[j])
                let shared = setI.intersection(setJ)
                if shared.count == sameSizeCliques[i].count - 1 {
                    // They share all but one element
                    let coreKey = shared
                    if families[coreKey] == nil {
                        families[coreKey] = []
                    }
                    if !assigned.contains(i) {
                        families[coreKey]!.append(sameSizeCliques[i])
                        assigned.insert(i)
                    }
                    if !assigned.contains(j) {
                        families[coreKey]!.append(sameSizeCliques[j])
                        assigned.insert(j)
                    }
                }
            }
        }

        // Cliques not assigned to any family become singleton groups
        for i in 0..<sameSizeCliques.count where !assigned.contains(i) {
            let clique = sameSizeCliques[i]
            allGroups.append(CliqueGroup(
                core: clique,
                variants: [clique]
            ))
        }

        // Convert families to CliqueGroups
        for (coreSet, variants) in families {
            let core = coreSet.sorted { normalizedTitle(of: $0) < normalizedTitle(of: $1) }
            let sortedVariants = variants.sorted { a, b in
                let diffA = Set(a).subtracting(coreSet).first!
                let diffB = Set(b).subtracting(coreSet).first!
                return normalizedTitle(of: diffA) < normalizedTitle(of: diffB)
            }
            allGroups.append(CliqueGroup(core: core, variants: sortedVariants))
        }
    }

    // Sort groups: by variant clique size descending, then core display string alphabetically
    allGroups.sort { a, b in
        let sizeA = a.variants.first?.count ?? 0
        let sizeB = b.variants.first?.count ?? 0
        if sizeA != sizeB {
            return sizeA > sizeB
        }
        let displayA = a.core.map { normalizedTitle(of: $0) }.joined(separator: ", ")
        let displayB = b.core.map { normalizedTitle(of: $0) }.joined(separator: ", ")
        return displayA < displayB
    }

    return allGroups
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testGroupInventoryCliques 2>&1 | tail -10`
Expected: Both `testGroupInventoryCliques` and `testGroupInventoryCliquesNoFamilies` PASS.

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift
git commit -m "feat: add MatrixStore.groupInventoryCliques for clique family grouping"
```

---

### Task 2: Add `scoreCliquesByUniqueness` to MatrixStore

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift`
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift`

- [ ] **Step 1: Write failing tests**

Add to `MatrixStoreTests.swift`:

```swift
func testScoreCliquesByUniqueness() throws {
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    let scored = MatrixStore.scoreCliquesByUniqueness(cliques)

    // Should have same count as input
    XCTAssertEqual(cliques.count, scored.count)

    // Scores should be in [0, 1]
    for item in scored {
        XCTAssertGreaterThanOrEqual(item.score, 0.0)
        XCTAssertLessThanOrEqual(item.score, 1.0)
    }

    // Should be sorted by score descending
    for i in 0..<(scored.count - 1) {
        XCTAssertGreaterThanOrEqual(scored[i].score, scored[i+1].score)
    }

    // All original cliques should be present
    let scoredSets = scored.map { Set($0.clique) }
    let originalSets = cliques.map { Set($0) }
    for original in originalSets {
        XCTAssertTrue(scoredSets.contains(original), "Missing clique \(original)")
    }
}

func testScoreCliquesByUniquenessEmpty() throws {
    let scored = MatrixStore.scoreCliquesByUniqueness([])
    XCTAssertTrue(scored.isEmpty)
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testScoreCliquesByUniqueness 2>&1 | tail -5`
Expected: Compilation error — `scoreCliquesByUniqueness` does not exist.

- [ ] **Step 3: Implement `scoreCliquesByUniqueness`**

Add to `MatrixStore.swift` after `groupInventoryCliques`:

```swift
public struct ScoredClique {
    public let clique: [GID]
    public let score: Float
}

/// Scores cliques by ingredient uniqueness using TF-IDF-style weighting.
/// Each ingredient gets weight: log(totalCliques / cliquesContainingIngredient).
/// A clique's score is the average of its ingredients' weights, normalized to [0, 1].
/// Returns cliques sorted by score descending.
static public func scoreCliquesByUniqueness(_ cliques: [[GID]]) -> [ScoredClique] {
    guard !cliques.isEmpty else { return [] }

    // Count how many cliques each ingredient appears in
    var ingredientFrequency: [GID: Int] = [:]
    for clique in cliques {
        for gid in clique {
            ingredientFrequency[gid, default: 0] += 1
        }
    }

    let totalCliques = Float(cliques.count)

    // Compute raw IDF weight per ingredient
    var ingredientWeight: [GID: Float] = [:]
    for (gid, freq) in ingredientFrequency {
        ingredientWeight[gid] = log(totalCliques / Float(freq))
    }

    // Find max possible weight for normalization
    let maxWeight = ingredientWeight.values.max() ?? 1.0
    guard maxWeight > 0 else {
        // All ingredients appear in all cliques — everything scores 0
        return cliques.map { ScoredClique(clique: $0, score: 0.0) }
    }

    // Score each clique as the average of its normalized ingredient weights
    var scored: [ScoredClique] = cliques.map { clique in
        let avgWeight = clique.map { ingredientWeight[$0, default: 0] }.reduce(0, +) / Float(clique.count)
        let normalizedScore = avgWeight / maxWeight
        return ScoredClique(clique: clique, score: normalizedScore)
    }

    scored.sort { $0.score > $1.score }
    return scored
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testScoreCliquesByUniqueness 2>&1 | tail -10`
Expected: Both tests PASS.

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift
git commit -m "feat: add MatrixStore.scoreCliquesByUniqueness with TF-IDF weighting"
```

---

### Task 3: Add `diverseCliques` to MatrixStore

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift`
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift`

- [ ] **Step 1: Write failing tests**

Add to `MatrixStoreTests.swift`:

```swift
func testDiverseCliques() throws {
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    let diverse = MatrixStore.diverseCliques(cliques)

    // Should be non-empty if input is non-empty
    XCTAssertFalse(diverse.isEmpty)

    // Should be capped at 10
    XCTAssertLessThanOrEqual(diverse.count, 10)

    // No two diverse cliques should share any ingredient
    for i in 0..<diverse.count {
        for j in (i+1)..<diverse.count {
            let setI = Set(diverse[i])
            let setJ = Set(diverse[j])
            XCTAssertTrue(setI.isDisjoint(with: setJ),
                "Diverse cliques \(diverse[i]) and \(diverse[j]) should not share ingredients")
        }
    }

    // All selected cliques should be from the original set
    let originalSets = Set(cliques.map { Set($0) })
    for clique in diverse {
        XCTAssertTrue(originalSets.contains(Set(clique)),
            "Diverse clique \(clique) should exist in original cliques")
    }
}

func testDiverseCliquesCoversInventory() throws {
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    let diverse = MatrixStore.diverseCliques(cliques)

    // The union of diverse cliques' GIDs should cover as much of the
    // inventory as possible. Verify it covers at least what's in the cliques.
    let coveredGIDs = diverse.reduce(into: Set<GID>()) { $0.formUnion($1) }

    // Should cover a meaningful portion of ingredients that appear in cliques
    let allCliqueGIDs = cliques.reduce(into: Set<GID>()) { $0.formUnion($1) }
    XCTAssertFalse(coveredGIDs.isEmpty)
    // With greedy covering, we should cover a significant fraction
    let coverage = Float(coveredGIDs.count) / Float(allCliqueGIDs.count)
    XCTAssertGreaterThan(coverage, 0.3,
        "Diverse cliques should cover at least 30% of clique ingredients")
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testDiverseCliques 2>&1 | tail -5`
Expected: Compilation error — `diverseCliques` does not exist.

- [ ] **Step 3: Implement `diverseCliques`**

Add to `MatrixStore.swift` after `scoreCliquesByUniqueness`:

```swift
/// Selects a diverse, non-overlapping subset of cliques that maximizes
/// inventory coverage. Uses a greedy algorithm: pick the largest clique,
/// mark its ingredients as covered, then pick the clique with the most
/// uncovered ingredients, repeat. Capped at 10 results.
static public func diverseCliques(_ cliques: [[GID]]) -> [[GID]] {
    guard !cliques.isEmpty else { return [] }

    var covered = Set<GID>()
    var result: [[GID]] = []
    var remaining = cliques

    while !remaining.isEmpty && result.count < 10 {
        // Score each remaining clique by number of uncovered ingredients
        let best = remaining
            .enumerated()
            .map { (index: $0.offset, clique: $0.element, uncovered: Set($0.element).subtracting(covered).count) }
            .filter { $0.uncovered > 0 }
            .max { a, b in
                if a.uncovered != b.uncovered {
                    return a.uncovered < b.uncovered
                }
                return a.clique.count < b.clique.count
            }

        guard let pick = best else { break }

        result.append(pick.clique)
        covered.formUnion(pick.clique)
        remaining.remove(at: pick.index)
    }

    return result
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testDiverseCliques 2>&1 | tail -10`
Expected: Both tests PASS.

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift
git commit -m "feat: add MatrixStore.diverseCliques with greedy coverage algorithm"
```

---

### Task 4: Add `topRecipes` to MatrixStore

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift`
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift`

- [ ] **Step 1: Write failing tests**

Add to `MatrixStoreTests.swift`:

```swift
func testTopRecipes() throws {
    // Use a known clique from inventory 0...20
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    guard let clique = cliques.first else {
        XCTFail("Need at least one clique")
        return
    }

    let recipes = MatrixStore.topRecipes(for: clique, count: 1)

    // Result should be an array of strings (recipe titles)
    // May be empty if no recipes match — that's OK
    XCTAssertLessThanOrEqual(recipes.count, 1)

    // Titles should be non-empty strings if present
    for title in recipes {
        XCTAssertFalse(title.isEmpty)
    }
}

func testTopRecipesCount() throws {
    let inventoryGIDs: [GID] = Array(0...20)
    let cliques = MatrixStore.findInventoryCliques(inventoryGIDs)
    guard let clique = cliques.first else {
        XCTFail("Need at least one clique")
        return
    }

    // Requesting 0 should return empty
    let zero = MatrixStore.topRecipes(for: clique, count: 0)
    XCTAssertTrue(zero.isEmpty)

    // Requesting 2 should return at most 2
    let two = MatrixStore.topRecipes(for: clique, count: 2)
    XCTAssertLessThanOrEqual(two.count, 2)
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testTopRecipes 2>&1 | tail -5`
Expected: Compilation error — `topRecipes` does not exist.

- [ ] **Step 3: Implement `topRecipes`**

Add to `MatrixStore.swift` after `diverseCliques`:

```swift
/// Returns the titles of the top N recipes matching a clique's ingredients.
/// Uses RecipeIndex.search to find recipes by TF-IDF score overlap.
/// Returns empty array if count is 0 or no recipes match.
static public func topRecipes(for clique: [GID], count: Int) -> [String] {
    guard count > 0 else { return [] }
    let rids = RecipeIndex.search(ingredients: Set(clique), limit: count)
    return rids.compactMap { RecipeIndex.name(ofRecipe: $0) }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test --filter MatrixStoreTests/testTopRecipes 2>&1 | tail -10`
Expected: Both tests PASS.

- [ ] **Step 5: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/MatrixStore.swift app/KitchenCommon/Tests/KitchenCommonTests/MatrixStoreTests.swift
git commit -m "feat: add MatrixStore.topRecipes wrapping RecipeIndex search"
```

---

### Task 5: Refactor CliquesViewController for multi-mode support

**Files:**
- Modify: `app/multiplat/Shared/MultiSearch/CliquesViewController.swift`

**Dependencies:** Tasks 1-4

- [ ] **Step 1: Replace CliquesViewController with multi-mode version**

Replace the entire contents of `app/multiplat/Shared/MultiSearch/CliquesViewController.swift` with:

```swift
//
//  CliquesViewController.swift
//  flavordb
//

import UIKit
import KitchenCommon

class CliquesViewController: UITableViewController {

    private let store: Store
    private let allCliques: [[GID]]

    private var currentMode: ViewMode = .flat {
        didSet { reloadSections() }
    }
    private var recipeCount: Int = 1 {
        didSet { reloadSections() }
    }

    // MARK: - Section model

    private enum ViewMode: String, CaseIterable {
        case flat = "Flat"
        case grouped = "Grouped"
        case unique = "Unique"
        case diverse = "Diverse"
    }

    private struct Section {
        let title: String
        let rows: [Row]
    }

    private struct Row {
        let displayText: String
        let gids: [GID]
        let scorePill: (text: String, isHigh: Bool)?
        let recipes: [String]
    }

    private var sections: [Section] = []

    // MARK: - Init

    init(store: Store, inventoryGIDs: [GID]) {
        self.store = store
        self.allCliques = MatrixStore.findInventoryCliques(inventoryGIDs)
        super.init(style: .grouped)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    // MARK: - Lifecycle

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Cliques"
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "CliqueCell")
        setupMenuButton()
        reloadSections()
    }

    // MARK: - Menu

    private func setupMenuButton() {
        navigationItem.rightBarButtonItem = UIBarButtonItem(
            image: UIImage(systemName: "line.3.horizontal.decrease.circle"),
            menu: buildMenu()
        )
    }

    private func buildMenu() -> UIMenu {
        let modeActions = ViewMode.allCases.map { mode in
            UIAction(
                title: mode.rawValue,
                state: mode == currentMode ? .on : .off
            ) { [weak self] _ in
                self?.currentMode = mode
                self?.setupMenuButton() // rebuild to update checkmarks
            }
        }
        let modeSection = UIMenu(title: "", options: .displayInline, children: modeActions)

        let recipeOptions: [(String, Int)] = [("No Recipes", 0), ("1 Recipe", 1), ("2 Recipes", 2)]
        let recipeActions = recipeOptions.map { (title, count) in
            UIAction(
                title: title,
                state: count == recipeCount ? .on : .off
            ) { [weak self] _ in
                self?.recipeCount = count
                self?.setupMenuButton()
            }
        }
        let recipeSection = UIMenu(title: "", options: .displayInline, children: recipeActions)

        return UIMenu(children: [modeSection, recipeSection])
    }

    // MARK: - Section building

    private func reloadSections() {
        switch currentMode {
        case .flat:
            sections = buildFlatSections()
        case .grouped:
            sections = buildGroupedSections()
        case .unique:
            sections = buildUniqueSections()
        case .diverse:
            sections = buildDiverseSections()
        }

        if isViewLoaded {
            tableView.backgroundView = sections.isEmpty ? makeEmptyLabel() : nil
            tableView.reloadData()
        }
    }

    private func buildFlatSections() -> [Section] {
        let bySize = Dictionary(grouping: allCliques) { $0.count }
        return bySize
            .sorted { $0.key > $1.key }
            .map { size, cliques in
                let title = size == 1 ? "1 Ingredient" : "\(size) Ingredients"
                let rows = cliques.map { clique in
                    Row(
                        displayText: displayString(for: clique),
                        gids: clique,
                        scorePill: nil,
                        recipes: recipeTitles(for: clique)
                    )
                }
                return Section(title: title, rows: rows)
            }
    }

    private func buildGroupedSections() -> [Section] {
        let groups = MatrixStore.groupInventoryCliques(allCliques)
        return groups.map { group in
            let isSingleton = group.variants.count == 1
            let title: String
            if isSingleton {
                title = displayString(for: group.core)
            } else {
                let coreDisplay = group.core.map { Config.Multi.rowTextTransform(MatrixStore.normalizedTitle(of: $0)) }
                    .joined(separator: ", ")
                title = "\(coreDisplay) + 1"
            }

            let rows: [Row]
            if isSingleton {
                rows = [Row(
                    displayText: displayString(for: group.core),
                    gids: group.core,
                    scorePill: nil,
                    recipes: recipeTitles(for: group.core)
                )]
            } else {
                let coreSet = Set(group.core)
                rows = group.variants.map { variant in
                    let diff = variant.filter { !coreSet.contains($0) }
                    let diffDisplay = diff.map { Config.Multi.rowTextTransform(MatrixStore.normalizedTitle(of: $0)) }
                        .joined(separator: ", ")
                    return Row(
                        displayText: "+ \(diffDisplay)",
                        gids: variant,
                        scorePill: nil,
                        recipes: recipeTitles(for: variant)
                    )
                }
            }

            return Section(title: title, rows: rows)
        }
    }

    private func buildUniqueSections() -> [Section] {
        let scored = MatrixStore.scoreCliquesByUniqueness(allCliques)
        let high = scored.filter { $0.score >= 0.5 }
        let low = scored.filter { $0.score < 0.5 }

        var result: [Section] = []

        if !high.isEmpty {
            let rows = high.map { item in
                Row(
                    displayText: displayString(for: item.clique),
                    gids: item.clique,
                    scorePill: (text: String(format: "%.2f", item.score), isHigh: true),
                    recipes: recipeTitles(for: item.clique)
                )
            }
            result.append(Section(title: "Most Unique", rows: rows))
        }

        if !low.isEmpty {
            let rows = low.map { item in
                Row(
                    displayText: displayString(for: item.clique),
                    gids: item.clique,
                    scorePill: (text: String(format: "%.2f", item.score), isHigh: false),
                    recipes: recipeTitles(for: item.clique)
                )
            }
            result.append(Section(title: "Common", rows: rows))
        }

        return result
    }

    private func buildDiverseSections() -> [Section] {
        let diverse = MatrixStore.diverseCliques(allCliques)
        guard !diverse.isEmpty else { return [] }
        let rows = diverse.map { clique in
            Row(
                displayText: displayString(for: clique),
                gids: clique,
                scorePill: nil,
                recipes: recipeTitles(for: clique)
            )
        }
        return [Section(title: "Tonight's Ideas", rows: rows)]
    }

    // MARK: - Helpers

    private func displayString(for clique: [GID]) -> String {
        clique.map { MatrixStore.normalizedTitle(of: $0) }
            .map { Config.Multi.rowTextTransform($0) }
            .joined(separator: ", ")
    }

    private func recipeTitles(for clique: [GID]) -> [String] {
        guard recipeCount > 0 else { return [] }
        return MatrixStore.topRecipes(for: clique, count: recipeCount)
    }

    private func makeEmptyLabel() -> UILabel {
        let label = UILabel()
        label.text = "No cliques found in your inventory.\nAdd more ingredients to discover pairings."
        label.textAlignment = .center
        label.textColor = .secondaryLabel
        label.numberOfLines = 0
        label.font = .preferredFont(forTextStyle: .body)
        return label
    }

    // MARK: - Data Source

    override func numberOfSections(in tableView: UITableView) -> Int {
        sections.count
    }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections[section].rows.count
    }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        sections[section].title
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "CliqueCell", for: indexPath)
        let row = sections[indexPath.section].rows[indexPath.row]

        var config = cell.defaultContentConfiguration()
        config.text = row.displayText

        // Recipe subtitles
        if !row.recipes.isEmpty {
            config.secondaryText = row.recipes.joined(separator: "\n")
            config.secondaryTextProperties.color = .secondaryLabel
            config.secondaryTextProperties.font = .preferredFont(forTextStyle: .caption1)
            config.secondaryTextProperties.numberOfLines = 2
        } else {
            config.secondaryText = nil
        }

        cell.contentConfiguration = config
        cell.accessoryType = .disclosureIndicator

        // Score pill for Unique mode
        if let pill = row.scorePill {
            let label = UILabel()
            label.text = pill.text
            label.font = .monospacedDigitSystemFont(ofSize: 11, weight: .medium)
            label.textColor = pill.isHigh
                ? UIColor(red: 0.204, green: 0.780, blue: 0.349, alpha: 1.0) // #34c759
                : UIColor(red: 1.0, green: 0.624, blue: 0.039, alpha: 1.0)   // #ff9f0a
            label.backgroundColor = pill.isHigh
                ? UIColor(red: 0.165, green: 0.290, blue: 0.165, alpha: 1.0) // #2a4a2a
                : UIColor(red: 0.290, green: 0.227, blue: 0.102, alpha: 1.0) // #4a3a1a
            label.textAlignment = .center
            label.layer.cornerRadius = 4
            label.clipsToBounds = true
            let size = label.sizeThatFits(CGSize(width: 100, height: 20))
            label.frame = CGRect(x: 0, y: 0, width: size.width + 14, height: size.height + 4)
            cell.accessoryView = label
        } else {
            cell.accessoryView = nil
        }

        return cell
    }

    // MARK: - Selection

    override func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        let row = sections[indexPath.section].rows[indexPath.row]
        searchWith(row.gids)
        tableView.deselectRow(at: indexPath, animated: true)
    }

    // MARK: - Context Menu

    override func tableView(_ tableView: UITableView, contextMenuConfigurationForRowAt indexPath: IndexPath, point: CGPoint) -> UIContextMenuConfiguration? {
        let row = sections[indexPath.section].rows[indexPath.row]
        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
            let searchAction = UIAction(
                title: "Search with These",
                image: UIImage(systemName: "magnifyingglass")
            ) { [weak self] _ in
                self?.searchWith(row.gids)
            }
            let saveAction = UIAction(
                title: "Save to My Pairings",
                image: UIImage(systemName: "heart")
            ) { [weak self] _ in
                self?.savePairing(row.gids)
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

- [ ] **Step 2: Verify it builds**

Run: `cd /Users/btc/Projects/src/flavor/app/multiplat && xcodebuild build -scheme "MVP1 (iOS)" -destination 'platform=iOS Simulator,name=iPhone 16' 2>&1 | tail -5`
Expected: BUILD SUCCEEDED

- [ ] **Step 3: Commit**

```bash
git add app/multiplat/Shared/MultiSearch/CliquesViewController.swift
git commit -m "feat: refactor CliquesViewController with four view modes, recipe subtitles, and menu toggle"
```

---

### Task 6: Run full test suite and QA

**Dependencies:** Tasks 1-5

- [ ] **Step 1: Run all KitchenCommon tests**

Run: `cd /Users/btc/Projects/src/flavor/app/KitchenCommon && swift test 2>&1 | tail -15`
Expected: All MatrixStoreTests and GraphTests pass (SQLTests failures are pre-existing and unrelated).

- [ ] **Step 2: Build the app**

Run: `cd /Users/btc/Projects/src/flavor/app/multiplat && xcodebuild build -scheme "MVP1 (iOS)" -destination 'platform=iOS Simulator,name=iPhone 16' 2>&1 | tail -5`
Expected: BUILD SUCCEEDED

- [ ] **Step 3: Manual QA in simulator**

1. Launch app, navigate to Inventory, tap "Cliques"
2. Verify **Flat** mode shows cliques grouped by size (default view)
3. Tap menu button (`line.3.horizontal.decrease.circle`) — verify two sections (view modes + recipes)
4. Switch to **Grouped** — verify shared cores as section headers, "+ Ingredient" rows
5. Switch to **Unique** — verify score pills (green/amber), "Most Unique" and "Common" sections
6. Switch to **Diverse** — verify "Tonight's Ideas" header, non-overlapping curated list
7. Toggle recipes: No Recipes — verify subtitles disappear. 1 Recipe — verify single subtitle. 2 Recipes — verify two subtitle lines.
8. Tap a clique row — verify MultiSearchViewController opens with correct selection
9. Long press a row — verify context menu with "Search with These" and "Save to My Pairings"
10. Test grouped mode with long ingredient lists — note if section headers look OK or need revisiting

- [ ] **Step 4: Commit any fixes**

```bash
git add -A
git commit -m "fix: address QA feedback for clique view modes"
```
